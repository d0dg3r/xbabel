use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{
    CallEvent, ChatLine, ContextKind, ConversationKind, ConversationSummary, ProviderKind,
};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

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
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "hi")],
            1000,
        ),
    );
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    (hub, org, log)
}

fn waiting(id: &str, name: &str) -> Participant {
    Participant {
        id: id.into(),
        display_name: name.into(),
        email: None,
    }
}

#[test]
fn a_waiting_participant_is_marked_and_offers_admit_in_german() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    assert_eq!(hub.call_lobby_view(), None, "nobody waits yet");

    hub.apply_call_event(org, CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]));

    assert_eq!(
        hub.call_lobby_view(),
        Some(CallLobbyViewModel {
            rows: vec![CallLobbyRow {
                participant_id: "8:orgid:bo".into(),
                display_name: "Bo".into(),
                origin_mark: None,
                waiting_label: "Wartet",
                admit_label: "Zulassen",
            }],
            admit_all_label: "Alle zulassen",
            failure: None,
        })
    );
}

#[test]
fn the_lobby_speaks_english_when_the_interface_does() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(org, CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]));

    let view = hub.call_lobby_view().expect("lobby");
    assert_eq!(
        (view.rows[0].waiting_label, view.rows[0].admit_label),
        ("Waiting", "Admit")
    );
    assert_eq!(view.admit_all_label, "Admit all");
}

#[test]
fn admit_and_admit_all_reach_the_call_provider() {
    let (mut hub, org, log) = hub_in_org_meeting();
    hub.apply_call_event(
        org,
        CallEvent::Lobby(vec![
            waiting("8:orgid:bo", "Bo"),
            waiting("8:orgid:cy", "Cy"),
        ]),
    );

    hub.admit_call_participant("8:orgid:bo").expect("admit");
    hub.admit_all_call_participants().expect("admit all");

    let log = log.borrow();
    assert!(log.contains(&"admit:8:orgid:bo".to_string()), "{log:?}");
    assert_eq!(log.last().map(String::as_str), Some("admit-all"));
}

#[test]
fn an_empty_lobby_or_an_ended_call_clears_the_waiting_marks() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );
    hub.apply_call_event(org.clone(), CallEvent::Lobby(Vec::new()));
    assert_eq!(hub.call_lobby_view(), None);

    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );
    hub.apply_call_event(org, CallEvent::State(CallState::Ended));
    assert_eq!(hub.call_lobby_view(), None);
}

#[test]
fn admit_without_a_live_call_is_refused() {
    let (mut hub, org, log) = hub_in_org_meeting();
    hub.apply_call_event(org, CallEvent::State(CallState::Ended));

    assert!(hub.admit_all_call_participants().is_err());
    assert!(!log.borrow().iter().any(|line| line.starts_with("admit")));
}

#[test]
fn the_cockpit_draws_the_lobby_and_sends_admit_through_the_hub() {
    let bar = include_str!("../ui_call_cockpit/lobby_bar.rs");
    assert!(bar.contains("call_lobby_view()"));
    assert!(bar.contains("admit_call_participant("));
    assert!(bar.contains("admit_all_call_participants()"));
    let cockpit = include_str!("../ui_call_cockpit/media.rs");
    assert!(cockpit.contains("render_call_lobby_bar("));
}

#[test]
fn self_lobby_wait_shows_the_waiting_line() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    assert_eq!(hub.call_lobby_wait_view(), None);

    hub.apply_call_event(org, CallEvent::LobbyWait(true));

    assert_eq!(
        hub.call_lobby_wait_view().map(|view| view.title),
        Some("Warten auf einen Moderator")
    );
}

#[test]
fn hangup_ends_the_self_lobby_wait() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::LobbyWait(true));
    assert!(hub.call_lobby_wait_view().is_some());

    hub.hangup_call(&org).expect("hangup");

    assert_eq!(hub.call_lobby_wait_view(), None);
    assert_eq!(hub.active_call_account(), None);
}

#[test]
fn admit_from_the_lobby_returns_the_normal_call_surface() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::LobbyWait(true));
    assert!(hub.call_lobby_wait_view().is_some());

    hub.apply_call_event(org.clone(), CallEvent::LobbyWait(false));

    assert_eq!(hub.call_lobby_wait_view(), None);
    assert_eq!(hub.active_call_account(), Some(&org));
}

