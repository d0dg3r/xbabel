use super::*;

#[test]
fn directory_dropdown_searches_across_org_and_personal_filtered_by_context() {
    let (mut hub, _org, _personal) = hub_with_org_and_personal_directory();
    assert!(!hub.directory_dropdown_open());

    let all_rows = hub
        .search_directory_in_context("a")
        .expect("All context should search Org and Personal");
    assert!(hub.directory_dropdown_open());
    assert_eq!(all_rows.len(), 2);

    hub.set_context_filter(ContextFilter::Work);
    let work_rows = hub.visible_directory_dropdown_rows();
    assert_eq!(work_rows.len(), 1);
    assert_eq!(work_rows[0].directory_person.id, "ada-org");
    assert_eq!(work_rows[0].context, ContextKind::Work);

    hub.set_context_filter(ContextFilter::Personal);
    let personal_rows = hub.visible_directory_dropdown_rows();
    assert_eq!(personal_rows.len(), 1);
    assert_eq!(personal_rows[0].directory_person.id, "mia-personal");
    assert_eq!(personal_rows[0].context, ContextKind::Personal);

    hub.close_directory_dropdown();
    assert!(!hub.directory_dropdown_open());
}

#[test]
fn directory_dropdown_open_chat_resolves_live_org_conversation_and_closes_dropdown() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{AddressBookEntry, PersonId};
    use xbabel_teams::org_chat::{OrgChatsvcDirectoryTransport, TeamsOrgLibraryChat};
    use xbabel_teams::teams_engine::chatsvc::SearchIdentity;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = LiveOrgDirectoryFakeTransport {
        answers: Arc::new(Mutex::new(
            vec![
                serde_json::json!({
                    "Groups": [{
                        "Type": "People",
                        "Suggestions": [{
                            "DisplayName": "Grace Hopper",
                            "EmailAddresses": ["grace@contoso.example"],
                            "MRI": "8:orgid:grace-id",
                            "ExternalDirectoryObjectId": "grace-id",
                            "PeopleType": "Person"
                        }]
                    }]
                }),
                serde_json::json!({
                    "location": "https://emea.ng.msg.teams.microsoft.com/v1/threads/19%3Acanonical-live-open%40unq.gbl.spaces"
                }),
            ]
            .into(),
        )),
        urls: Arc::new(Mutex::new(Vec::new())),
    };
    let urls = Arc::clone(&transport.urls);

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
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "carddav-1".into(),
            display_name: "Grace Hopper".into(),
            emails: vec!["grace@contoso.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    let sources_before = hub.config.address_book_sources.len();
    hub.note_live_session(org.clone(), 9222);
    let live = OrgChatsvcDirectoryTransport::new(
        transport,
        SearchIdentity {
            user_id: "me-aad".into(),
            tenant_id: "tenant".into(),
        },
        "me-aad",
        "emea",
    );
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_live_directory(runtime.handle().clone(), Arc::new(live)),
    );
    hub.set_section(HubSection::Calls);

    let rows = hub
        .search_directory_in_context("Grace")
        .expect("live Org dropdown search");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].linked_person_id,
        Some(PersonId("person:grace@contoso.example".into()))
    );
    assert_eq!(hub.config.address_book_sources.len(), sources_before);

    let (conversation, _participant) = hub
        .open_directory_person_from_dropdown(&rows[0].directory_person)
        .expect("open from dropdown must create canonical 1:1 Conversation");
    assert_eq!(conversation.id, "19:canonical-live-open@unq.gbl.spaces");
    assert_eq!(
        hub.open_thread().map(|t| t.conversation_id.as_str()),
        Some("19:canonical-live-open@unq.gbl.spaces")
    );
    assert!(!hub.directory_dropdown_open());
    assert_eq!(hub.section(), HubSection::Chats);
    assert!(
        urls.lock()
            .unwrap()
            .iter()
            .any(|u| u.ends_with("/v1/threads")),
        "expected ThreadMembers::create_one_to_one call"
    );
}

