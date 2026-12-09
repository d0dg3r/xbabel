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
