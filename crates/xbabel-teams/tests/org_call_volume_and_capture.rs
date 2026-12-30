//! Volume and recording notice of a connected Teams Org **Call** (teams-engine-upstream-wave-3 ticket 10).

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallCommand, CallEvent, CallProvider};
use xbabel_teams::org_call::{
    FakeOrgCallTransport, TeamsOrgLibraryCall, map_call_update, to_calling_command,
};
use xbabel_teams::teams_engine::calling;

#[test]
fn the_call_volume_maps_to_the_engine_speaker_volume() {
    assert_eq!(
        to_calling_command(&CallCommand::SetSpeakerVolume(40)),
        Some(calling::CallCommand::SetSpeakerVolume(40))
    );
}

#[test]
fn the_library_call_hands_the_volume_to_its_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    call.place_call("19:ada").expect("place");

    call.dispatch_call_command(CallCommand::SetSpeakerVolume(0))
        .expect("volume");

    assert_eq!(
        log.borrow().last().map(String::as_str),
        Some("speaker-volume:0")
    );
}

#[test]
fn a_started_recording_reaches_the_hub_with_its_starter() {
    assert_eq!(
        map_call_update(calling::CallUpdate::CaptureStarted(
            calling::recording::CaptureStart {
                recording: true,
                transcription: false,
                by: Some("8:orgid:ada".into()),
            }
        )),
        [CallEvent::CaptureStarted {
            recording: true,
            transcription: false,
            by: Some("8:orgid:ada".into()),
        }]
    );
}
