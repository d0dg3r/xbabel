//! What a local hangup sends before the call leaves its conversation.

use super::*;

/// Hangs up while the callee is still invited to a mixer conversation (an Org call to a
/// consumer `8:live:` callee). Leaving alone does not stop that invitation: live on
/// 2026-12-10, `POST leave` answered 204 and the callee's phone kept ringing. So the call
/// first ends the conversation for everyone, which takes the pending invitation with it.
/// When that works, the call skips its own leave (the conversation is gone).
pub(super) async fn cancel_pending_invitation(
    gate: &CalleeGate,
    remote: &RemoteCall,
    live: &mut Live,
    timeline: &Timeline,
) {
    if !gate.invited_on_mixer() {
        return;
    }
    match remote
        .signaling
        .end_for_all(&remote.conversation, &remote.participant)
        .await
    {
        Ok(()) => {
            timeline.record("invitation cancelled", "conversation ended for everyone");
            live.skip_leave = true;
        }
        Err(error) => timeline.record("invitation cancel failed", error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use serde_json::Value;

    use super::super::recording_tab::{answer, expression, recording_signaling};
    use super::*;

    const CONTROLLER: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv-test";

    fn remote(signaling: Signaling) -> RemoteCall {
        RemoteCall {
            signaling: Arc::new(signaling),
            conversation: Conversation {
                chat_message_id: None,
                controller: CONTROLLER.into(),
                links: BTreeMap::from([("leave".to_owned(), format!("{CONTROLLER}/leave"))]),
                chat_thread: None,
                roster: None,
                meeting_state: None,
            },
            participant: Participant {
                mri: "8:orgid:00000000-0000-0000-0000-000000000001".into(),
                display_name: "Caller".into(),
                endpoint_id: "e".into(),
                participant_id: "p".into(),
                language_id: "de-de".into(),
            },
            threadless: false,
        }
    }

    #[tokio::test]
    async fn a_hangup_while_the_callee_is_invited_on_a_mixer_ends_the_conversation_for_everyone() {
        let (signaling, mut requests) = recording_signaling().await;
        let remote = remote(signaling);
        let mut gate = CalleeGate::new(1);
        gate.mixer_accepted();
        let mut live = Live::default();
        let timeline = Timeline::new(false);
        let teams = async {
            let request = tokio::time::timeout(Duration::from_secs(5), requests.recv())
                .await
                .ok()
                .flatten();
            request.map(|request| {
                let sent = expression(&request);
                answer(request, 204, Value::Null);
                sent
            })
        };
        let ((), sent) = tokio::join!(
            cancel_pending_invitation(&gate, &remote, &mut live, &timeline),
            teams
        );
        let sent = sent.expect("a hangup while the callee is invited sends a request");
        assert!(sent.contains("DELETE"), "{sent}");
        assert!(sent.contains("conv-test"), "{sent}");
        assert!(sent.contains("ConversationEndForAllInitiated"), "{sent}");
        assert!(live.skip_leave, "the ended conversation is not left again");
    }

    #[tokio::test]
    async fn a_hangup_of_a_direct_call_sends_nothing_before_the_leave() {
        let (signaling, mut requests) = recording_signaling().await;
        let remote = remote(signaling);
        let gate = CalleeGate::new(1);
        let mut live = Live::default();
        cancel_pending_invitation(&gate, &remote, &mut live, &Timeline::new(false)).await;
        assert!(requests.try_recv().is_err(), "a direct call only leaves");
        assert!(!live.skip_leave);
    }
}
