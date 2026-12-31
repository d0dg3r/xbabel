//! The organizer turned the microphone or the camera of this **Account** off
//! (hub-upstream-ui-ports 27).

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, CallStartMedia, TurnedOffForMe};
use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge};
use xbabel_teams::teams_engine::calling::{
    AcceptMode, AttendeeLimits, CallControl, CallHandle, CallSpec, CallState as EngineState,
    CallUpdate, EndReason, EngineEvent, MeetingCapability, MeetingRole, PublishedState,
    RosterEntry, call_channel,
};

const ME: &str = "8:orgid:me";

/// Every ring it answers is a **Call** the test drives from the engine's side.
struct Engine(Arc<Mutex<Vec<CallControl>>>);

impl OrgCallEnginePort for Engine {
    fn start_call(&self, _: CallSpec, _: bool) -> CallHandle {
        unreachable!("these tests answer rings")
    }

    fn accept_ring(
        &self,
        _: u64,
        _: AcceptMode,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>> {
        let (handle, control) = call_channel();
        self.0.lock().unwrap().push(control);
        Box::pin(async move { Some(handle) })
    }

    fn decline_ring(&self, _: u64) {}

    fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async {})
    }

    fn own_mri(&self) -> Option<String> {
        Some(ME.into())
    }
}

struct Meeting {
    calls: Arc<Mutex<Vec<CallControl>>>,
    commands: mpsc::UnboundedSender<CallCommand>,
    events: mpsc::UnboundedReceiver<CallEvent>,
    _engine: mpsc::UnboundedSender<EngineEvent>,
}

impl Meeting {
    async fn joined() -> Self {
        let calls = Arc::default();
        let (engine_tx, engine_rx) = mpsc::unbounded_channel();
        let (event_tx, events) = mpsc::unbounded_channel();
        let engine = Engine(Arc::clone(&calls));
        let commands = spawn_org_call_bridge(engine, engine_rx, event_tx, Default::default());
        let mut meeting = Self {
            calls,
            commands,
            events,
            _engine: engine_tx,
        };
        meeting.answer(1).await;
        meeting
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

    /// What the **Hub** hears about our devices after `update` of `call`.
    async fn after(&mut self, call: usize, update: CallUpdate) -> Vec<TurnedOffForMe> {
        self.calls.lock().unwrap()[call].send(update);
        self.heard().await
    }

    async fn heard(&mut self) -> Vec<TurnedOffForMe> {
        let mut heard = Vec::new();
        let quiet = Duration::from_millis(100);
        while let Ok(Some(event)) = tokio::time::timeout(quiet, self.events.recv()).await {
            if let CallEvent::TurnedOffForMe(off) = event {
                heard.push(off);
            }
        }
        heard
    }
}

fn me(role: MeetingRole, limits: AttendeeLimits) -> CallUpdate {
    let entry = |mri: &str, role, limits| RosterEntry {
        mri: mri.into(),
        role: Some(role),
        limits,
        ..RosterEntry::default()
    };
    // Somebody else's limits are not ours.
    let ada = AttendeeLimits {
        mic_blocked: state(),
        camera_blocked: state(),
        ..AttendeeLimits::default()
    };
    CallUpdate::Roster(vec![
        entry("8:orgid:ada", MeetingRole::Attendee, ada),
        entry(ME, role, limits),
    ])
}

fn state() -> Option<PublishedState> {
    Some(PublishedState {
        state_id: "s".into(),
        rank: 1,
    })
}

fn for_attendees(mic_off: bool, camera_off: bool) -> CallUpdate {
    CallUpdate::Capability(MeetingCapability {
        attendee_mic_off: mic_off,
        attendee_camera_off: camera_off,
        ..MeetingCapability::default()
    })
}

fn off(microphone: bool, camera: bool) -> TurnedOffForMe {
    TurnedOffForMe { microphone, camera }
}

#[tokio::test]
async fn devices_turned_off_for_attendees_are_off_for_an_attendee_only() {
    let mut meeting = Meeting::joined().await;
    let all = AttendeeLimits::default;
    assert_eq!(meeting.after(0, me(MeetingRole::Attendee, all())).await, []);
    assert_eq!(
        meeting.after(0, for_attendees(true, true)).await,
        [off(true, true)]
    );
    // The same again is no news.
    assert_eq!(meeting.after(0, for_attendees(true, true)).await, []);
    assert_eq!(
        meeting.after(0, for_attendees(true, false)).await,
        [off(true, false)]
    );
    assert_eq!(
        meeting.after(0, me(MeetingRole::Presenter, all())).await,
        [off(false, false)]
    );
}

#[tokio::test]
async fn one_attendee_can_be_turned_off_or_allowed_alone() {
    let mut meeting = Meeting::joined().await;
    let camera_blocked = AttendeeLimits {
        camera_blocked: state(),
        ..AttendeeLimits::default()
    };
    assert_eq!(
        meeting
            .after(0, me(MeetingRole::Attendee, camera_blocked))
            .await,
        [off(false, true)]
    );
    assert_eq!(
        meeting.after(0, for_attendees(true, true)).await,
        [off(true, true)]
    );
    let mic_released = AttendeeLimits {
        mic_released: state(),
        ..AttendeeLimits::default()
    };
    assert_eq!(
        meeting
            .after(0, me(MeetingRole::Attendee, mic_released))
            .await,
        [off(false, true)]
    );
}

#[tokio::test]
async fn a_call_taken_back_from_hold_says_it_again() {
    let mut meeting = Meeting::joined().await;
    meeting.send(CallCommand::KeepHeldCall);
    meeting.answer(2).await;
    // Turned off while the meeting is aside: the live **Call** has nothing to do with it.
    assert_eq!(
        meeting
            .after(0, me(MeetingRole::Attendee, AttendeeLimits::default()))
            .await,
        []
    );
    assert_eq!(meeting.after(0, for_attendees(true, false)).await, []);

    let ended = CallUpdate::State(EngineState::Ended {
        reason: EndReason::LocalHangup,
    });
    assert_eq!(meeting.after(1, ended).await, []);
    meeting.send(CallCommand::TakeBackHeldCall);
    assert_eq!(meeting.heard().await, [off(true, false)]);
}
