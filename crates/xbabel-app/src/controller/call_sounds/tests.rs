use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{DeviceChoice, SipTransport};
use xbabel_store::SqliteHubStore;

/// What the stand-in computer was asked to do, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Heard {
    Play(CallSound, DeviceChoice),
    Stop,
    /// The **DeviceCheck** let go of its devices.
    Released,
}

/// A computer that records sound requests. It opens no sound card.
struct ListeningComputer {
    log: Rc<RefCell<Vec<Heard>>>,
}

impl ComputerCallDeviceSource for ListeningComputer {
    fn list(&mut self) -> ComputerCallDeviceList {
        ComputerCallDeviceList {
            microphones: vec![xbabel_core::AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "USB Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![xbabel_core::AudioDevice {
                index: 2,
                key: "spk-usb".into(),
                name: "USB Headset".into(),
            }],
            cameras: Vec::new(),
        }
    }

    fn release_check(&mut self) {
        self.log.borrow_mut().push(Heard::Released);
    }

    fn play_call_sound(&mut self, playback: &CallSoundPlayback) {
        self.log
            .borrow_mut()
            .push(Heard::Play(playback.sound, playback.speaker.clone()));
    }

    fn stop_call_sound(&mut self) {
        self.log.borrow_mut().push(Heard::Stop);
    }
}

/// A Hub with one SIP **Account** and the listening computer installed.
fn listening_hub() -> (HubController, AccountId, Rc<RefCell<Vec<Heard>>>) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_sip_account(
        "Home",
        "sip:pbx.example.test",
        "1001",
        "pw",
        ContextKind::Work,
        SipTransport::Udp,
    )
    .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.install_computer_call_devices(Box::new(ListeningComputer {
        log: Rc::clone(&log),
    }));
    (hub, account_id, log)
}

/// Rings with an offer the **Provider** can later end by ring id.
fn ring_with_offer(hub: &mut HubController, account_id: &AccountId) {
    let offer = xbabel_core::IncomingCallOffer {
        ring_id: 7,
        caller: xbabel_core::Participant {
            id: "ada".into(),
            display_name: "Ada".into(),
            email: None,
        },
        conversation_id: None,
        video: false,
        is_group: false,
        subject: None,
    };
    hub.receive_incoming_call_offer(account_id, offer, 10);
}

/// The **Provider** ends ring 7 with `kind`.
fn end_ring(hub: &mut HubController, account_id: &AccountId, kind: xbabel_core::CallEndKind) {
    hub.apply_call_event(
        account_id.clone(),
        xbabel_core::CallEvent::RingEnded {
            ring_id: 7,
            kind,
            answered_by: None,
        },
    );
}

#[test]
fn a_ringing_call_asks_the_computer_for_the_ringtone_on_the_saved_speaker() {
    let (mut hub, account_id, log) = listening_hub();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    hub.receive_incoming_call(&account_id, 10);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringtone,
            DeviceChoice::Device("spk-usb".into())
        )]
    );
}

#[test]
fn with_no_saved_speaker_the_ringtone_plays_on_the_system_default() {
    let (mut hub, account_id, log) = listening_hub();
    hub.receive_incoming_call(&account_id, 10);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringtone,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn answering_stops_the_ringtone_and_no_other_sound_follows() {
    let (mut hub, account_id, log) = listening_hub();
    hub.receive_incoming_call(&account_id, 10);
    hub.answer_call(&account_id).expect("answer");
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
            Heard::Stop
        ]
    );
}

#[test]
fn declining_stops_the_ringtone_and_no_other_sound_follows() {
    let (mut hub, account_id, log) = listening_hub();
    hub.receive_incoming_call(&account_id, 10);
    hub.reject_call(&account_id).expect("decline");
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
            Heard::Stop
        ]
    );
}

#[test]
fn a_missed_call_stops_the_ringtone_and_no_other_sound_follows() {
    let (mut hub, account_id, log) = listening_hub();
    hub.receive_incoming_call(&account_id, 10);
    hub.apply_call_event(account_id, xbabel_core::CallEvent::State(CallState::Ended));
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
            Heard::Stop
        ]
    );
}

