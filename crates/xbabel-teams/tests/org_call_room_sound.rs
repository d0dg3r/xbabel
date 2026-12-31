//! A meeting joined with the sound of the room: this computer is muted and plays nothing
//! (hub-upstream-ui-ports 35).

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use xbabel_core::{AccountId, CallCommand, CallEvent, CallProvider, DeviceChoice};
use xbabel_teams::org_call::{OrgCallEnginePort, TeamsOrgLiveCallProvider, spawn_org_call_bridge};
use xbabel_teams::teams_engine::calling::{
    AcceptMode, CallCommand as EngineCommand, CallControl, CallHandle, CallSpec, EngineEvent,
    MuteCommand, call_channel,
};

const MEETING: &str = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_a%40thread.v2/0?context=%7b%22Tid%22%3a%2200000000-0000-0000-0000-000000000001%22%2c%22Oid%22%3a%2200000000-0000-0000-0000-000000000002%22%7d";

/// An engine whose **Call** the test reads the commands of.
struct Engine(Arc<Mutex<Option<CallControl>>>);

impl OrgCallEnginePort for Engine {
    fn start_call(&self, spec: CallSpec, _start_camera: bool) -> CallHandle {
        assert!(matches!(spec, CallSpec::Meeting(_)));
        let (handle, control) = call_channel();
        *self.0.lock().unwrap() = Some(control);
        handle
    }

    fn accept_ring(
        &self,
        _ring_id: u64,
        _mode: AcceptMode,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>> {
        unreachable!("nobody rings")
    }

    fn decline_ring(&self, _ring_id: u64) {}

    fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async {})
    }
}

struct Room {
    provider: TeamsOrgLiveCallProvider,
    call: Arc<Mutex<Option<CallControl>>>,
    _engine: mpsc::UnboundedSender<EngineEvent>,
}

impl Room {
    fn new() -> Self {
        let call = Arc::default();
        let (engine, engine_rx) = mpsc::unbounded_channel();
        let (event_tx, events) = mpsc::unbounded_channel();
        let commands = spawn_org_call_bridge(
            Engine(Arc::clone(&call)),
            engine_rx,
            event_tx,
            Default::default(),
        );
        Self {
            provider: TeamsOrgLiveCallProvider::new(AccountId("org".into()), commands, events),
            call,
            _engine: engine,
        }
    }

    /// The commands the engine got since the last look.
    async fn heard(&self) -> Vec<EngineCommand> {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let mut call = self.call.lock().unwrap();
        let control = call.as_mut().expect("a call");
        std::iter::from_fn(|| control.try_recv_command()).collect()
    }
}

#[tokio::test]
async fn the_call_starts_muted_and_plays_nothing_also_after_a_change_of_the_devices() {
    let mut room = Room::new();
    room.provider
        .join_meeting_with_room_sound(MEETING)
        .expect("joins");
    assert!(room.provider.is_muted());
    let silent = [
        EngineCommand::Mute(MuteCommand::Mute),
        EngineCommand::SetSpeakerVolume(0),
    ];
    assert_eq!(room.heard().await, silent);

    for command in [
        CallCommand::SelectOutput(DeviceChoice::Device("headset".into())),
        CallCommand::SelectInput(DeviceChoice::SystemDefault),
        CallCommand::RefreshDevices,
        CallCommand::SetSpeakerVolume(100),
        CallCommand::ToggleMute,
        CallCommand::SetMuted(false),
    ] {
        room.provider.dispatch_call_command(command).expect("sent");
    }
    let after = room.heard().await;
    assert_eq!(after.len(), 3, "{after:?}");
    assert!(!after.iter().any(|command| matches!(
        command,
        EngineCommand::Mute(_) | EngineCommand::SetSpeakerVolume(_)
    )));
    // The **Hub** hears that it is still muted.
    let events = room.provider.drain_call_events();
    assert!(events.contains(&CallEvent::Muted(true)), "{events:?}");
    assert!(room.provider.is_muted());
}

#[tokio::test]
async fn the_sound_of_this_computer_comes_back_and_the_microphone_stays_muted() {
    let mut room = Room::new();
    room.provider
        .join_meeting_with_room_sound(MEETING)
        .expect("joins");
    room.heard().await;
    room.provider
        .dispatch_call_command(CallCommand::SetRoomSound(false))
        .expect("sent");
    assert_eq!(room.heard().await, [EngineCommand::SetSpeakerVolume(100)]);
    assert!(room.provider.is_muted());
    room.provider.set_muted(false).expect("sent");
    assert_eq!(
        room.heard().await,
        [EngineCommand::Mute(MuteCommand::Unmute)]
    );
}

#[tokio::test]
async fn another_meeting_starts_as_always() {
    let mut room = Room::new();
    room.provider.join_meeting(MEETING).expect("joins");
    assert_eq!(room.heard().await, []);
    assert!(!room.provider.is_muted());
}