#[test]
fn directory_dropdown_org_anrufen_resolves_live_conversation_before_dialing() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::{Arc, Mutex};
    use xbabel_core::CallStartMedia;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::{OrgChatsvcDirectoryTransport, TeamsOrgLibraryChat};
    use xbabel_teams::teams_engine::chatsvc::SearchIdentity;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = LiveOrgDirectoryFakeTransport {
        answers: Arc::new(Mutex::new(
            vec![
                serde_json::json!({
                    "Groups": [{
                        "Type": "People",
                        "Suggestions": [{
                            "DisplayName": "Grace Hopper",
                            "EmailAddresses": ["grace@contoso.example"],
                            "MRI": "8:orgid:grace-id",
                            "ExternalDirectoryObjectId": "grace-id",
                            "PeopleType": "Person"
                        }]
                    }]
                }),
                serde_json::json!({
                    "location": "https://emea.ng.msg.teams.microsoft.com/v1/threads/19%3Acanonical-call-id%40unq.gbl.spaces"
                }),
            ]
            .into(),
        )),
        urls: Arc::new(Mutex::new(Vec::new())),
    };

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
    hub.note_live_session(org.clone(), 9222);
    let live = OrgChatsvcDirectoryTransport::new(
        transport,
        SearchIdentity {
            user_id: "me-aad".into(),
            tenant_id: "tenant".into(),
        },
        "me-aad",
        "emea",
    );
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_live_directory(runtime.handle().clone(), Arc::new(live)),
    );
    let call_log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&call_log)),
    ));

    let rows = hub
        .search_directory_in_context("Grace")
        .expect("live Org dropdown search");
    assert!(hub.directory_dropdown_open());
    let actions = rows[0].call_actions.expect("Org row exposes call actions");
    assert!(actions.can_dial);
    assert!(!actions.wave2_unavailable);

    hub.call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
        .expect("Org Anrufen resolves canonical 1:1 Conversation and dials");

    assert_eq!(
        hub.active_call_conversation_id(),
        Some("19:canonical-call-id@unq.gbl.spaces")
    );
    assert_eq!(
        call_log.borrow().first().map(String::as_str),
        Some("place:19:canonical-call-id@unq.gbl.spaces")
    );
    assert!(!hub.directory_dropdown_open());
}

#[test]
fn directory_dropdown_personal_anrufen_surfaces_wave2_notice_without_crashing() {
    use xbabel_core::CallStartMedia;

    let (mut hub, _org, _personal) = hub_with_org_and_personal_directory();
    hub.set_context_filter(ContextFilter::Personal);

    let rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");
    assert_eq!(rows.len(), 1);
    let actions = rows[0]
        .call_actions
        .expect("Personal row must expose parity Anrufen/Video layout");
    assert!(!actions.can_dial);
    assert!(actions.wave2_unavailable);
    assert_eq!(actions.audio_label, "Anrufen");
    assert_eq!(actions.video_label, "Video");

    let person = rows[0].directory_person.clone();
    let err = hub
        .call_directory_person(&person, CallStartMedia::Audio)
        .expect_err("Personal Anrufen must report Wave-2 unavailable without dialing");
    assert!(
        err.message.contains("noch nicht bereit") && err.message.contains("Mia Keller"),
        "German Wave-2 message expected, got {}",
        err.message
    );
    assert_eq!(hub.chat_error(), Some(err.message.as_str()));
    assert!(hub.active_call_account().is_none());
    assert!(hub.active_stage().is_none());

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("switch to English");
    let en_err = hub
        .call_directory_person(&person, CallStartMedia::Video)
        .expect_err("Personal Video must report Wave-2 unavailable in English");
    let shown = hub.settings_shown_message(&en_err.message);
    assert!(
        shown.contains("not ready") && shown.contains("Mia Keller"),
        "English shell Wave-2 message expected, got {shown}"
    );
    assert!(hub.active_call_account().is_none());
    assert!(hub.active_stage().is_none());
}

#[test]
fn directory_dropdown_personal_anrufen_places_audio_call_dialing_then_connected() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakePersonalCallTransport::recording(Rc::clone(&log));
    let remote_answered = transport.remote_answered();
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        transport,
    ));
    hub.set_context_filter(ContextFilter::Personal);

    let rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");
    assert_eq!(rows.len(), 1);
    let actions = rows[0].call_actions.expect("Personal row exposes Anrufen");
    assert!(actions.can_dial);
    assert!(!actions.wave2_unavailable);

    hub.call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
        .expect("Personal Anrufen places an audio Call");

    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert!(hub.active_stage().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        ["place:19:me-personal_mia-personal@unq.gbl.spaces".to_string()]
    );

    remote_answered.set(true);
    hub.follow_call_state();
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(hub.active_stage().is_none());
    assert!(!hub.active_call_camera());
}

#[test]
fn directory_dropdown_personal_video_starts_call_with_camera_on() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakePersonalCallTransport::recording(Rc::clone(&log));
    let remote_answered = transport.remote_answered();
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        transport,
    ));
    hub.set_context_filter(ContextFilter::Personal);

    let rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");
    let person = rows[0].directory_person.clone();
    hub.call_directory_person(&person, CallStartMedia::Video)
        .expect("Personal Video places a Call with the camera on");

    assert!(hub.active_call_camera());
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert!(hub.active_stage().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        ["video:19:me-personal_mia-personal@unq.gbl.spaces".to_string()]
    );

    remote_answered.set(true);
    hub.follow_call_state();
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(hub.active_call_camera());
    assert!(hub.active_stage().is_none());
}