#[test]
fn a_call_answered_elsewhere_stops_the_ringtone_and_no_other_sound_follows() {
    let (mut hub, account_id, log) = listening_hub();
    ring_with_offer(&mut hub, &account_id);
    end_ring(
        &mut hub,
        &account_id,
        xbabel_core::CallEndKind::AnsweredElsewhere,
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
            Heard::Stop
        ]
    );
}

#[test]
fn a_forwarded_call_stops_the_ringtone_and_no_other_sound_follows() {
    let (mut hub, account_id, log) = listening_hub();
    ring_with_offer(&mut hub, &account_id);
    end_ring(&mut hub, &account_id, xbabel_core::CallEndKind::Forwarded);
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
            Heard::Stop
        ]
    );
}

#[test]
fn with_the_notification_sound_off_a_ringing_call_asks_for_no_sound() {
    let (mut hub, account_id, log) = listening_hub();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    let work = hub.config().work_quiet_hours.clone();
    let personal = hub.config().personal_quiet_hours.clone();
    hub.set_hub_notification_sound(false).expect("sound off");
    hub.receive_incoming_call(&account_id, 10);
    assert!(log.borrow().is_empty());
    assert_eq!(hub.config().work_quiet_hours, work);
    assert_eq!(hub.config().personal_quiet_hours, personal);
    assert_eq!(
        hub.hub_call_devices().speaker,
        DeviceChoice::Device("spk-usb".into())
    );
}

#[test]
fn inside_quiet_hours_a_ringing_call_asks_for_no_sound() {
    let (mut hub, account_id, log) = listening_hub();
    hub.receive_incoming_call(&account_id, 22);
    assert!(log.borrow().is_empty());
    assert!(hub.hub_notification_sound());
}

#[test]
fn mute_answer_and_hangup_dispatch_while_the_ringtone_plays() {
    use xbabel_core::HotkeyId;

    let (mut hub, account_id, log) = listening_hub();
    hub.receive_incoming_call(&account_id, 10);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringtone,
            DeviceChoice::SystemDefault
        )]
    );
    hub.dispatch_hotkey(HotkeyId::Mute)
        .expect("mute while ringing");
    assert!(hub.is_call_muted());
    hub.dispatch_hotkey(HotkeyId::Answer)
        .expect("answer while ringing");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    hub.dispatch_hotkey(HotkeyId::Hangup)
        .expect("hangup while active");
    assert!(hub.call_banner().is_none());
}

#[test]
fn mute_answer_and_hangup_dispatch_while_the_ringtone_is_silenced() {
    use xbabel_core::HotkeyId;

    let (mut hub, account_id, log) = listening_hub();
    hub.set_hub_notification_sound(false).expect("sound off");
    hub.receive_incoming_call(&account_id, 10);
    assert!(log.borrow().is_empty());
    hub.dispatch_hotkey(HotkeyId::Mute)
        .expect("mute while ringing");
    assert!(hub.is_call_muted());
    hub.dispatch_hotkey(HotkeyId::Answer)
        .expect("answer while ringing");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    hub.dispatch_hotkey(HotkeyId::Hangup)
        .expect("hangup while active");
    assert!(hub.call_banner().is_none());
}

#[test]
fn a_call_ringing_during_a_device_check_releases_the_check_before_the_ringtone() {
    let (mut hub, account_id, log) = listening_hub();
    hub.open_devices_page().expect("Geräte opens");
    hub.start_device_check();
    assert!(hub.device_check().running);
    hub.receive_incoming_call(&account_id, 10);
    assert!(!hub.device_check().running);
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Released,
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault)
        ]
    );
}

