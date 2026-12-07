use super::*;

#[test]
fn typing_in_personen_narrows_persons_and_appends_teams_directory_hits() {
    use xbabel_core::DirectoryPerson;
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
    hub.set_context_filter(ContextFilter::Work);
    hub.set_chat_filter_query("Chats needle");
    hub.search_directory_in_context("Calls needle")
        .expect("Calls search");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "nia-org".into(),
                account_id: org.clone(),
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            },
        ]),
    );
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(personal.clone(), Vec::new()).with_directory_hits(
            vec![DirectoryPerson {
                id: "oskar-personal".into(),
                account_id: personal.clone(),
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

    hub.set_personen_search_text("Ada");

    let shown: Vec<(String, Option<String>)> = hub
        .personen_search_rows()
        .iter()
        .map(|row| match row {
            PersonenListEntry::Person(person) => (person.display_name.clone(), None),
            PersonenListEntry::Directory {
                directory_person,
                account_label,
                ..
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
    assert_eq!(hub.chat_filter_query(), "Chats needle");
    assert_eq!(hub.calls_people_search_text(), "Calls needle");
}

#[test]
fn a_provider_without_people_search_adds_no_personen_hit() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let slack = AccountId("slack-work".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: slack.clone(),
                display_name: "Slack".into(),
                provider: ProviderKind::Slack,
                context: ContextKind::Work,
            },
        ],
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
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "nia-org".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            },
        ]),
    );
    hub.attach_chat_provider(Box::new(ListingChat { account_id: slack }));

    hub.set_personen_search_text("Ada");

    let shown: Vec<(String, Option<String>)> = hub
        .personen_search_rows()
        .iter()
        .map(|row| match row {
            PersonenListEntry::Person(person) => (person.display_name.clone(), None),
            PersonenListEntry::Directory {
                directory_person,
                account_label,
                ..
            } => (
                directory_person.display_name.clone(),
                Some(account_label.clone()),
            ),
        })
        .collect();
    assert_eq!(
        shown,
        vec![("Ada".into(), None), ("Nia".into(), Some("Arbeit".into()))]
    );
    assert_eq!(hub.personen_search_error(), None);
}

#[test]
fn a_directory_error_leaves_the_person_list_and_surfaces_on_the_search() {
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
    ]);
    hub.set_context_filter(ContextFilter::Work);
    hub.set_chat_filter_query("Chats needle");
    hub.search_directory_in_context("Calls needle")
        .expect("Calls search");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, Vec::new())
            .with_directory_search_error("substrate people down"),
    );

    hub.set_personen_search_text("a");

    let shown: Vec<String> = hub
        .personen_search_rows()
        .iter()
        .map(|row| match row {
            PersonenListEntry::Person(person) => person.display_name.clone(),
            PersonenListEntry::Directory {
                directory_person, ..
            } => {
                panic!("directory error appended {}", directory_person.display_name)
            }
        })
        .collect();
    assert_eq!(shown, vec!["Ada".to_string(), "Cam".to_string()]);
    assert_eq!(hub.personen_search_error(), Some("substrate people down"));
    assert_eq!(hub.chat_error(), None);
    assert_eq!(hub.chat_filter_query(), "Chats needle");
    assert_eq!(hub.calls_people_search_text(), "Calls needle");
}

#[test]
fn a_directory_hit_for_a_visible_person_is_not_a_second_row() {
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
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "ada-org".into(),
                account_id: org.clone(),
                display_name: "Ada Lovelace".into(),
                email: Some("Ada@work.example".into()),
            },
            DirectoryPerson {
                id: "nia-org".into(),
                account_id: org,
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            },
        ]),
    );

    hub.set_personen_search_text("a");

    let shown: Vec<(String, Option<String>)> = hub
        .personen_search_rows()
        .iter()
        .map(|row| match row {
            PersonenListEntry::Person(person) => (person.display_name.clone(), None),
            PersonenListEntry::Directory {
                directory_person,
                account_label,
                ..
            } => (
                directory_person.display_name.clone(),
                Some(account_label.clone()),
            ),
        })
        .collect();
    assert_eq!(
        shown,
        vec![("Ada".into(), None), ("Nia".into(), Some("Arbeit".into()))]
    );
}

#[test]
fn a_visible_persons_directory_account_is_a_path_only_during_the_search() {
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
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "ada-org".into(),
                account_id: org.clone(),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@work.example".into()),
            },
        ]),
    );

    hub.set_personen_search_text("Ada");

    let during = hub.person_path_buttons();
    assert!(
        during.iter().any(|button| {
            button.label == "Arbeit"
                && matches!(
                    &button.path,
                    PersonPath::Chat { account_id } if account_id == &org
                )
        }),
        "search hit should offer a chat path"
    );
    assert!(
        during.iter().any(|button| {
            button.label == "Arbeit"
                && matches!(
                    &button.path,
                    PersonPath::Audio { account_id } if account_id == &org
                )
        }),
        "search hit should offer a call path"
    );
    assert!(
        hub.person_kept_accounts(&person_id).is_empty(),
        "search must not record the Account"
    );

    hub.set_personen_search_text("");

    assert!(
        hub.person_path_buttons().is_empty(),
        "the path leaves when the hit leaves the search"
    );
    assert!(hub.person_kept_accounts(&person_id).is_empty());
}

