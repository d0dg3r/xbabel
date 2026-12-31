//! A **Call** on **Hold** aside, a second one, and making one of them
//! (teams-engine-upstream-wave-3 ticket 13).

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use xbabel_core::{
    AccountId, CallCommand, CallEvent, CallHoldState, CallProvider, CallStartMedia, CallState,
    Participant,
};
use xbabel_teams::org_call::{
    GroupChat, OrgCallEnginePort, TeamsOrgLiveCallProvider, spawn_org_call_bridge,
};
use xbabel_teams::teams_engine::calling::{
    AcceptMode, CallCommand as EngineCommand, CallControl, CallHandle, CallSpec,
    CallState as EngineState, CallUpdate, EndReason, HoldState, Replacement, call_channel,
};

/// Every ring it answers is a **Call** the test drives from the engine's side.
struct TwoCallEngine {
    calls: Arc<Mutex<Vec<CallControl>>>,
    group: Option<String>,
}

impl OrgCallEnginePort for TwoCallEngine {
    fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
        unreachable!("these tests answer rings")
    }

    fn accept_ring(
        &self,
        _ring_id: u64,
        _mode: AcceptMode,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>> {
        let (handle, control) = call_channel();
        self.calls.lock().unwrap().push(control);
        Box::pin(async move { Some(handle) })
    }

    fn decline_ring(&self, _ring_id: u64) {}

    fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async {})
    }

    fn create_group(&self, user_ids: Vec<String>) -> GroupChat {
        assert_eq!(user_ids, ["8:orgid:ana", "8:orgid:chris"]);
        let group = self.group.clone();
        Box::pin(async move { group })
    }
}

struct Desk {
    calls: Arc<Mutex<Vec<CallControl>>>,
    commands: mpsc::UnboundedSender<CallCommand>,
    events: mpsc::UnboundedReceiver<CallEvent>,
    _engine: mpsc::UnboundedSender<xbabel_teams::teams_engine::calling::EngineEvent>,
}

impl Desk {
    fn new(group: Option<&str>) -> Self {
        let calls = Arc::default();
        let (engine_tx, engine_rx) = mpsc::unbounded_channel();
        let (event_tx, events) = mpsc::unbounded_channel();
        let engine = TwoCallEngine {
            calls: Arc::clone(&calls),
            group: group.map(str::to_owned),
        };
        let commands = spawn_org_call_bridge(engine, engine_rx, event_tx, Default::default());
        Self {
            calls,
            commands,
            events,
            _engine: engine_tx,
        }
    }

    /// Chris on **Hold** aside, Ana live.
    async fn with_two_calls(group: Option<&str>) -> Self {
        let mut desk = Self::new(group);
        desk.answer(1).await;
        desk.engine_says(0, CallUpdate::ReplacementLink(leg()));
        desk.engine_says(0, CallUpdate::Hold(HoldState::Local));
        desk.seen().await;
        desk.send(CallCommand::KeepHeldCall);
        desk.answer(2).await;
        assert_eq!(desk.seen().await, [CallEvent::HeldCallMoved]);
        desk
    }

    async fn answer(&mut self, ring_id: u64) {
        let media = CallStartMedia::Audio;
        self.send(CallCommand::Answer { ring_id, media });
        while self.calls.lock().unwrap().len() < ring_id as usize {
            tokio::task::yield_now().await;
        }
    }

    fn send(&self, command: CallCommand) {
        self.commands.send(command).expect("bridge runs");
    }

    fn engine_says(&self, call: usize, update: CallUpdate) {
        self.calls.lock().unwrap()[call].send(update);
    }

    /// What the engine heard for `call`.
    fn heard(&self, call: usize) -> Vec<EngineCommand> {
        let mut calls = self.calls.lock().unwrap();
        std::iter::from_fn(|| calls[call].try_recv_command()).collect()
    }

    /// The events until the bridge is quiet.
    async fn seen(&mut self) -> Vec<CallEvent> {
        let mut seen = Vec::new();
        let quiet = Duration::from_millis(100);
        while let Ok(Some(event)) = tokio::time::timeout(quiet, self.events.recv()).await {
            seen.push(event);
        }
        seen
    }

    fn merge(&self) {
        self.send(CallCommand::MergeHeldCall {
            held: person("chris"),
            live: Some(person("ana")),
        });
    }
}

fn leg() -> Replacement {
    Replacement {
        link: "https://cc/chris/replacement".into(),
        participant_id: Some("leg-chris".into()),
    }
}

fn person(name: &str) -> Participant {
    Participant {
        id: format!("8:orgid:{name}"),
        display_name: name.into(),
        email: None,
    }
}