/// A Hub with one Teams Org **Account** and the listening computer installed.
fn listening_org_hub() -> (HubController, AccountId, Rc<RefCell<Vec<Heard>>>) {
    let work = AccountId("teams-work".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.install_computer_call_devices(Box::new(ListeningComputer {
        log: Rc::clone(&log),
    }));
    (hub, work, log)
}

/// The Teams Org **Provider** reports an engine update the way the live bridge does:
/// through the real Teams Org call mapping, one Hub event at a time.
fn org_reports(
    hub: &mut HubController,
    account_id: &AccountId,
    update: xbabel_teams::teams_engine::calling::CallUpdate,
) {
    for event in xbabel_teams::org_call::map_call_update(update) {
        hub.apply_live_teams_event(LiveTeamsEvent::Call {
            account_id: account_id.clone(),
            event,
        });
    }
}

/// The Teams Org engine starts an outgoing **Call**: connecting, then calling.
fn org_places_a_call(hub: &mut HubController, account_id: &AccountId) {
    use xbabel_teams::teams_engine::calling::{CallState as EngineState, CallUpdate, Progress};
    org_reports(hub, account_id, CallUpdate::State(EngineState::Connecting));
    org_reports(hub, account_id, CallUpdate::Progress(Progress::Calling));
}

/// The other side of the Teams Org **Call** rings.
fn org_remote_rings(hub: &mut HubController, account_id: &AccountId) {
    use xbabel_teams::teams_engine::calling::{CallUpdate, Progress};
    org_reports(hub, account_id, CallUpdate::Progress(Progress::Ringing));
}

/// The live Teams Org adapter. The returned channel ends stay with the test so it stays open.
fn attach_org_provider(
    hub: &mut HubController,
    account_id: &AccountId,
) -> (
    tokio::sync::mpsc::UnboundedReceiver<xbabel_core::CallCommand>,
    tokio::sync::mpsc::UnboundedSender<xbabel_core::CallEvent>,
) {
    let (commands, engine_commands) = tokio::sync::mpsc::unbounded_channel();
    let (engine_events, events) = tokio::sync::mpsc::unbounded_channel();
    hub.attach_call_provider(Box::new(
        xbabel_teams::org_call::TeamsOrgLiveCallProvider::new(account_id.clone(), commands, events),
    ));
    (engine_commands, engine_events)
}

#[test]
fn switching_the_speaker_while_the_teams_org_call_rings_moves_the_ringback_to_it() {
    let (mut hub, account_id, log) = listening_org_hub();
    let _engine = attach_org_provider(&mut hub, &account_id);
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    hub.select_call_audio_output(&account_id, DeviceChoice::Device("spk-bt".into()))
        .expect("switch speaker");
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringback, DeviceChoice::Device("spk-usb".into())),
            Heard::Stop,
            Heard::Play(CallSound::Ringback, DeviceChoice::Device("spk-bt".into())),
        ]
    );
}

#[test]
fn a_ringing_teams_org_call_asks_for_the_ringback_on_the_saved_speaker() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringback,
            DeviceChoice::Device("spk-usb".into())
        )]
    );
}

/// A federated callee: Teams answers with `noRingBack`, but the engine plays no early
/// media, so the Hub plays its own ringback (bug 2026-12-10).
#[test]
fn a_teams_org_provisional_answer_with_no_ring_back_asks_for_the_ringback() {
    use xbabel_teams::teams_engine::calling::CallUpdate;
    use xbabel_teams::teams_engine::calling::trouter_events::{self, CallEvent as Callback};
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    let (_, callback) = trouter_events::classify(
        "callAgent/abc/1/call/mediaAnswer/",
        serde_json::json!({"mediaAnswer": {"mediaContent": {"blob": "v=0\r\n"}, "noRingBack": true}}),
    )
    .expect("provisional answer parses");
    let Callback::MediaAnswer(answer) = callback else {
        panic!("not a media answer");
    };
    if let Some(progress) = answer.ring_progress() {
        org_reports(&mut hub, &account_id, CallUpdate::Progress(progress));
    }
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringback,
            DeviceChoice::SystemDefault
        )]
    );
}

/// An Org call to a consumer callee: a mixer accepts at once and Teams invites the callee,
/// who rings until joining (live 2026-12-10).
#[test]
fn a_teams_org_mixer_acceptance_while_the_callee_is_invited_asks_for_the_ringback() {
    use xbabel_teams::teams_engine::calling::CallUpdate;
    use xbabel_teams::teams_engine::calling::callee_gate::CalleeGate;
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    let mut gate = CalleeGate::new(1);
    if let Some(progress) = gate.mixer_accepted() {
        org_reports(&mut hub, &account_id, CallUpdate::Progress(progress));
    }
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringback,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn a_teams_org_call_that_is_still_calling_asks_for_no_sound() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert!(log.borrow().is_empty());
}

