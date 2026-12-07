use super::*;

#[test]
fn neuer_chat_stays_on_chats_and_calls_and_is_absent_on_groups_and_channels() {
    let mut hub = boot_hub();

    hub.set_section(HubSection::Chats);
    hub.begin_neuer_chat();
    assert!(hub.neuer_chat_replaces_conversation_list());
    hub.cancel_neuer_chat();

    hub.set_section(HubSection::Calls);
    hub.begin_neuer_chat();
    assert!(hub.neuer_chat_replaces_conversation_list());
    hub.cancel_neuer_chat();

    hub.set_section(HubSection::Groups);
    hub.begin_neuer_chat();
    assert!(!hub.neuer_chat_replaces_conversation_list());

    hub.set_section(HubSection::Channels);
    hub.begin_neuer_chat();
    assert!(!hub.neuer_chat_replaces_conversation_list());
}

#[test]
fn neuer_chat_replaces_the_list_and_searches_the_active_context_without_adding() {
    use xbabel_core::{ConversationKind, ConversationSummary, DirectoryPerson};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let org = AccountId("teams-org".into());
    let personal = AccountId("teams-personal".into());
    let home = AccountId("teams-home".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: personal.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: home.clone(),
                display_name: "Daheim".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Cam".into(),
            emails: vec!["cam@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Bea".into(),
            emails: vec!["bea@personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        },
    ]);
    let people_before = hub.person_mail_index().people().len();
    let sources_before = hub.config.address_book_sources.len();
    hub.set_context_filter(ContextFilter::Work);
    hub.set_personen_search_text("Personen needle");
    hub.search_directory_in_context("Calls needle")
        .expect("Calls search");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:existing@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Existing".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("ada@work.example".into()),
                direct_participant_id: None,
            }],
        )
        .with_directory_hits(vec![DirectoryPerson {
            id: "nia-org".into(),
            account_id: org.clone(),
            display_name: "Nia".into(),
            email: Some("nia@org.example".into()),
        }]),
    );
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(personal.clone(), Vec::new()).with_directory_hits(
            vec![DirectoryPerson {
                id: "oskar-personal".into(),
                account_id: personal,
                display_name: "Oskar".into(),
                email: Some("oskar@personal.example".into()),
            }],
        ),
    );
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(home.clone(), Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "ida-home".into(),
                account_id: home,
                display_name: "Ida".into(),
                email: Some("ida@home.example".into()),
            },
        ]),
    );
    hub.refresh_live_inbox();
    assert!(!hub.neuer_chat_replaces_conversation_list());

    hub.begin_neuer_chat();
    hub.set_neuer_chat_text("Ada");

    assert!(hub.neuer_chat_replaces_conversation_list());
    assert_eq!(hub.neuer_chat_text(), "Ada");
    assert_eq!(hub.personen_search_text(), "Personen needle");
    assert_eq!(hub.calls_people_search_text(), "Calls needle");
    assert_eq!(hub.visible_conversations()[0].title, "Existing");
    let shown: Vec<(String, Option<String>)> = hub
        .neuer_chat_rows()
        .iter()
        .map(|row| match row {
            NeuerChatRow::Person { display_name, .. } => (display_name.clone(), None),
            NeuerChatRow::Directory {
                directory_person,
                account_label,
            } => (
                directory_person.display_name.clone(),
                Some(account_label.clone()),
            ),
        })
        .collect();
    assert_eq!(
        shown,
        vec![
            ("Ada".into(), None),
            ("Nia".into(), Some("Arbeit".into())),
            ("Oskar".into(), Some("Privat".into())),
        ]
    );
    assert!(hub.person_sheet().is_none());
    assert!(hub.call_banner().is_none());
    assert_eq!(hub.person_mail_index().people().len(), people_before);
    assert_eq!(hub.config.address_book_sources.len(), sources_before);
}

