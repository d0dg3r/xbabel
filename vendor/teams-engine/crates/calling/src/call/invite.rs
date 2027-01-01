//! Sends the invitation of an outgoing call (`POST epconv`).

use super::*;

/// Sends the invitation and returns the new conversation.
///
/// Teams rings the callee before it answers `POST epconv`, and that answer can take
/// seconds. A hangup in that window must not drop the request: the call has no
/// conversation yet, so nothing would cancel the ring and the callee keeps ringing.
/// The call waits for the answer instead (within the setup step timeout), leaves the new
/// conversation with a cancel, and then reports `Cancelled`.
pub(super) async fn invite(
    control: &mut CallControl,
    signaling: &Signaling,
    invitation: &Invitation<'_>,
    timeline: &Timeline,
) -> Result<Conversation> {
    let pending = timeout(
        SETUP_STEP_TIMEOUT,
        signaling.create_conversation(invitation),
    );
    tokio::pin!(pending);
    match control.until_hangup(&mut pending).await {
        Ok(Ok(answered)) => {
            // Link names only (no URLs): which operations Teams offers on this conversation.
            if let Ok(conversation) = &answered {
                let names: Vec<&str> = conversation.links.keys().map(String::as_str).collect();
                timeline.record("conversation links", names.join(","));
            }
            return answered;
        }
        Ok(Err(_)) => return Err(Error::Signaling("Teams did not answer in time".into())),
        Err(_) => {}
    }
    if let Ok(Ok(conversation)) = pending.await {
        // A failed leave is already on the timeline through the signaling exchange.
        let _ = signaling
            .leave(&conversation, invitation.from, LeaveReason::Cancel)
            .await;
    }
    Err(Error::Cancelled)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::recording_tab::{answer, expression, recording_signaling};
    use super::*;
    use crate::control::call_channel;
    use crate::signaling::{Callee, InviteTarget, Participant};
    use crate::trouter_events::CallbackLinks;

    const LEAVE_URL: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv-test/leave";

    fn participant() -> Participant {
        Participant {
            mri: "8:orgid:00000000-0000-0000-0000-000000000001".into(),
            display_name: "Caller".into(),
            endpoint_id: "e".into(),
            participant_id: "p".into(),
            language_id: "de-de".into(),
        }
    }

    /// Teams forwards the invitation to the callee before it answers `POST epconv`, so a
    /// callee rings even when the caller hangs up while that answer is still pending.
    #[tokio::test]
    async fn a_hangup_while_the_invitation_is_pending_cancels_the_ring_at_the_callee() {
        let (signaling, mut requests) = recording_signaling().await;
        let (handle, mut control) = call_channel();
        let from = participant();
        let callbacks = CallbackLinks::new(
            "https://pub-ent-x-f.trouter.teams.microsoft.com:3443/v4/f/abc/",
            "call-1",
        );
        let target = InviteTarget::People {
            callees: vec![Callee {
                mri: "8:orgid:00000000-0000-0000-0000-0000000000b0".into(),
                display_name: "External".into(),
            }],
            thread_id: String::new(),
        };
        let modalities = vec!["Audio".to_owned()];
        let invitation = Invitation {
            from: &from,
            offer_sdp: "v=0\r\n",
            media_leg_id: "leg",
            callbacks: &callbacks,
            target: &target,
            modalities: &modalities,
            direct: true,
            personal: false,
        };
        let timeline = Timeline::new(false);
        let placing = invite(&mut control, &signaling, &invitation, &timeline);
        let teams = async {
            let epconv = requests.recv().await.expect("POST epconv");
            assert!(expression(&epconv).contains("epconv"));
            handle.commands.send(CallCommand::Hangup).expect("hang up");
            tokio::time::sleep(Duration::from_millis(50)).await;
            answer(
                epconv,
                201,
                json!({
                    "conversationController": "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv-test",
                    "links": {"leave": LEAVE_URL}
                }),
            );
            let leave = tokio::time::timeout(Duration::from_secs(5), requests.recv())
                .await
                .ok()
                .flatten();
            leave.map(|leave| {
                let sent = expression(&leave);
                answer(leave, 200, Value::Null);
                sent
            })
        };
        let (placed, leave) = tokio::join!(placing, teams);
        assert!(matches!(placed, Err(Error::Cancelled)));
        let leave = leave.expect("a hangup before Teams answered still leaves the conversation");
        assert!(leave.contains("conv-test/leave"), "{leave}");
        assert!(leave.contains("487"), "the leave says cancel: {leave}");
    }
}
