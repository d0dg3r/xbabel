use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{CallEvent, ContextKind, InterfaceLanguage, ProviderKind};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

pub(in crate::controller) fn hub_in_org_meeting()
-> (HubController, AccountId, Rc<RefCell<Vec<String>>>) {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 11)
        .expect("meeting");
    (hub, org, log)
}

fn text(hub: &HubController) -> Option<String> {
    hub.call_notice_view().map(|view| view.text)
}

fn both_languages(hub: &mut HubController) -> [Option<String>; 2] {
    [InterfaceLanguage::German, InterfaceLanguage::English].map(|language| {
        hub.interface_language = language;
        text(hub)
    })
}

fn notice(hub: &mut HubController, account: &AccountId, key: &str) {
    hub.apply_call_event(account.clone(), CallEvent::Notice(key.into()));
}

fn capture(recording: bool, transcription: bool, by: Option<&str>) -> CallEvent {
    CallEvent::CaptureStarted {
        recording,
        transcription,
        by: by.map(str::to_owned),
    }
}

fn ada_in_the_call(hub: &mut HubController, account: &AccountId) {
    hub.apply_call_event(
        account.clone(),
        CallEvent::Media(xbabel_core::CallMediaSurface {
            tiles: vec![xbabel_core::CallTile {
                participant: xbabel_core::Participant {
                    id: "8:orgid:ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                },
            }],
            shared_screen: None,
        }),
    );
}

#[test]
fn speaking_while_muted_shows_in_both_languages_until_unmute() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.mute_call(&org, true).expect("mute");

    notice(&mut hub, &org, "calls.notice.speaking_while_muted");

    assert_eq!(
        both_languages(&mut hub),
        [
            Some("Du sprichst, aber dein Mikrofon ist stumm".to_owned()),
            Some("You are speaking, but your microphone is muted".to_owned()),
        ]
    );
    hub.mute_call(&org, false).expect("unmute");
    assert_eq!(text(&hub), None);
}

#[test]
fn a_mute_by_someone_else_shows_until_the_provider_reports_unmuted() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::Muted(true));

    notice(&mut hub, &org, "calls.notice.muted_by_someone");

    assert_eq!(
        both_languages(&mut hub),
        [
            Some("Jemand hat dich stummgeschaltet".to_owned()),
            Some("Someone muted you".to_owned()),
        ]
    );
    hub.apply_call_event(org, CallEvent::Muted(false));
    assert_eq!(text(&hub), None);
}

#[test]
fn the_person_who_started_a_recording_is_named_until_it_stops() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    ada_in_the_call(&mut hub, &org);
    hub.apply_call_event(org.clone(), CallEvent::RecordingRunning(true));

    hub.apply_call_event(org.clone(), capture(true, false, Some("8:orgid:ada")));

    assert_eq!(
        both_languages(&mut hub),
        [
            Some("Ada hat die Aufzeichnung gestartet".to_owned()),
            Some("Ada started the recording".to_owned()),
        ]
    );
    hub.apply_call_event(org, CallEvent::RecordingRunning(false));
    assert_eq!(text(&hub), None);
}

#[test]
fn a_transcription_and_an_unknown_starter_have_their_own_lines() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    ada_in_the_call(&mut hub, &org);

    hub.apply_call_event(org.clone(), capture(false, true, Some("8:orgid:ada")));
    assert_eq!(
        both_languages(&mut hub),
        [
            Some("Ada hat die Transkription gestartet".to_owned()),
            Some("Ada started the transcription".to_owned()),
        ]
    );

    hub.apply_call_event(org.clone(), capture(true, true, None));
    assert_eq!(
        both_languages(&mut hub),
        [
            Some("Aufzeichnung und Transkription wurden gestartet".to_owned()),
            Some("The recording and transcription were started".to_owned()),
        ]
    );

    hub.apply_call_event(org, capture(true, false, Some("8:orgid:stranger")));
    assert_eq!(
        both_languages(&mut hub),
        [
            Some("Die Aufzeichnung wurde gestartet".to_owned()),
            Some("The recording was started".to_owned()),
        ]
    );
}

#[test]
fn closing_the_notice_and_the_end_of_the_call_remove_it() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), capture(true, false, None));
    assert_eq!(
        hub.call_notice_view().expect("notice").dismiss_label,
        "Schliessen"
    );
    hub.dismiss_call_notice();
    assert_eq!(text(&hub), None);

    hub.apply_call_event(org.clone(), capture(true, false, None));
    assert!(text(&hub).is_some());
    hub.hangup_call(&org).expect("hangup");
    hub.apply_call_event(org, CallEvent::State(CallState::Connected));
    assert_eq!(text(&hub), None);
}

#[test]
fn other_engine_notices_stay_silent_here() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    notice(&mut hub, &org, "calls.notice.hold_failed");
    assert_eq!(text(&hub), None);
}

#[test]
fn the_media_stage_shows_the_notice_bar() {
    let bar = include_str!("../ui_call_cockpit/notice_bar.rs");
    assert!(bar.contains("call_notice_view()"));
    assert!(bar.contains("dismiss_call_notice()"));
    let cockpit = include_str!("../ui_call_cockpit/media.rs");
    assert!(cockpit.contains("render_call_notice_bar("));
}
