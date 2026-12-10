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
) -> Result<Conversation> {
    let pending = timeout(
        SETUP_STEP_TIMEOUT,
        signaling.create_conversation(invitation),
    );
    tokio::pin!(pending);
    match control.until_hangup(&mut pending).await {
        Ok(Ok(answered)) => return answered,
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
    use std::sync::Arc;

    use serde_json::{Value, json};
    use session::{
        App, BoxFuture, Diagnosis, OpenedTab, Session, SessionConfig, TabChannel, TabCommand,
        Transport,
    };
    use tokio::sync::mpsc;

    use super::*;
    use crate::control::call_channel;
    use crate::signaling::{Callee, InviteTarget, Participant, TenantRouting};
    use crate::timeline::Timeline;
    use crate::trouter_events::CallbackLinks;

    /// A Teams tab that hands every page request to the test, which answers it when it wants.
    struct RecordingTab {
        requests: mpsc::UnboundedSender<TabCommand>,
    }

    impl Transport for RecordingTab {
        fn check(&self) -> BoxFuture<'_, session::Result<()>> {
            Box::pin(async { Ok(()) })
        }

        fn open(
            &self,
            app: App,
            _with_events: bool,
        ) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
            let requests = self.requests.clone();
            Box::pin(async move {
                if app != App::Teams {
                    return Ok(None);
                }
                let TabChannel {
                    control,
                    mut commands,
                    ..
                } = TabChannel::new(false);
                tokio::spawn(async move {
                    while let Some(command) = commands.recv().await {
                        if command.method == "Runtime.evaluate" {
                            let _ = requests.send(command);
                        } else {
                            command.respond(Ok(json!({})));
                        }
                    }
                });
                Ok(Some((control, None)))
            })
        }

        fn wake(&self, _app: App) -> BoxFuture<'_, session::Result<()>> {
            Box::pin(async { Ok(()) })
        }

        fn diagnose(&self) -> BoxFuture<'_, session::Result<Diagnosis>> {
            Box::pin(async { Ok(Diagnosis::default()) })
        }
    }

    fn expression(command: &TabCommand) -> String {
        command.params["expression"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }

    fn answer(command: TabCommand, status: u16, body: Value) {
        command.respond(Ok(json!({"result": {"value": {
            "results": [{"status": status, "body": body, "retryAfter": null}]
        }}})));
    }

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
        let (sender, mut requests) = mpsc::unbounded_channel();
        let tab = Arc::new(RecordingTab { requests: sender });
        let session = Session::with_transport(tab, SessionConfig::default())
            .await
            .expect("session");
        let signaling = Signaling::new(
            session.clone(),
            session,
            TenantRouting::default(),
            Timeline::new(false),
        );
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
        };
        let placing = invite(&mut control, &signaling, &invitation);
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
