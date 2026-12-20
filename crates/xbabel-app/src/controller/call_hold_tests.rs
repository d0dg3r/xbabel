use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{ChatLine, ContextKind, ConversationKind, ConversationSummary, ProviderKind};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

fn hub_in_org_1_1() -> (HubController, AccountId, Rc<RefCell<Vec<String>>>) {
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

#[test]
fn a_connected_org_1_1_call_sends_hold_on() {
    let (mut hub, _org, log) = hub_in_org_1_1();

    hub.hold_call(true).expect("hold");

    assert!(
        log.borrow().iter().any(|line| line == "hold:true"),
        "{:?}",
        log.borrow()
    );
}

#[test]
fn a_connected_org_1_1_call_sends_hold_off() {
    let (mut hub, _org, log) = hub_in_org_1_1();
    hub.hold_call(true).expect("hold");

    hub.hold_call(false).expect("resume");

    assert_eq!(log.borrow().last().map(String::as_str), Some("hold:false"));
}

#[test]
fn a_meeting_call_sends_no_hold() {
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
        org,
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.join_meeting_link("https://teams.microsoft.com/l/meetup-join/org-room", 11)
        .expect("meeting");

    let _ = hub.hold_call(true);

    assert!(
        !log.borrow().iter().any(|line| line.starts_with("hold:")),
        "{:?}",
        log.borrow()
    );
}

#[test]
fn local_hold_reports_gehalten_in_german() {
    let (mut hub, org, _log) = hub_in_org_1_1();

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.status),
        Some("Gehalten")
    );
}

#[test]
fn local_hold_reports_on_hold_in_english() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.interface_language = InterfaceLanguage::English;

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.status),
        Some("On hold")
    );
}

#[test]
fn local_hold_offers_fortsetzen_in_german() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );

    assert_eq!(
        hub.call_hold_view().map(|view| view.button_label),
        Some("Fortsetzen")
    );
}

#[test]
fn local_hold_offers_resume_in_english() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );

    assert_eq!(
        hub.call_hold_view().map(|view| view.button_label),
        Some("Resume")
    );
}

#[test]
fn remote_hold_reports_die_gegenseite_haelt_in_german() {
    let (mut hub, org, _log) = hub_in_org_1_1();

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Remote),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.status),
        Some("Die Gegenseite hält")
    );
}

#[test]
fn remote_hold_reports_the_other_side_is_holding_in_english() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Remote),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.status),
        Some("The other side is holding")
    );
}

#[test]
fn remote_hold_offers_no_resume() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Remote),
    );

    assert_eq!(
        hub.call_hold_view().map(|view| view.button_label),
        Some("Halten")
    );
}

#[test]
fn remote_hold_offers_hold_in_english() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.interface_language = InterfaceLanguage::English;
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Remote),
    );

    assert_eq!(
        hub.call_hold_view().map(|view| view.button_label),
        Some("Hold")
    );
}

#[test]
fn local_hold_still_sends_while_the_other_side_holds() {
    let (mut hub, org, log) = hub_in_org_1_1();
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Remote),
    );

    hub.hold_call(true).expect("local hold");

    assert!(
        log.borrow().iter().any(|line| line == "hold:true"),
        "{:?}",
        log.borrow()
    );
}

#[test]
fn a_hold_failure_shows_once_in_the_cockpit() {
    let (mut hub, org, _log) = hub_in_org_1_1();

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Notice("calls.notice.hold_failed".into()),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.failure),
        Some("Halten fehlgeschlagen")
    );
}

#[test]
fn a_hold_failure_shows_hold_failed_in_english() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.interface_language = InterfaceLanguage::English;

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Notice("calls.notice.hold_failed".into()),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.failure),
        Some("Hold failed")
    );
}

#[test]
fn a_resume_failure_shows_once_in_the_cockpit() {
    let (mut hub, org, _log) = hub_in_org_1_1();

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Notice("calls.notice.resume_failed".into()),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.failure),
        Some("Fortsetzen fehlgeschlagen")
    );
}

#[test]
fn a_resume_failure_shows_resume_failed_in_english() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.interface_language = InterfaceLanguage::English;

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Notice("calls.notice.resume_failed".into()),
    );

    assert_eq!(
        hub.call_hold_view().and_then(|view| view.failure),
        Some("Resume failed")
    );
}

#[test]
fn hold_leaves_mute_as_the_engine_left_it() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.mute_call(&org, true).expect("mute");

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );

    assert!(hub.is_call_muted());
}

