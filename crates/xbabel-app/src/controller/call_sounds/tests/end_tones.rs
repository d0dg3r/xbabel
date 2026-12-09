//! Busy tone and end tone (call-tones ticket 03): how a **Call** ended decides the sound after it.

use super::*;
use xbabel_teams::teams_engine::calling::{
    CallState as EngineState, CallUpdate, EndKind, EndReason,
};

/// The Teams Org engine ends the **Call** for `reason`.
fn org_ends(hub: &mut HubController, account_id: &AccountId, reason: EndReason) {
    org_reports(
        hub,
        account_id,
        CallUpdate::State(EngineState::Ended { reason }),
    );
}

#[test]
fn a_declined_teams_org_call_asks_for_the_busy_tone_on_the_saved_speaker() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::Declined));
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringback, DeviceChoice::Device("spk-usb".into())),
            Heard::Stop,
            Heard::Play(CallSound::BusyTone, DeviceChoice::Device("spk-usb".into())),
        ]
    );
}

/// A computer that keeps every playback it was asked for. It opens no sound card.
struct RecordingComputer {
    playbacks: Rc<RefCell<Vec<CallSoundPlayback>>>,
}

impl ComputerCallDeviceSource for RecordingComputer {
    fn list(&mut self) -> ComputerCallDeviceList {
        ComputerCallDeviceList::default()
    }

    fn play_call_sound(&mut self, playback: &CallSoundPlayback) {
        self.playbacks.borrow_mut().push(playback.clone());
    }
}

#[test]
fn the_busy_tone_plays_three_one_second_cycles_once() {
    let (mut hub, account_id, _) = listening_org_hub();
    let playbacks = Rc::new(RefCell::new(Vec::new()));
    hub.install_computer_call_devices(Box::new(RecordingComputer {
        playbacks: Rc::clone(&playbacks),
    }));
    org_places_a_call(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::Declined));
    let playbacks = playbacks.borrow();
    let busy = playbacks.last().expect("busy tone");
    assert_eq!(busy.sound, CallSound::BusyTone);
    assert!(!busy.repeats);
    // Three cycles of 0.5 s on and 0.5 s off: 3 s at 48 kHz.
    assert_eq!(busy.samples.len(), 3 * 48_000);
}

#[test]
fn a_teams_org_call_that_cannot_reach_the_other_side_asks_for_the_busy_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_ends(
        &mut hub,
        &account_id,
        EndReason::Remote(EndKind::Unavailable),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::BusyTone,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn an_unanswered_teams_org_call_asks_for_the_busy_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::NoAnswer));
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringback, DeviceChoice::SystemDefault),
            Heard::Stop,
            Heard::Play(CallSound::BusyTone, DeviceChoice::SystemDefault),
        ]
    );
}

#[test]
fn a_teams_org_call_that_fails_before_it_connects_asks_for_the_busy_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Failed("boom".into()));
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::BusyTone,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn a_teams_org_call_the_user_cancels_before_it_connects_asks_for_no_sound() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_remote_rings(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Cancelled);
    assert!(hub.call_banner().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringback, DeviceChoice::SystemDefault),
            Heard::Stop,
        ]
    );
}

/// The other side answers the Teams Org **Call**.
fn org_connects(hub: &mut HubController, account_id: &AccountId) {
    org_reports(
        hub,
        account_id,
        CallUpdate::State(EngineState::Connected {
            since: std::time::Instant::now(),
        }),
    );
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn a_connected_teams_org_call_the_other_side_hangs_up_asks_for_the_end_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::Normal));
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::EndTone,
            DeviceChoice::Device("spk-usb".into())
        )]
    );
}

#[test]
fn the_end_tone_plays_its_three_pips_once() {
    let (mut hub, account_id, _) = listening_org_hub();
    let playbacks = Rc::new(RefCell::new(Vec::new()));
    hub.install_computer_call_devices(Box::new(RecordingComputer {
        playbacks: Rc::clone(&playbacks),
    }));
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::Normal));
    let playbacks = playbacks.borrow();
    let end = playbacks.last().expect("end tone");
    assert_eq!(end.sound, CallSound::EndTone);
    assert!(!end.repeats);
}