#[test]
fn directory_account_on_the_person_card_opens_the_direct_conversation_and_records_it() {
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
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-org".into(),
                account_id: org.clone(),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@work.example".into()),
            }]),
    );
    hub.set_personen_search_text("Ada");
    assert!(hub.cached_conversations.is_empty());

    hub.open_person_chat_path(&org).expect("open the 1:1");

    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada-org_me-org@unq.gbl.spaces")
    );
    assert_eq!(hub.person_kept_accounts(&person_id), vec![org]);
    assert_eq!(hub.person_mail_index().people().len(), 1);
    assert!(hub.person_mail_index().address_book_entries().len() == 1);
}

#[test]
fn directory_account_on_the_person_card_places_the_call_and_records_it() {
    use xbabel_core::{CallStartMedia, DirectoryPerson};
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
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    hub.note_live_session(org.clone(), 9222);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-org".into(),
                account_id: org.clone(),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@work.example".into()),
            }]),
    );
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.set_personen_search_text("Ada");

    hub.place_person_call_path(&org, CallStartMedia::Audio)
        .expect("place the call");

    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(
        hub.active_call_conversation_id(),
        Some("19:ada-org_me-org@unq.gbl.spaces")
    );
    assert_eq!(hub.person_kept_accounts(&person_id), vec![org]);
    assert_eq!(hub.person_mail_index().people().len(), 1);
}

#[test]
fn chat_on_a_hidden_person_row_records_her_account_in_this_context() {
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
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Bea".into(),
            emails: vec!["bea@personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }]);
    let person_id = PersonId("person:bea@personal.example".into());
    hub.set_context_filter(ContextFilter::Work);
    assert!(hub.personen_list().is_empty());
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "bea-org".into(),
                account_id: org.clone(),
                display_name: "Bea Keller".into(),
                email: Some("bea@personal.example".into()),
            }]),
    );

    hub.set_personen_search_text("Bea");

    let before = hub.personen_search_rows();
    assert_eq!(before.len(), 1);
    let directory_person = match &before[0] {
        PersonenListEntry::Directory {
            directory_person,
            account_label,
            offers_add,
        } => {
            assert_eq!(
                directory_person.email.as_deref(),
                Some("bea@personal.example")
            );
            assert_eq!(account_label, "Arbeit");
            assert!(!offers_add, "a hidden Person offers no Hinzufügen");
            directory_person.clone()
        }
        PersonenListEntry::Person(_) => panic!("hidden Person was listed as herself"),
    };

    hub.open_personen_directory_chat(&directory_person)
        .expect("chat");

    assert_eq!(hub.person_kept_accounts(&person_id), vec![org.clone()]);
    assert_eq!(hub.personen_list().len(), 1);
    assert_eq!(hub.personen_list()[0].person_id, person_id);
    assert_eq!(hub.personen_list()[0].display_name, "Bea");
    let after: Vec<String> = hub
        .personen_search_rows()
        .iter()
        .map(|row| match row {
            PersonenListEntry::Person(person) => person.display_name.clone(),
            PersonenListEntry::Directory {
                directory_person, ..
            } => {
                panic!(
                    "recorded Person stayed a DirectoryPerson row: {}",
                    directory_person.display_name
                )
            }
        })
        .collect();
    assert_eq!(after, vec!["Bea".to_string()]);
    assert_eq!(hub.person_mail_index().people().len(), 1);
}

#[test]
fn call_on_a_hidden_person_row_records_her_account_in_this_context() {
    use xbabel_core::{CallStartMedia, DirectoryPerson};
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
            source_id: "home-book".into(),
            display_name: "Bea".into(),
            emails: vec!["bea@personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }]);
    let person_id = PersonId("person:bea@personal.example".into());
    hub.set_context_filter(ContextFilter::Work);
    hub.note_live_session(org.clone(), 9222);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "bea-org".into(),
                account_id: org.clone(),
                display_name: "Bea Keller".into(),
                email: Some("bea@personal.example".into()),
            }]),
    );
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.set_personen_search_text("Bea");
    let directory_person = match &hub.personen_search_rows()[0] {
        PersonenListEntry::Directory {
            directory_person, ..
        } => directory_person.clone(),
        PersonenListEntry::Person(_) => panic!("hidden Person was listed as herself"),
    };

    hub.call_personen_directory_person(&directory_person, CallStartMedia::Audio)
        .expect("call");

    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(hub.person_kept_accounts(&person_id), vec![org]);
    assert_eq!(hub.personen_list().len(), 1);
    assert_eq!(hub.personen_list()[0].person_id, person_id);
    assert_eq!(hub.person_mail_index().people().len(), 1);
}

