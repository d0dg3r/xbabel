//! The Teams Org bridge with no active **Call**: a hangup or «end meeting» still ends the
//! **Call** for the **Hub** (call-end-and-signaling 01, audit A9a).

use std::time::Duration;
use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, CallState};
use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge};
use xbabel_teams::teams_engine::calling::{AcceptMode, CallHandle, CallSpec};

/// An engine that never had a **Call**.
struct IdleEngine;

impl OrgCallEnginePort for IdleEngine {
    fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
        unreachable!("no Call is placed in these tests")
    }

    fn accept_ring(
        &self,
        _ring_id: u64,
        _mode: AcceptMode,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>> {
        Box::pin(async { None })
    }

    fn decline_ring(&self, _ring_id: u64) {}

    fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async {})
    }
}

/// What the bridge sends within a short wait after `command`.
async fn events_after(command: CallCommand) -> Vec<CallEvent> {
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(IdleEngine, engine_rx, event_tx, Default::default());
    cmd_tx.send(command).expect("bridge runs");
    let mut seen = Vec::new();
    while let Ok(Some(event)) =
        tokio::time::timeout(Duration::from_millis(200), event_rx.recv()).await
    {
        seen.push(event);
    }
    seen
}

#[tokio::test]
async fn a_hangup_without_an_active_call_ends_the_call() {
    assert_eq!(
        events_after(CallCommand::Hangup).await,
        vec![CallEvent::State(CallState::Ended)]
    );
}

#[tokio::test]
async fn end_meeting_without_an_active_call_ends_the_call() {
    assert_eq!(
        events_after(CallCommand::EndMeeting).await,
        vec![CallEvent::State(CallState::Ended)]
    );
}

#[tokio::test]
async fn other_commands_without_an_active_call_send_nothing() {
    assert_eq!(events_after(CallCommand::ToggleMute).await, Vec::new());
}

/// A live **Provider** wired to channels the test reads.
fn live_provider() -> (
    xbabel_teams::org_call::TeamsOrgLiveCallProvider,
    mpsc::UnboundedReceiver<CallCommand>,
) {
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
    let (_ev_tx, ev_rx) = mpsc::unbounded_channel();
    let provider = xbabel_teams::org_call::TeamsOrgLiveCallProvider::new(
        xbabel_core::AccountId("teams:org:1".into()),
        cmd_tx,
        ev_rx,
    );
    (provider, cmd_rx)
}

#[test]
fn end_meeting_on_the_live_provider_sends_end_meeting_and_ends_the_call() {
    use xbabel_core::CallProvider;
    let (mut provider, mut cmd_rx) = live_provider();

    provider
        .dispatch_call_command(CallCommand::EndMeeting)
        .expect("end meeting");

    assert_eq!(cmd_rx.try_recv().expect("command"), CallCommand::EndMeeting);
    assert_eq!(provider.call_state(), Some(CallState::Ended));
}

#[test]
fn hangup_on_the_live_provider_still_sends_hangup() {
    use xbabel_core::CallProvider;
    let (mut provider, mut cmd_rx) = live_provider();

    provider
        .dispatch_call_command(CallCommand::Hangup)
        .expect("hangup");

    assert_eq!(cmd_rx.try_recv().expect("command"), CallCommand::Hangup);
}