#[test]
fn a_connected_teams_org_call_the_user_hangs_up_in_the_engine_asks_for_the_end_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::LocalHangup);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn hanging_up_a_connected_teams_org_call_in_the_hub_asks_for_the_end_tone_once() {
    let (mut hub, account_id, log) = listening_org_hub();
    let _engine = attach_org_provider(&mut hub, &account_id);
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    hub.hangup_call(&account_id).expect("hang up");
    // The engine confirms the hang-up afterwards.
    org_ends(&mut hub, &account_id, EndReason::LocalHangup);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn a_connected_teams_org_call_that_drops_asks_for_the_end_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Dropped);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn a_connected_teams_org_call_that_ends_for_another_reason_asks_for_the_end_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::Removed));
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn leaving_a_connected_teams_org_meeting_asks_for_the_end_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    let _engine = attach_org_provider(&mut hub, &account_id);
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
    org_connects(&mut hub, &account_id);
    hub.hangup_call(&account_id).expect("leave the meeting");
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn after_a_speaker_switch_during_the_call_the_end_tone_goes_to_that_speaker() {
    let (mut hub, account_id, log) = listening_org_hub();
    let _engine = attach_org_provider(&mut hub, &account_id);
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    hub.select_call_audio_output(&account_id, DeviceChoice::Device("spk-bt".into()))
        .expect("switch speaker");
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::Normal));
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::EndTone,
            DeviceChoice::Device("spk-bt".into())
        )]
    );
    assert_eq!(
        hub.hub_call_devices().speaker,
        DeviceChoice::Device("spk-usb".into())
    );
}

/// A Teams Org **Call** rings in the way the live bridge reports it: to the **Provider**,
/// then to the **Hub**.
fn org_rings_in(
    hub: &mut HubController,
    account_id: &AccountId,
    engine_events: &tokio::sync::mpsc::UnboundedSender<xbabel_core::CallEvent>,
) {
    let offer = xbabel_core::IncomingCallOffer {
        ring_id: 8,
        caller: xbabel_core::Participant {
            id: "grace".into(),
            display_name: "Grace".into(),
            email: None,
        },
        conversation_id: None,
        video: false,
        is_group: false,
        subject: None,
    };
    let event = xbabel_core::CallEvent::IncomingRing(offer);
    engine_events.send(event.clone()).expect("provider listens");
    hub.apply_live_teams_event(LiveTeamsEvent::Call {
        account_id: account_id.clone(),
        event,
    });
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );
}

#[test]
fn a_speaker_switch_in_the_last_call_does_not_steer_the_end_tone_of_a_call_answered_on_the_busy_account()
 {
    let (mut hub, account_id, log) = listening_org_hub();
    let (_commands, engine_events) = attach_org_provider(&mut hub, &account_id);
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    hub.select_call_audio_output(&account_id, DeviceChoice::Device("spk-bt".into()))
        .expect("switch speaker");
    org_rings_in(&mut hub, &account_id, &engine_events);
    hub.answer_call(&account_id)
        .expect("answer on the busy account");
    org_ends(&mut hub, &account_id, EndReason::Remote(EndKind::Normal));
    assert_eq!(
        log.borrow().last(),
        Some(&Heard::Play(
            CallSound::EndTone,
            DeviceChoice::Device("spk-usb".into())
        ))
    );
}

/// A Teams Org **Call** rings out at the other side, which declines it.
fn org_call_is_declined(hub: &mut HubController, account_id: &AccountId) {
    org_places_a_call(hub, account_id);
    org_ends(hub, account_id, EndReason::Remote(EndKind::Declined));
}

/// A connected Teams Org **Call** that the other side hangs up.
fn org_call_is_hung_up(hub: &mut HubController, account_id: &AccountId) {
    org_places_a_call(hub, account_id);
    org_connects(hub, account_id);
    org_ends(hub, account_id, EndReason::Remote(EndKind::Normal));
}

#[test]
fn with_the_notification_sound_off_the_busy_tone_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_notification_sound(false).expect("sound off");
    org_call_is_declined(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::BusyTone,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn inside_quiet_hours_the_busy_tone_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    quiet_hours_all_day(&mut hub);
    org_call_is_declined(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::BusyTone,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn with_the_notification_sound_off_inside_quiet_hours_the_busy_tone_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_notification_sound(false).expect("sound off");
    quiet_hours_all_day(&mut hub);
    org_call_is_declined(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(
            CallSound::BusyTone,
            DeviceChoice::SystemDefault
        )]
    );
}