#[test]
fn a_later_call_does_not_keep_the_lobby_wait_after_hangup() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(org.clone(), CallEvent::LobbyWait(true));
    hub.hangup_call(&org).expect("hangup");

    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    assert_eq!(hub.call_lobby_wait_view(), None);
}

#[test]
fn a_refused_admit_shows_once_on_the_lobby_bar() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );

    hub.apply_call_event(org, CallEvent::Notice("calls.notice.admit_failed".into()));

    assert_eq!(
        hub.call_lobby_view().and_then(|view| view.failure),
        Some("Zulassen fehlgeschlagen")
    );
}

#[test]
fn a_refused_admit_shows_admit_failed_in_english() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );

    hub.apply_call_event(org, CallEvent::Notice("calls.notice.admit_failed".into()));

    assert_eq!(
        hub.call_lobby_view().and_then(|view| view.failure),
        Some("Admit failed")
    );
}

#[test]
fn a_refused_admit_all_shows_once_on_the_lobby_bar() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );

    hub.apply_call_event(
        org,
        CallEvent::Notice("calls.notice.admit_all_failed".into()),
    );

    assert_eq!(
        hub.call_lobby_view().and_then(|view| view.failure),
        Some("Alle zulassen fehlgeschlagen")
    );
}

#[test]
fn a_refused_admit_all_shows_admit_all_failed_in_english() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );

    hub.apply_call_event(
        org,
        CallEvent::Notice("calls.notice.admit_all_failed".into()),
    );

    assert_eq!(
        hub.call_lobby_view().and_then(|view| view.failure),
        Some("Admit all failed")
    );
}

#[test]
fn a_refused_admit_keeps_admit_and_admit_all() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );
    hub.apply_call_event(org, CallEvent::Notice("calls.notice.admit_failed".into()));

    let view = hub.call_lobby_view().expect("lobby");
    assert_eq!(view.rows[0].admit_label, "Zulassen");
    assert_eq!(view.admit_all_label, "Alle zulassen");
}

#[test]
fn self_lobby_wait_speaks_english_when_the_interface_does() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(org, CallEvent::LobbyWait(true));

    assert_eq!(
        hub.call_lobby_wait_view().map(|view| view.title),
        Some("Waiting for a moderator")
    );
}

#[test]
fn the_cockpit_draws_the_lobby_wait_and_hangup_from_the_hub() {
    let wait = include_str!("../ui_call_cockpit/lobby_wait.rs");
    assert!(wait.contains("call_lobby_wait_view()"));
    assert!(wait.contains("hangup_call("));
    let calls = include_str!("../ui_calendar/calls.rs");
    assert!(calls.contains("render_org_lobby_wait("));
}

#[test]
fn lobby_wait_hangup_notifies_the_calls_surface() {
    let wait = include_str!("../ui_call_cockpit/lobby_wait.rs");
    assert!(wait.contains("cx.notify()"));
}

#[test]
fn the_lobby_bar_draws_the_admit_failure_from_the_controller() {
    let bar = include_str!("../ui_call_cockpit/lobby_bar.rs");
    assert!(bar.contains("lobby.failure"));
}

#[test]
fn jitsi_wait_stays_the_jitsi_path() {
    let calls = include_str!("../ui_calendar/calls.rs");
    assert!(calls.contains("jitsi_join_prompt()"));
    assert!(calls.contains("render_jitsi_join_wait("));
    let jitsi = include_str!("../ui_call_cockpit/jitsi_wait.rs");
    assert!(!jitsi.contains("call_lobby_wait_view()"));
}

#[test]
fn the_lobby_bar_offers_admit_and_no_deny() {
    let bar = include_str!("../ui_call_cockpit/lobby_bar.rs");
    assert!(bar.contains("admit_call_participant("));
    assert!(bar.contains("admit_all_call_participants()"));
    assert!(!bar.contains("Ablehnen"));
    assert!(!bar.contains("Deny"));
}

#[test]
fn a_new_admit_try_clears_the_previous_lobby_failure() {
    let (mut hub, org, _log) = hub_in_org_meeting();
    hub.apply_call_event(
        org.clone(),
        CallEvent::Lobby(vec![waiting("8:orgid:bo", "Bo")]),
    );
    hub.apply_call_event(org, CallEvent::Notice("calls.notice.admit_failed".into()));
    assert_eq!(
        hub.call_lobby_view().and_then(|view| view.failure),
        Some("Zulassen fehlgeschlagen")
    );

    hub.admit_call_participant("8:orgid:bo").expect("admit");

    assert_eq!(hub.call_lobby_view().and_then(|view| view.failure), None);
}