#[test]
fn the_ringback_stops_when_the_teams_org_call_connects() {
    use xbabel_teams::teams_engine::calling::{CallState as EngineState, CallUpdate};

    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    org_reports(
        &mut hub,
        &account_id,
        CallUpdate::State(EngineState::Connected {
            since: std::time::Instant::now(),
        }),
    );
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringback, DeviceChoice::SystemDefault),
            Heard::Stop
        ]
    );
}

#[test]
fn the_ringback_stops_when_the_teams_org_call_ends_before_it_connects() {
    use xbabel_teams::teams_engine::calling::{
        CallState as EngineState, CallUpdate, EndKind, EndReason,
    };

    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    org_reports(
        &mut hub,
        &account_id,
        CallUpdate::State(EngineState::Ended {
            reason: EndReason::Remote(EndKind::Declined),
        }),
    );
    assert!(hub.call_banner().is_none());
    let heard = log.borrow();
    // What plays after the end is ticket 03's busy tone; here only the ringback must stop.
    assert_eq!(
        heard[..2],
        [
            Heard::Play(CallSound::Ringback, DeviceChoice::SystemDefault),
            Heard::Stop
        ]
    );
    assert!(
        !heard[2..]
            .iter()
            .any(|entry| matches!(entry, Heard::Play(CallSound::Ringback, _)))
    );
}

#[test]
fn with_the_notification_sound_off_the_teams_org_ringback_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_notification_sound(false).expect("sound off");
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringback,
            DeviceChoice::SystemDefault
        )]
    );
}

/// **QuietHours** for Work apply at every hour, whatever the clock says when the test runs.
fn quiet_hours_all_day(hub: &mut HubController) {
    hub.config.work_quiet_hours.enabled = true;
    hub.config.work_quiet_hours.active_start_hour = 9;
    hub.config.work_quiet_hours.active_end_hour = 9;
    assert!((0..24).all(|hour| !hub.quiet_allows(ContextKind::Work, hour)));
}

#[test]
fn inside_quiet_hours_the_teams_org_ringback_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    quiet_hours_all_day(&mut hub);
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringback,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn with_the_notification_sound_off_inside_quiet_hours_the_teams_org_ringback_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_notification_sound(false).expect("sound off");
    quiet_hours_all_day(&mut hub);
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::Ringback,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn a_teams_org_meeting_join_asks_for_no_ringback() {
    use xbabel_teams::teams_engine::calling::{CallState as EngineState, CallUpdate};

    let (mut hub, account_id, log) = listening_org_hub();
    // The live Teams Org adapter: the Hub dials through it, the engine answers through the bridge.
    let (commands, _engine_commands) = tokio::sync::mpsc::unbounded_channel();
    let (_engine_events, events) = tokio::sync::mpsc::unbounded_channel();
    hub.attach_call_provider(Box::new(
        xbabel_teams::org_call::TeamsOrgLiveCallProvider::new(account_id.clone(), commands, events),
    ));
    hub.cached_events.push(UnifiedEvent {
        id: "townhall".into(),
        title: "Townhall".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        source_accounts: vec![account_id.clone()],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.microsoft.com/l/meetup-join/org-room".into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.join_event_meeting("townhall", 11)
        .expect("Teams Org meeting joins as a Call");
    org_reports(
        &mut hub,
        &account_id,
        CallUpdate::State(EngineState::Connecting),
    );
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    org_reports(
        &mut hub,
        &account_id,
        CallUpdate::State(EngineState::Connected {
            since: std::time::Instant::now(),
        }),
    );
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(log.borrow().is_empty());
}

#[test]
fn a_reconnecting_teams_org_call_asks_for_no_sound() {
    use xbabel_teams::teams_engine::calling::{CallSignal, CallState as EngineState, CallUpdate};

    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    let now = std::time::Instant::now();
    let connected = EngineState::Connecting.next(CallSignal::MediaConnected, now);
    org_reports(&mut hub, &account_id, CallUpdate::State(connected.clone()));
    let reconnecting = connected.next(CallSignal::MediaDisconnected, now);
    org_reports(&mut hub, &account_id, CallUpdate::State(reconnecting));
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(log.borrow().is_empty());
}

mod end_tones;
mod personal_tones;
