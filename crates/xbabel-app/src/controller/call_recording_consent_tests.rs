use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{CallEvent, ContextKind, InterfaceLanguage, ProviderKind};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

fn hub_in_org_meeting() -> (HubController, AccountId, Rc<RefCell<Vec<String>>>) {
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

#[test]
fn consent_required_at_join_shows_the_recording_consent_strip() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    assert_eq!(hub.recording_consent_view(), None);

    hub.apply_call_event(org, CallEvent::RecordingConsentRequired(true));

    assert_eq!(
        hub.recording_consent_view().map(|view| view.agree_label),
        Some("Zustimmen")
    );
}

#[test]
fn consent_required_later_shows_the_recording_consent_strip() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(
        org.clone(),
        CallEvent::State(xbabel_core::CallState::Connected),
    );
    assert_eq!(hub.recording_consent_view(), None);

    hub.apply_call_event(org, CallEvent::RecordingConsentRequired(true));

    assert_eq!(
        hub.recording_consent_view().map(|view| view.agree_label),
        Some("Zustimmen")
    );
}

#[test]
fn agreeing_on_the_strip_sends_recording_consent() {
    let (mut hub, org, log) = hub_in_org_meeting();
    hub.apply_call_event(org, CallEvent::RecordingConsentRequired(true));

    hub.agree_recording_consent().expect("agree");

    assert!(
        log.borrow().iter().any(|line| line == "recording-consent"),
        "{:?}",
        log.borrow()
    );
}

#[test]
fn a_failed_recording_consent_shows_on_the_strip() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));

    hub.apply_call_event(
        org,
        CallEvent::Notice("calls.notice.confirm_recording_failed".into()),
    );

    assert_eq!(
        hub.recording_consent_view().and_then(|view| view.failure),
        Some("Zustimmen fehlgeschlagen")
    );
}

#[test]
fn consent_first_shows_on_the_recording_consent_strip() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));

    hub.apply_call_event(org, CallEvent::Notice("calls.notice.consent_first".into()));

    assert_eq!(
        hub.recording_consent_view().and_then(|view| view.failure),
        Some("Zuerst zustimmen")
    );
}

#[test]
fn hangup_stays_available_while_recording_consent_is_required() {
    let (mut hub, org, log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));

    hub.hangup_call(&org).expect("hangup");

    assert!(
        log.borrow().iter().any(|line| line == "hangup"),
        "{:?}",
        log.borrow()
    );
    assert_eq!(hub.active_call_account(), None);
}

#[test]
fn unmute_stays_blocked_while_recording_consent_is_required() {
    let (mut hub, org, log) = hub_in_org_meeting();
    hub.mute_call(&org, true).expect("mute");
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));

    let _ = hub.mute_call(&org, false);

    assert!(hub.is_call_muted());
    assert!(
        !log.borrow().iter().any(|line| line == "mute:false"),
        "{:?}",
        log.borrow()
    );
}

#[test]
fn camera_stays_blocked_while_recording_consent_is_required() {
    let (mut hub, org, log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));

    let _ = hub.set_call_camera(&org, true);

    assert!(!hub.active_call_camera());
    assert!(
        !log.borrow().iter().any(|line| line == "camera:true"),
        "{:?}",
        log.borrow()
    );
}

#[test]
fn recording_consent_does_not_count_as_transcript_consent() {
    let mut call = crate::controller::call_transcript_fixture::one_to_one(
        crate::controller::call_transcript_fixture::ungated(),
    );
    call.hub.start_whole_call_transcript();
    let org = call.account_id.clone();
    call.hub
        .apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));
    call.hub.agree_recording_consent().expect("agree");
    call.hub
        .apply_call_event(org, CallEvent::RecordingConsentRequired(false));

    let view = call
        .hub
        .transcript_consent_view()
        .expect("transcript strip");
    assert_eq!(view.chips[0].label, "Ada · wartet");
}

#[test]
fn recording_hint_shows_while_the_cloud_recording_runs() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    assert_eq!(hub.recording_hint(), None);

    hub.apply_call_event(org, CallEvent::RecordingRunning(true));

    assert_eq!(hub.recording_hint(), Some("Aufzeichnung"));
}