#[test]
fn one_chat_path_opens_the_existing_conversation_and_ends_neuer_chat() {
    let (mut hub, _person_id) = ada_with_org_conversation();
    hub.note_live_session(AccountId("teams-org".into()), 9222);
    hub.attach_chat_provider(Box::new(ListingChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.begin_neuer_chat();
    hub.set_neuer_chat_text("Ada");
    let paths = match &hub.neuer_chat_rows()[0] {
        NeuerChatRow::Person {
            display_name,
            paths,
            ..
        } => {
            assert_eq!(display_name, "Ada");
            paths.clone()
        }
        NeuerChatRow::Directory { .. } => panic!("Ada was listed as a DirectoryPerson"),
    };
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].label, "Arbeit");
    assert_eq!(paths[0].account_id, AccountId("teams-org".into()));
    assert_eq!(paths[0].conversation_id.as_deref(), Some("19:ada"));
    assert!(hub.open_thread().is_none());

    hub.choose_neuer_chat_row(0)
        .expect("open the one chat path");

    assert!(!hub.neuer_chat_replaces_conversation_list());
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada")
    );
    assert_eq!(hub.section(), HubSection::Chats);
    assert!(hub.person_sheet().is_none());
    assert!(hub.call_banner().is_none());
    let ids: Vec<String> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.id.clone())
        .collect();
    assert_eq!(ids, vec!["19:ada".to_string()]);
    assert_eq!(hub.person_mail_index().people().len(), 1);
}

#[test]
fn cancel_neuer_chat_restores_the_conversation_list_and_writes_nothing() {
    use xbabel_core::{ConversationKind, ConversationSummary, DirectoryPerson};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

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
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    let people_before = hub.person_mail_index().people().len();
    let sources_before = hub.config.address_book_sources.len();
    hub.set_context_filter(ContextFilter::Work);
    hub.set_personen_search_text("Personen needle");
    hub.search_directory_in_context("Calls needle")
        .expect("Calls search");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org,
            vec![ConversationSummary {
                id: "19:existing@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Existing".into(),
                unread_count: 1,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_directory_hits(vec![DirectoryPerson {
            id: "nia-org".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Nia".into(),
            email: Some("nia@org.example".into()),
        }]),
    );
    hub.refresh_live_inbox();
    hub.begin_neuer_chat();
    hub.set_neuer_chat_text("Nia");
    assert!(hub.neuer_chat_replaces_conversation_list());
    assert!(hub.neuer_chat_rows().iter().any(|row| matches!(
        row,
        NeuerChatRow::Directory { directory_person, .. } if directory_person.display_name == "Nia"
    )));

    hub.cancel_neuer_chat();

    assert!(!hub.neuer_chat_replaces_conversation_list());
    assert_eq!(hub.neuer_chat_text(), "");
    assert_eq!(hub.visible_conversations()[0].title, "Existing");
    assert_eq!(hub.visible_conversations()[0].unread_count, 1);
    assert!(hub.open_thread().is_none());
    assert!(hub.person_sheet().is_none());
    assert!(hub.call_banner().is_none());
    assert_eq!(hub.personen_search_text(), "Personen needle");
    assert_eq!(hub.calls_people_search_text(), "Calls needle");
    assert_eq!(hub.person_mail_index().people().len(), people_before);
    assert_eq!(hub.config.address_book_sources.len(), sources_before);
    assert!(
        hub.person_kept_accounts(&PersonId("person:ada@work.example".into()))
            .is_empty()
    );
}

#[test]
fn neuer_chat_opens_a_directory_person_who_is_not_a_person_without_creating_one() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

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
    let sources_before = hub.config.address_book_sources.len();
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, Vec::new())
            .with_my_user_id("me")
            .with_directory_hits(vec![DirectoryPerson {
                id: "nia-org".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            }]),
    );
    hub.begin_neuer_chat();
    hub.set_neuer_chat_text("Nia");
    match &hub.neuer_chat_rows()[0] {
        NeuerChatRow::Directory {
            directory_person,
            account_label,
        } => {
            assert_eq!(directory_person.display_name, "Nia");
            assert_eq!(account_label, "Arbeit");
        }
        NeuerChatRow::Person { .. } => panic!("Nia was created as a Person"),
    };

    hub.choose_neuer_chat_row(0)
        .expect("open the DirectoryPerson");

    assert!(!hub.neuer_chat_replaces_conversation_list());
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:me_nia-org@unq.gbl.spaces")
    );
    assert_eq!(hub.section(), HubSection::Chats);
    assert!(hub.person_sheet().is_none());
    assert!(hub.call_banner().is_none());
    assert_eq!(hub.person_mail_index().people().len(), 0);
    assert_eq!(hub.config.address_book_sources.len(), sources_before);
}
