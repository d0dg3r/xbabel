//! Personal audio Call transport — headless, no browser, no tokens.

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallEvent, CallProgress, CallProvider, CallStartMedia, CallState};
use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

#[test]
fn personal_audio_place_reports_progress_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakePersonalCallTransport::recording(Rc::clone(&log));
    let remote_answered = transport.remote_answered();
    let mut call =
        TeamsPersonalLibraryCall::connected(AccountId("teams-personal".into()), transport);
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";

    call.place_call_with_media(conversation_id, CallStartMedia::Audio)
        .expect("Personal audio place accepts a 1:1 Conversation");

    assert_eq!(
        log.borrow().as_slice(),
        [format!("place:{conversation_id}")],
        "transport log is the Conversation id only"
    );
    assert_eq!(call.call_state(), Some(CallState::Dialing));
    let progress = call.drain_call_events();
    assert!(
        progress.contains(&CallEvent::Progress(CallProgress::Calling)),
        "Call progress must include Calling, got {progress:?}"
    );
    assert!(
        progress.iter().all(progress_event_has_no_secret),
        "Call progress must not carry tokens or passwords: {progress:?}"
    );

    remote_answered.set(true);
    assert_eq!(call.call_state(), Some(CallState::Connected));
    let connected = call.drain_call_events();
    assert!(
        connected.contains(&CallEvent::State(CallState::Connected)),
        "answered transport must report Connected, got {connected:?}"
    );
    assert!(
        connected.iter().all(progress_event_has_no_secret),
        "Connected report must not carry tokens or passwords: {connected:?}"
    );
}

#[test]
fn personal_call_transport_distinguishes_audio_start_from_video_start() {
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";

    let audio_log = Rc::new(RefCell::new(Vec::new()));
    let mut audio = TeamsPersonalLibraryCall::connected(
        AccountId("teams-personal".into()),
        FakePersonalCallTransport::recording(Rc::clone(&audio_log)),
    );
    audio
        .place_call_with_media(conversation_id, CallStartMedia::Audio)
        .expect("audio start");
    assert_eq!(
        audio_log.borrow().as_slice(),
        [format!("place:{conversation_id}")]
    );

    let video_log = Rc::new(RefCell::new(Vec::new()));
    let mut video = TeamsPersonalLibraryCall::connected(
        AccountId("teams-personal".into()),
        FakePersonalCallTransport::recording(Rc::clone(&video_log)),
    );
    video
        .place_call_with_media(conversation_id, CallStartMedia::Video)
        .expect("video start");
    assert_eq!(
        video_log.borrow().as_slice(),
        [format!("video:{conversation_id}")]
    );
}

fn progress_event_has_no_secret(event: &CallEvent) -> bool {
    let rendered = format!("{event:?}");
    !rendered.contains("skypetoken")
        && !rendered.contains("password")
        && !rendered.contains("Bearer")
}