#[test]
fn recording_hint_shows_recording_in_english() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.interface_language = InterfaceLanguage::English;

    hub.apply_call_event(org, CallEvent::RecordingRunning(true));

    assert_eq!(hub.recording_hint(), Some("Recording"));
}

#[test]
fn recording_hint_hides_when_the_cloud_recording_stops() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingRunning(true));
    assert_eq!(hub.recording_hint(), Some("Aufzeichnung"));

    hub.apply_call_event(org, CallEvent::RecordingRunning(false));

    assert_eq!(hub.recording_hint(), None);
}

#[test]
fn a_later_meeting_does_not_keep_the_recording_hint_after_hangup() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingRunning(true));
    assert_eq!(hub.recording_hint(), Some("Aufzeichnung"));

    hub.hangup_call(&org).expect("hangup");
    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 11)
        .expect("meeting");

    assert_eq!(hub.recording_hint(), None);
}

#[test]
fn a_later_meeting_does_not_keep_the_recording_hint_after_the_call_ended() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingRunning(true));
    assert_eq!(hub.recording_hint(), Some("Aufzeichnung"));

    hub.apply_call_event(org.clone(), CallEvent::State(xbabel_core::CallState::Ended));
    hub.call_provider_mut(&org)
        .expect("provider")
        .hangup()
        .expect("provider hangup");
    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 11)
        .expect("meeting");

    assert_eq!(hub.recording_hint(), None);
}

#[test]
fn the_cockpit_draws_the_recording_consent_strip_above_transcript_consent() {
    let dial = include_str!("../ui_call_cockpit/dial.rs");
    assert!(dial.contains("recording_consent_view()"));
    assert!(dial.contains("agree_recording_consent("));
    assert!(dial.contains("transcript_consent_view()"));
    let recording = dial
        .find("self.hub.recording_consent_view()")
        .expect("recording consent strip");
    let transcript = dial
        .find("self.hub.transcript_consent_view()")
        .expect("transcript consent strip");
    let toolbar = dial.find("self.render_cockpit_toolbar(").expect("toolbar");
    assert!(toolbar < recording);
    assert!(recording < transcript);
}

#[test]
fn the_cockpit_draws_the_recording_hint_from_the_hub() {
    let dial = include_str!("../ui_call_cockpit/dial.rs");
    assert!(dial.contains("recording_hint()"));
}

#[test]
fn recording_consent_speaks_english_when_the_interface_does() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(org, CallEvent::RecordingConsentRequired(true));

    assert_eq!(
        hub.recording_consent_view().map(|view| view.agree_label),
        Some("Agree")
    );
}

#[test]
fn hangup_clears_the_recording_consent_strip() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));
    assert!(hub.recording_consent_view().is_some());

    hub.hangup_call(&org).expect("hangup");

    assert_eq!(hub.recording_consent_view(), None);
}

#[test]
fn a_later_meeting_does_not_keep_recording_consent_after_hangup() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));
    assert!(hub.recording_consent_view().is_some());

    hub.hangup_call(&org).expect("hangup");
    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 11)
        .expect("meeting");

    assert_eq!(hub.recording_consent_view(), None);
}

#[test]
fn a_later_meeting_does_not_keep_recording_consent_after_the_call_ended() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));
    assert!(hub.recording_consent_view().is_some());

    hub.apply_call_event(org.clone(), CallEvent::State(xbabel_core::CallState::Ended));
    hub.call_provider_mut(&org)
        .expect("provider")
        .hangup()
        .expect("provider hangup");
    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 11)
        .expect("meeting");

    assert_eq!(hub.recording_consent_view(), None);
}

#[test]
fn unmute_works_after_recording_consent_is_no_longer_required() {
    let (mut hub, org, log) = hub_in_org_meeting();
    hub.mute_call(&org, true).expect("mute");
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(true));
    hub.apply_call_event(org.clone(), CallEvent::RecordingConsentRequired(false));

    hub.mute_call(&org, false).expect("unmute");

    assert!(!hub.is_call_muted());
    assert!(
        log.borrow().iter().any(|line| line == "mute:false"),
        "{:?}",
        log.borrow()
    );
}