fn ended() -> CallUpdate {
    CallUpdate::State(EngineState::Ended {
        reason: EndReason::LocalHangup,
    })
}

#[tokio::test]
async fn a_second_call_leaves_the_held_one_alone_and_it_comes_back() {
    let mut desk = Desk::with_two_calls(None).await;
    assert_eq!(desk.heard(0), []);

    desk.send(CallCommand::SetMuted(true));
    desk.seen().await;
    assert_eq!((desk.heard(0).len(), desk.heard(1).len()), (0, 1));

    desk.engine_says(1, ended());
    assert!(
        desk.seen()
            .await
            .contains(&CallEvent::State(CallState::Ended))
    );
    desk.send(CallCommand::TakeBackHeldCall);
    assert_eq!(
        desk.seen().await,
        [
            CallEvent::HeldCallMoved,
            CallEvent::Hold(CallHoldState::Local)
        ]
    );
    desk.send(CallCommand::Hold(false));
    desk.seen().await;
    assert_eq!(desk.heard(0).len(), 1);
}

#[tokio::test]
async fn a_held_call_the_other_side_ends_is_gone_and_the_live_one_goes_on() {
    let mut desk = Desk::with_two_calls(None).await;
    desk.engine_says(0, ended());
    assert_eq!(desk.seen().await, [CallEvent::HeldCallEnded]);
}

#[tokio::test]
async fn a_merge_makes_a_group_takes_the_person_over_and_ends_the_held_call() {
    let mut desk = Desk::with_two_calls(Some("19:three@thread.v2")).await;
    desk.merge();
    assert_eq!(desk.seen().await, []);
    let [
        EngineCommand::Merge {
            callee,
            replaces,
            group_thread,
        },
    ] = &desk.heard(1)[..]
    else {
        panic!("a merge command");
    };
    assert_eq!((callee.mri.as_str(), replaces), ("8:orgid:chris", &leg()));
    assert_eq!(group_thread.as_deref(), Some("19:three@thread.v2"));
    assert_eq!(desk.heard(0), []);

    desk.engine_says(1, CallUpdate::MergeResult { succeeded: true });
    assert_eq!(
        desk.seen().await,
        [CallEvent::HeldCallMerged {
            conversation_id: Some("19:three@thread.v2".into())
        }]
    );
    assert_eq!(desk.heard(0), [EngineCommand::Hangup]);
}

#[tokio::test]
async fn a_refused_merge_and_a_missing_group_chat_keep_both_calls() {
    let mut desk = Desk::with_two_calls(Some("19:three@thread.v2")).await;
    desk.merge();
    desk.seen().await;
    desk.engine_says(1, CallUpdate::MergeResult { succeeded: false });
    assert_eq!(desk.seen().await, [CallEvent::MergeFailed]);
    assert_eq!(desk.heard(0), []);

    let mut desk = Desk::with_two_calls(None).await;
    desk.merge();
    assert_eq!(desk.seen().await, [CallEvent::MergeFailed]);
    assert_eq!((desk.heard(0), desk.heard(1)), (vec![], vec![]));
}

#[tokio::test(start_paused = true)]
async fn a_merge_nobody_answers_is_given_up_and_a_late_answer_changes_nothing() {
    let mut desk = Desk::with_two_calls(Some("19:three@thread.v2")).await;
    desk.merge();
    assert_eq!(desk.seen().await, []);
    tokio::time::sleep(Duration::from_secs(31)).await;
    assert_eq!(desk.seen().await, [CallEvent::MergeFailed]);
    desk.engine_says(1, CallUpdate::MergeResult { succeeded: true });
    assert_eq!(desk.seen().await, []);
    assert_eq!(desk.heard(0), []);
}

#[test]
fn an_end_of_the_old_call_that_comes_late_does_not_end_the_call_taken_back() {
    let (cmd_tx, _cmd_rx) = mpsc::unbounded_channel();
    let (ev_tx, ev_rx) = mpsc::unbounded_channel();
    let mut provider =
        TeamsOrgLiveCallProvider::new(AccountId("teams:org:1".into()), cmd_tx, ev_rx);
    ev_tx.send(CallEvent::State(CallState::Ended)).unwrap();
    provider.hangup().expect("hangup");
    provider
        .dispatch_call_command(CallCommand::TakeBackHeldCall)
        .expect("take back");
    ev_tx.send(CallEvent::HeldCallMoved).unwrap();
    ev_tx.send(CallEvent::Hold(CallHoldState::Local)).unwrap();

    assert_eq!(
        provider.drain_call_events(),
        [CallEvent::Hold(CallHoldState::Local)]
    );
    assert_eq!(provider.call_state(), Some(CallState::Connected));
}
