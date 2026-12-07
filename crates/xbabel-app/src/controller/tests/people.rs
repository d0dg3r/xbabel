use super::*;

#[test]
fn directory_search_links_matching_person_without_address_book_entry() {
    use xbabel_core::{
        AddressBookEntry, ConversationKind, ConversationSummary, DirectoryPerson, PersonId,
    };
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-org".into()),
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
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@contoso.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    let address_book_before = hub.config.address_book_sources.len();
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:existing@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Existing".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_directory_hits(vec![DirectoryPerson {
            id: "ada-id".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Ada Lovelace".into(),
            email: Some("ada@contoso.example".into()),
        }]),
    );
    hub.refresh_live_inbox();

    let hits = hub
        .search_directory_people(&AccountId("teams-org".into()), "Ada")
        .expect("directory search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].directory_person.id, "ada-id");
    assert_eq!(
        hits[0].linked_person_id,
        Some(PersonId("person:ada@contoso.example".into()))
    );
    assert_eq!(
        hub.config.address_book_sources.len(),
        address_book_before,
        "DirectoryPerson must not invent an AddressBookSource entry"
    );
    assert_eq!(hub.visible_conversations()[0].title, "Existing");
}

#[test]
fn opening_directory_person_starts_conversation_in_hub() {
    use xbabel_core::{ConversationKind, DirectoryPerson};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-org".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
            .with_my_user_id("me")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-id".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@contoso.example".into()),
            }]),
    );
    let hits = hub
        .search_directory_people(&AccountId("teams-org".into()), "Ada")
        .expect("search");
    assert_eq!(hub.directory_hits().len(), 1);
    let (conversation, participant) = hub
        .open_directory_person(&hits[0].directory_person)
        .expect("open");
    assert_eq!(conversation.kind, ConversationKind::Direct);
    assert_eq!(conversation.title, "Ada Lovelace");
    assert_eq!(participant.id, "ada-id");
    assert_eq!(
        hub.open_thread()
            .map(|thread| thread.conversation_id.as_str()),
        Some(conversation.id.as_str())
    );
    assert!(
        hub.visible_conversations()
            .iter()
            .any(|row| row.id == conversation.id)
    );
}

#[test]
fn the_tick_search_shows_the_person_on_the_shared_field() {
    use xbabel_core::DirectoryPerson;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-org".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let search = HeldDirectorySearch::new(AccountId("teams-org".into()));
    let handle = search.clone();
    hub.attach_chat_provider(Box::new(search));

    hub.note_directory_query("bea");
    assert!(hub.begin_background_directory_search());
    handle.finish_oldest(vec![DirectoryPerson {
        id: "bea".into(),
        account_id: AccountId("teams-org".into()),
        display_name: "Bea".into(),
        email: Some("bea@contoso.example".into()),
    }]);
    assert!(hub.apply_background_directory_search());

    let shown = hub.calls_people_rows().iter().any(|row| {
        matches!(
            row,
            CallsPeopleRow::Directory { directory_person, .. }
                if directory_person.id == "bea"
        )
    });
    assert!(
        shown,
        "the shared field must show the person the tick search finished"
    );
}

#[test]
fn org_directory_person_anrufen_and_video_resolve_conversation_and_dial() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, DirectoryPerson};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-org".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.note_live_session(AccountId("teams-org".into()), 9222);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
            .with_my_user_id("me")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-id".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@contoso.example".into()),
            }]),
    );
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    let hits = hub
        .search_directory_people(&AccountId("teams-org".into()), "Ada")
        .expect("search");
    let person = hits[0].directory_person.clone();

    // Audio call (Anrufen): resolves 1:1 Conversation, camera off.
    hub.call_directory_person(&person, CallStartMedia::Audio)
        .expect("audio call from directory");
    assert_eq!(hub.section(), HubSection::Calls);
    assert!(!hub.active_call_camera());
    let conv_id = hub
        .active_call_conversation_id()
        .expect("resolved 1:1 conversation id")
        .to_string();
    assert!(
        hub.visible_conversations().iter().any(|c| c.id == conv_id),
        "1:1 Conversation must be resolved before dialing"
    );
    hub.hangup_call(&AccountId("teams-org".into()))
        .expect("hangup");

    // Video call (Video): resolves 1:1 Conversation, camera on.
    hub.call_directory_person(&person, CallStartMedia::Video)
        .expect("video call from directory");
    assert!(hub.active_call_camera());
    assert_eq!(
        log.borrow().as_slice(),
        &[
            format!("place:{conv_id}"),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
            "hangup".to_string(),
            format!("place:{conv_id}"),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
        ]
    );
}

#[test]
fn add_carddav_address_book_stores_password_in_secret_store_not_config() {
    use xbabel_core::AddressBookSourceKind;
    use xbabel_mail::carddav_secret_key;
    use xbabel_store::{InMemorySecretStore, load_config};

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let source_id = hub
        .add_carddav_address_book(
            "Privat CardDAV",
            "https://carddav.example.test/addressbooks/joe/default/",
            "joe@example.test",
            "carddav-password-secret",
            ContextKind::Personal,
        )
        .expect("add carddav");

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("carddav-password-secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.address_book_sources.len(), 1);
    assert_eq!(reloaded.address_book_sources[0].id, source_id);
    assert_eq!(
        reloaded.address_book_sources[0].kind,
        AddressBookSourceKind::CardDav
    );
    assert_eq!(
        reloaded.address_book_sources[0].url,
        "https://carddav.example.test/addressbooks/joe/default/"
    );
    assert_eq!(
        reloaded.address_book_sources[0].username.as_deref(),
        Some("joe@example.test")
    );

    let account_id = reloaded.address_book_sources[0].account_id.clone();
    let key = carddav_secret_key(&account_id, &source_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("carddav-password-secret")
    );
}
