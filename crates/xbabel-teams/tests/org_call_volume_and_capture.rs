//! Volume, recording notice, presented content and own video of a connected Teams Org **Call** (teams-engine-upstream-wave-3 ticket 10).

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{
    AccountId, CallCommand, CallEvent, CallProvider, OwnVideoHealth, PresentedContent,
};
use xbabel_teams::org_call::{
    FakeOrgCallTransport, TeamsOrgLibraryCall, map_call_health, map_call_update, to_calling_command,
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

#[test]
fn a_presented_whiteboard_or_file_reaches_the_hub_and_goes_again() {
    let share = calling::whiteboard::ContentShare {
        session_id: "s1".into(),
        presenter: Some("8:orgid:ada".into()),
        subject: "plan.pptx".into(),
        url: None,
        whiteboard: false,
    };
    assert_eq!(
        map_call_update(calling::CallUpdate::Whiteboard(Some(share))),
        [CallEvent::PresentedContent(Some(PresentedContent {
            presenter: Some("8:orgid:ada".into()),
            title: "plan.pptx".into(),
            whiteboard: false,
        }))]
    );
    assert_eq!(
        map_call_update(calling::CallUpdate::Whiteboard(None)),
        [CallEvent::PresentedContent(None)]
    );
}

#[test]
fn the_health_carries_our_own_video_only_while_we_send_one() {
    let health = |sample| calling::CallHealth {
        level: calling::NetworkLevel::Good,
        cpu_limited: false,
        sample,
        transport: calling::TransportDetails::default(),
        path: calling::MediaPath::Direct,
    };
    let sending = calling::HealthSample {
        video_sent_kbps: 1499.6,
        video_fps: 29.7,
        video_width: 1280,
        video_height: 720,
        ..Default::default()
    };
    assert_eq!(
        map_call_health(&health(sending)).own_video,
        Some(OwnVideoHealth {
            width: 1280,
            height: 720,
            frames_per_second: 30,
            kilobits_per_second: 1500,
        })
    );
    assert_eq!(map_call_health(&health(Default::default())).own_video, None);
}