#[test]
fn conversation_list_has_no_permanent_people_search_while_calls_search_stays() {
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
            id: "ada-id".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Ada Lovelace".into(),
            email: Some("ada@contoso.example".into()),
        }]),
    );
    hub.refresh_live_inbox();

    let calls = hub
        .search_directory_in_context("Ada")
        .expect("Calls search");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].directory_person.display_name, "Ada Lovelace");
    assert_eq!(hub.calls_people_search_text(), "Ada");
    assert!(hub.directory_dropdown_open());
    assert!(!hub.conversation_list_shows_people_search());
    assert_eq!(hub.visible_conversations()[0].title, "Existing");
}

#[test]
fn people_search_is_offered_on_chats_and_calls_and_absent_on_groups_and_channels() {
    let mut hub = boot_hub();

    hub.set_section(HubSection::Chats);
    assert!(hub.conversation_list_shows_people_search());
    hub.set_section(HubSection::Calls);
    assert!(hub.conversation_list_shows_people_search());
    hub.set_section(HubSection::Groups);
    assert!(!hub.conversation_list_shows_people_search());
    hub.set_section(HubSection::Channels);
    assert!(!hub.conversation_list_shows_people_search());
}

#[test]
fn opening_a_directory_person_on_the_active_call_stays_on_calls_and_opens_in_call_chat() {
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
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-org".into(),
                account_id: org,
                display_name: "Ada Lovelace".into(),
                email: Some("ada@contoso.example".into()),
            }]),
    );
    let conversation_id = "19:ada-org_me-org@unq.gbl.spaces";
    hub.set_active_call_conversation(Some(conversation_id.into()));
    hub.collapse_call_chat();
    hub.set_section(HubSection::Calls);
    hub.set_calls_people_search_text("Ada");
    let chat_index = match &hub.calls_people_rows()[0] {
        CallsPeopleRow::Directory { paths, .. } => paths
            .iter()
            .position(|action| matches!(action.path, CallsPeoplePath::Chat { .. }))
            .expect("chat path"),
        CallsPeopleRow::Person { .. } => panic!("Ada was listed as a Person"),
    };

    hub.choose_calls_people_path(0, chat_index)
        .expect("open the Direct");

    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.is_call_chat_open());
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some(conversation_id)
    );
    assert_eq!(hub.active_call_conversation_id(), Some(conversation_id));
}

#[test]
fn opening_a_directory_person_activates_chats_and_that_direct() {
    use xbabel_core::{ConversationKind, DirectoryPerson};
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
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-org".into(),
                account_id: org,
                display_name: "Ada Lovelace".into(),
                email: Some("ada@contoso.example".into()),
            }]),
    );
    hub.set_section(HubSection::Calls);
    hub.set_calls_people_search_text("Ada");
    let chat_index = match &hub.calls_people_rows()[0] {
        CallsPeopleRow::Directory { paths, .. } => paths
            .iter()
            .position(|action| matches!(action.path, CallsPeoplePath::Chat { .. }))
            .expect("chat path"),
        CallsPeopleRow::Person { .. } => panic!("Ada was listed as a Person"),
    };

    hub.choose_calls_people_path(0, chat_index)
        .expect("open the Direct");

    let conversation_id = "19:ada-org_me-org@unq.gbl.spaces";
    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some(conversation_id)
    );
    let opened = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == conversation_id)
        .expect("Direct row");
    assert_eq!(opened.kind, ConversationKind::Direct);
}

#[test]
fn opening_a_directory_person_replaces_the_direct_chats_remembers() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, DirectoryPerson};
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
    let remembered = "19:cam_me@unq.gbl.spaces";
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: remembered.into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Cam".into(),
                unread_count: 0,
                latest_line: "earlier".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("cam@contoso.example".into()),
                direct_participant_id: Some("cam-org".into()),
            }],
        )
        .with_my_user_id("me-org")
        .with_conversation_messages(remembered, vec![ChatLine::plain("m-cam", "earlier")], 1)
        .with_directory_hits(vec![DirectoryPerson {
            id: "ada-org".into(),
            account_id: org,
            display_name: "Ada Lovelace".into(),
            email: Some("ada@contoso.example".into()),
        }]),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation(remembered).expect("remember Cam");
    hub.set_section(HubSection::Calls);
    hub.set_calls_people_search_text("Ada");
    let chat_index = match &hub.calls_people_rows()[0] {
        CallsPeopleRow::Directory { paths, .. } => paths
            .iter()
            .position(|action| matches!(action.path, CallsPeoplePath::Chat { .. }))
            .expect("chat path"),
        CallsPeopleRow::Person { .. } => panic!("Ada was listed as a Person"),
    };

    hub.choose_calls_people_path(0, chat_index)
        .expect("open the Direct");

    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada-org_me-org@unq.gbl.spaces")
    );
}
