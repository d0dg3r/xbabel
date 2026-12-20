//! **RecordingConsent** and the recording hint on a Teams Org **Call** (teams-org-call-surfaces 03).

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallCommand, CallEvent, CallProvider};
use xbabel_teams::org_call::{
    FakeOrgCallTransport, TeamsOrgLibraryCall, map_call_update, to_calling_command,
};
use xbabel_teams::teams_engine::calling::{self, CallUpdate};

#[test]
fn engine_consent_required_becomes_a_hub_call_event() {
    assert_eq!(
        map_call_update(CallUpdate::ConsentRequired(true)),
        vec![CallEvent::RecordingConsentRequired(true)]
    );
}

#[test]
fn engine_consent_cleared_becomes_a_hub_call_event() {
    assert_eq!(
        map_call_update(CallUpdate::ConsentRequired(false)),
        vec![CallEvent::RecordingConsentRequired(false)]
    );
}

#[test]
fn engine_recording_running_becomes_a_hub_call_event() {
    assert_eq!(
        map_call_update(CallUpdate::Recording(true)),
        vec![CallEvent::RecordingRunning(true)]
    );
}

#[test]
fn engine_recording_stopped_becomes_a_hub_call_event() {
    assert_eq!(
        map_call_update(CallUpdate::Recording(false)),
        vec![CallEvent::RecordingRunning(false)]
    );
}

#[test]
fn recording_consent_maps_to_the_engine_consent_command() {
    assert_eq!(
        to_calling_command(&CallCommand::RecordingConsent),
        Some(calling::CallCommand::ConsentToRecording)
    );
}

#[test]
fn start_of_cloud_recording_stays_unmapped() {
    let mapping = include_str!("../src/org_call/calling_command.rs");
    assert!(!mapping.contains("StartRecording"));
}

#[test]
fn stop_of_cloud_recording_stays_unmapped() {
    let mapping = include_str!("../src/org_call/calling_command.rs");
    assert!(!mapping.contains("StopRecording"));
}

#[test]
fn there_is_no_refuse_consent_command() {
    let domain = include_str!("../../xbabel-core/src/domain.rs");
    let mapping = include_str!("../src/org_call/calling_command.rs");
    assert!(!domain.contains("RefuseRecordingConsent"));
    assert!(!mapping.contains("DenyConsent"));
    assert!(!mapping.contains("RefuseConsent"));
}

#[test]
fn the_library_call_hands_recording_consent_to_its_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    call.join_meeting("https://teams.microsoft.com/l/meetup-join/org-room")
        .expect("meeting");

    call.dispatch_call_command(CallCommand::RecordingConsent)
        .expect("consent");

    assert!(
        log.borrow().iter().any(|line| line == "recording-consent"),
        "{:?}",
        log.borrow()
    );
}