#[test]
fn with_the_notification_sound_off_the_end_tone_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_notification_sound(false).expect("sound off");
    org_call_is_hung_up(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn inside_quiet_hours_the_end_tone_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    quiet_hours_all_day(&mut hub);
    org_call_is_hung_up(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn with_the_notification_sound_off_inside_quiet_hours_the_end_tone_still_plays() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.set_hub_notification_sound(false).expect("sound off");
    quiet_hours_all_day(&mut hub);
    org_call_is_hung_up(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault)]
    );
}

#[test]
fn placing_a_new_call_while_the_busy_tone_plays_stops_it_first() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_call_is_declined(&mut hub, &account_id);
    org_places_a_call(&mut hub, &account_id);
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::BusyTone, DeviceChoice::SystemDefault),
            Heard::Stop,
        ]
    );
}

#[test]
fn receiving_a_new_call_while_the_end_tone_plays_stops_it_before_the_ringtone() {
    let (mut hub, account_id, log) = listening_org_hub();
    org_call_is_hung_up(&mut hub, &account_id);
    hub.receive_incoming_call(&account_id, 10);
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::EndTone, DeviceChoice::SystemDefault),
            Heard::Stop,
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
        ]
    );
}

#[test]
fn an_incoming_call_that_ends_unanswered_asks_for_no_busy_tone_and_no_end_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.receive_incoming_call(&account_id, 10);
    for event in [
        xbabel_core::CallEvent::EndKind(xbabel_core::CallEndKind::NoAnswer),
        xbabel_core::CallEvent::State(CallState::Ended),
    ] {
        hub.apply_call_event(account_id.clone(), event);
    }
    assert!(hub.call_banner().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
            Heard::Stop,
        ]
    );
}

#[test]
fn an_incoming_ring_the_caller_cancels_asks_for_no_busy_tone_and_no_end_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    ring_with_offer(&mut hub, &account_id);
    end_ring(&mut hub, &account_id, xbabel_core::CallEndKind::Cancelled);
    assert!(hub.call_banner().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        [
            Heard::Play(CallSound::Ringtone, DeviceChoice::SystemDefault),
            Heard::Stop,
        ]
    );
}

#[test]
fn while_a_device_check_runs_and_no_call_exists_stray_call_events_ask_for_no_call_tone() {
    let (mut hub, account_id, log) = listening_org_hub();
    hub.open_devices_page().expect("Geräte opens");
    hub.start_device_check();
    for event in [
        xbabel_core::CallEvent::Progress(xbabel_core::CallProgress::Ringing),
        xbabel_core::CallEvent::EndKind(xbabel_core::CallEndKind::Declined),
        xbabel_core::CallEvent::State(CallState::Ended),
    ] {
        hub.apply_call_event(account_id.clone(), event);
    }
    assert!(hub.device_check().running);
    assert!(log.borrow().is_empty());
}

#[test]
fn a_stray_end_kind_without_a_call_does_not_reach_the_next_call() {
    let (mut hub, account_id, log) = listening_org_hub();
    let _engine = attach_org_provider(&mut hub, &account_id);
    hub.apply_call_event(
        account_id.clone(),
        xbabel_core::CallEvent::EndKind(xbabel_core::CallEndKind::Declined),
    );
    org_places_a_call(&mut hub, &account_id);
    hub.hangup_call(&account_id).expect("cancel");
    assert!(log.borrow().is_empty());
}

#[test]
fn an_end_kind_left_from_the_last_call_does_not_reach_the_next_call_placed_on_the_account() {
    let (mut hub, account_id, log) = listening_org_hub();
    let _engine = attach_org_provider(&mut hub, &account_id);
    org_places_a_call(&mut hub, &account_id);
    org_connects(&mut hub, &account_id);
    hub.apply_call_event(
        account_id.clone(),
        xbabel_core::CallEvent::EndKind(xbabel_core::CallEndKind::Declined),
    );
    org_places_a_call(&mut hub, &account_id);
    hub.hangup_call(&account_id).expect("cancel");
    assert!(log.borrow().is_empty());
}