#[test]
fn hold_leaves_camera_as_the_engine_left_it() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(org.clone(), xbabel_core::CallEvent::Camera(true));

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );

    assert!(hub.active_call_camera());
}

#[test]
fn hold_leaves_share_as_the_engine_left_it() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(
        org.clone(),
        xbabel_core::CallEvent::LocalShare(Some("Bildschirm".into())),
    );

    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );

    assert!(hub.call_share_toolbar_state().sharing);
}

#[test]
fn resume_leaves_camera_off_until_the_user_turns_it_on() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(org.clone(), xbabel_core::CallEvent::Camera(true));
    hub.apply_call_event(
        org.clone(),
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );
    hub.apply_call_event(org.clone(), xbabel_core::CallEvent::Camera(false));

    hub.hold_call(false).expect("resume");
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Active),
    );

    assert!(!hub.active_call_camera());
}

#[test]
fn resume_leaves_share_off_until_the_user_turns_it_on() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(
        org.clone(),
        xbabel_core::CallEvent::LocalShare(Some("Bildschirm".into())),
    );
    hub.apply_call_event(
        org.clone(),
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );
    hub.apply_call_event(org.clone(), xbabel_core::CallEvent::LocalShare(None));

    hub.hold_call(false).expect("resume");
    hub.apply_call_event(
        org,
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Active),
    );

    assert!(!hub.call_share_toolbar_state().sharing);
}

#[test]
fn a_later_1_1_does_not_keep_hold_after_hangup() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(
        org.clone(),
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );
    assert_eq!(
        hub.call_hold_view().and_then(|view| view.status),
        Some("Gehalten")
    );

    hub.hangup_call(&org).expect("hangup");
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    assert_eq!(hub.call_hold_view().and_then(|view| view.status), None);
}

#[test]
fn a_later_1_1_does_not_keep_hold_after_the_call_ended() {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(
        org.clone(),
        xbabel_core::CallEvent::Hold(xbabel_core::CallHoldState::Local),
    );
    assert_eq!(
        hub.call_hold_view().and_then(|view| view.status),
        Some("Gehalten")
    );

    hub.apply_call_event(org.clone(), xbabel_core::CallEvent::State(CallState::Ended));
    hub.call_provider_mut(&org)
        .expect("provider")
        .hangup()
        .expect("provider hangup");
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    assert_eq!(hub.call_hold_view().and_then(|view| view.status), None);
}

#[test]
fn a_sip_call_offers_no_teams_org_hold() {
    use xbabel_core::SipTransport;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let endpoint_id = hub
        .add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");

    assert_eq!(hub.call_hold_view(), None);
}

#[test]
fn a_jitsi_call_offers_no_teams_org_hold() {
    struct FakeJitsiCall {
        account_id: AccountId,
    }
    impl CallProvider for FakeJitsiCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            Some(CallState::Connected)
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Err(ProviderError::unsupported("place_call"))
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            Err(ProviderError::unsupported("answer"))
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Err(ProviderError::unsupported("reject"))
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account_id = super::jitsi_meeting::jitsi_hub_account_id();
    hub.attach_call_provider(Box::new(FakeJitsiCall {
        account_id: account_id.clone(),
    }));
    hub.apply_reported_call(account_id, Some(CallState::Connected));

    assert_eq!(hub.call_hold_view(), None);
}

#[test]
fn a_teams_personal_call_offers_no_teams_org_hold() {
    let personal = AccountId("teams-personal".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: personal.clone(),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_personal_library_call(xbabel_teams::personal_call::TeamsPersonalLibraryCall::new(
        personal.clone(),
    ));
    hub.apply_reported_call(personal, Some(CallState::Connected));

    assert_eq!(hub.call_hold_view(), None);
}

#[test]
fn the_dock_draws_hold_and_resume_from_the_controller() {
    let dock = include_str!("../ui_call_cockpit/media.rs");
    let hold = include_str!("../ui_call_cockpit/hold.rs");
    let shell = include_str!("../ui_call_cockpit/mod.rs");
    assert!(hold.contains("call_hold_view()"));
    assert!(hold.contains("ToggleHold"));
    assert!(shell.contains("hold_call("));
    assert!(dock.contains("render_call_hold_button("));
    assert!(dock.contains("call-dock-hangup"));
    assert!(dock.contains("ToggleMute"));
    assert!(dock.contains("ToggleCamera"));
    assert!(dock.contains("ToggleScreenShare"));
}
