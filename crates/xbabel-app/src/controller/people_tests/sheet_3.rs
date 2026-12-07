use super::*;

#[test]
fn several_chat_paths_ignore_a_row_click_and_open_from_the_button() {
    let org = AccountId("teams-org".into());
    let personal = AccountId("teams-personal".into());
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
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada-org".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@work.example".into()),
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada-personal".into(),
        account_id: personal.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@work.example".into()),
        direct_participant_id: None,
    });
    hub.note_live_session(org.clone(), 9222);
    hub.note_live_session(personal.clone(), 9223);
    hub.attach_chat_provider(Box::new(ListingChat {
        account_id: org.clone(),
    }));
    hub.attach_chat_provider(Box::new(ListingChat {
        account_id: personal.clone(),
    }));
    hub.begin_neuer_chat();
    hub.set_neuer_chat_text("Ada");
    let paths = match &hub.neuer_chat_rows()[0] {
        NeuerChatRow::Person { paths, .. } => paths.clone(),
        NeuerChatRow::Directory { .. } => panic!("Ada was listed as a DirectoryPerson"),
    };
    assert_eq!(
        paths
            .iter()
            .map(|path| (path.label.as_str(), path.conversation_id.as_deref()))
            .collect::<Vec<_>>(),
        vec![
            ("Arbeit", Some("19:ada-org")),
            ("Privat", Some("19:ada-personal")),
        ]
    );

    hub.choose_neuer_chat_row(0).expect("row click");
    assert!(hub.open_thread().is_none());
    assert!(hub.neuer_chat_replaces_conversation_list());

    hub.choose_neuer_chat_path(0, 1)
        .expect("open the Privat path");

    assert!(!hub.neuer_chat_replaces_conversation_list());
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada-personal")
    );
    let ids: Vec<String> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.id.clone())
        .collect();
    assert_eq!(
        ids,
        vec!["19:ada-org".to_string(), "19:ada-personal".to_string()]
    );
}

#[test]
fn one_directory_path_on_a_person_opens_that_account_without_creating_another() {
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
        TeamsOrgLibraryChat::connected(org, Vec::new())
            .with_my_user_id("me")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-id".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Ada".into(),
                email: Some("ada@work.example".into()),
            }]),
    );
    hub.begin_neuer_chat();
    hub.set_neuer_chat_text("Ada");
    let paths = match &hub.neuer_chat_rows()[0] {
        NeuerChatRow::Person { paths, .. } => paths.clone(),
        NeuerChatRow::Directory { .. } => panic!("Ada was a second DirectoryPerson row"),
    };
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].conversation_id, None);
    assert_eq!(paths[0].account_id, AccountId("teams-org".into()));

    hub.choose_neuer_chat_row(0)
        .expect("open the one chat path");

    assert!(!hub.neuer_chat_replaces_conversation_list());
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada-id_me@unq.gbl.spaces")
    );
    assert_eq!(hub.person_mail_index().people().len(), 1);
    assert!(hub.person_sheet().is_none());
    assert!(hub.call_banner().is_none());
}

#[test]
fn the_hub_does_not_save_without_a_new_email_and_mail_appears_only_for_a_person() {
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
    hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
        id: "mail-nia".into(),
        source_id: "mail".into(),
        context: ContextKind::Work,
        subject: "An Nia".into(),
        snippet: "kurz".into(),
        sent_at_epoch_secs: 1_700_000_100,
        from: vec!["nia@org.example".into()],
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        body: Some("Nur für die Person".into()),
        attachments: Vec::new(),
    }]);
    let ada_id = PersonId("person:ada@work.example".into());
    hub.set_context_filter(ContextFilter::Work);
    hub.note_live_session(org.clone(), 9222);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![
                DirectoryPerson {
                    id: "otto-org".into(),
                    account_id: org.clone(),
                    display_name: "Otto".into(),
                    email: None,
                },
                DirectoryPerson {
                    id: "blank-org".into(),
                    account_id: org.clone(),
                    display_name: "Blank".into(),
                    email: Some("  ".into()),
                },
                DirectoryPerson {
                    id: "ada-org".into(),
                    account_id: org.clone(),
                    display_name: "Ada Lovelace".into(),
                    email: Some("Ada@Work.Example".into()),
                },
                DirectoryPerson {
                    id: "nia-org".into(),
                    account_id: org.clone(),
                    display_name: "Nia Keller".into(),
                    email: Some("nia@org.example".into()),
                },
            ]),
    );
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.set_personen_search_text("Nia");

    let mut offers: Vec<(String, bool)> = Vec::new();
    let mut by_id = std::collections::HashMap::new();
    for row in hub.personen_search_rows() {
        let PersonenListEntry::Directory {
            directory_person,
            offers_add,
            ..
        } = row
        else {
            continue;
        };
        offers.push((directory_person.id.clone(), offers_add));
        by_id.insert(directory_person.id.clone(), directory_person);
    }
    offers.sort();
    assert_eq!(
        offers,
        vec![
            ("ada-org".into(), false),
            ("blank-org".into(), false),
            ("nia-org".into(), true),
            ("otto-org".into(), false),
        ]
    );

    assert!(!hub.save_directory_person(&by_id["otto-org"]));
    assert!(!hub.save_directory_person(&by_id["blank-org"]));
    assert!(!hub.save_directory_person(&by_id["ada-org"]));
    assert_eq!(hub.person_mail_index().people().len(), 1);
    assert_eq!(hub.person_mail_index().people()[0].display_name, "Ada");
    assert_eq!(hub.person_kept_accounts(&ada_id), Vec::<AccountId>::new());

    let nia = by_id["nia-org"].clone();
    hub.open_personen_directory_chat(&nia).expect("chat");
    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:me-org_nia-org@unq.gbl.spaces")
    );
    assert!(
        hub.person_mail_index()
            .resolve_by_email("nia@org.example")
            .is_none()
    );
    assert_eq!(hub.person_mail_index().people().len(), 1);
    assert_eq!(hub.person_kept_accounts(&ada_id), Vec::<AccountId>::new());

    hub.call_personen_directory_person(&nia, CallStartMedia::Audio)
        .expect("call");
    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(
        hub.active_call_conversation_id(),
        Some("19:me-org_nia-org@unq.gbl.spaces")
    );
    assert!(
        hub.person_mail_index()
            .resolve_by_email("nia@org.example")
            .is_none()
    );
    assert_eq!(hub.person_mail_index().people().len(), 1);

    hub.choose_personen_row(&ada_id, 1_700_000_200);
    let ada_sheet = hub.person_sheet().expect("Ada card");
    assert!(
        ada_sheet
            .messages
            .iter()
            .all(|message| message.id != "mail-nia")
    );

    assert!(hub.save_directory_person(&nia));
    let nia_id = PersonId("person:nia@org.example".into());
    hub.choose_personen_row(&nia_id, 1_700_000_200);
    let nia_sheet = hub.person_sheet().expect("Nia card");
    assert_eq!(
        nia_sheet
            .messages
            .iter()
            .map(|message| message.id.as_str())
            .collect::<Vec<_>>(),
        vec!["mail-nia"]
    );
}

#[test]
fn kept_account_from_chat_survives_restart_with_the_saved_person() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let org = AccountId("teams-org".into());
    let home = AccountId("teams-home".into());
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("hub.sqlite");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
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
    {
        let store = SqliteHubStore::open(&db_path).expect("store");
        let mut hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");
        assert!(hub.save_directory_person(&DirectoryPerson {
            id: "nia-org".into(),
            account_id: org.clone(),
            display_name: "Nia Keller".into(),
            email: Some("nia@org.example".into()),
        }));
        hub.set_context_filter(ContextFilter::Personal);
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(home.clone(), Vec::new())
                .with_my_user_id("me-home")
                .with_directory_hits(vec![DirectoryPerson {
                    id: "nia-home".into(),
                    account_id: home.clone(),
                    display_name: "Nia Keller".into(),
                    email: Some("nia@org.example".into()),
                }]),
        );
        hub.set_personen_search_text("Nia");
        let directory_person = match &hub.personen_search_rows()[0] {
            PersonenListEntry::Directory {
                directory_person, ..
            } => directory_person.clone(),
            PersonenListEntry::Person(_) => panic!("saved Person was visible in Personal"),
        };
        hub.open_personen_directory_chat(&directory_person)
            .expect("chat");
    }

    let store = SqliteHubStore::open(&db_path).expect("reopen");
    let hub = HubController::boot(config, Box::new(store)).expect("reboot");
    let person_id = PersonId("person:nia@org.example".into());
    let rows = hub.personen_list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].display_name, "Nia Keller");
    assert_eq!(rows[0].person_id, person_id);
    let mut kept = hub.person_kept_accounts(&person_id);
    kept.sort();
    let mut expected = vec![home, org];
    expected.sort();
    assert_eq!(kept, expected);
}

#[test]
fn idle_calls_panel_and_cockpit_search_persons_and_directory_persons_with_their_own_text() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let org = AccountId("teams-org".into());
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
            source_id: "home-book".into(),
            display_name: "Bea".into(),
            emails: vec!["bea@personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        },
    ]);
    hub.set_context_filter(ContextFilter::Work);
    hub.set_personen_search_text("Personen needle");
    hub.begin_neuer_chat();
    hub.set_neuer_chat_text("Neuer Chat needle");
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
        TeamsPersonalLibraryChat::connected(home, Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "ida-home".into(),
                account_id: AccountId("teams-home".into()),
                display_name: "Ida".into(),
                email: Some("ida@home.example".into()),
            },
        ]),
    );

    hub.set_section(HubSection::Calls);
    assert!(hub.active_call_account().is_none());
    hub.set_calls_people_search_text("a");

    let names = |hub: &HubController| -> Vec<(String, Option<String>)> {
        hub.calls_people_rows()
            .iter()
            .map(|row| match row {
                CallsPeopleRow::Person { display_name, .. } => (display_name.clone(), None),
                CallsPeopleRow::Directory {
                    directory_person,
                    account_label,
                    ..
                } => (
                    directory_person.display_name.clone(),
                    Some(account_label.clone()),
                ),
            })
            .collect()
    };
    let idle = names(&hub);
    assert_eq!(
        idle,
        vec![
            ("Ada".to_string(), None),
            ("Nia".to_string(), Some("Arbeit".to_string())),
        ]
    );
    assert_eq!(hub.calls_people_search_text(), "a");
    assert_eq!(hub.personen_search_text(), "Personen needle");
    assert_eq!(hub.neuer_chat_text(), "Neuer Chat needle");

    hub.call.call_banner = Some(super::chats::CallBanner {
        account_id: org,
        state: CallState::Connected,
    });
    assert!(hub.active_call_account().is_some());
    assert_eq!(names(&hub), idle);
}

#[test]
fn folded_calls_person_chat_opens_the_direct_conversation_and_records_the_account() {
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
    let person_id = PersonId("person:ada@work.example".into());
    hub.set_context_filter(ContextFilter::Work);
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
    hub.set_calls_people_search_text("Ada");
    let chat_index = match &hub.calls_people_rows()[0] {
        CallsPeopleRow::Person { paths, .. } => paths
            .iter()
            .position(|action| matches!(action.path, CallsPeoplePath::Chat { .. }))
            .expect("chat path"),
        CallsPeopleRow::Directory { .. } => panic!("Ada was listed as a DirectoryPerson"),
    };

    hub.choose_calls_people_path(0, chat_index)
        .expect("open the 1:1");

    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada-org_me-org@unq.gbl.spaces")
    );
    assert_eq!(hub.person_kept_accounts(&person_id), vec![org]);
    assert!(hub.person_sheet().is_none());
    assert_eq!(hub.person_mail_index().people().len(), 1);
}

#[test]
fn folded_calls_person_call_places_the_call_and_records_the_account() {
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
    let person_id = PersonId("person:ada@work.example".into());
    hub.set_context_filter(ContextFilter::Work);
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
    hub.set_calls_people_search_text("Ada");
    let audio_index = match &hub.calls_people_rows()[0] {
        CallsPeopleRow::Person { paths, .. } => paths
            .iter()
            .position(|action| matches!(action.path, CallsPeoplePath::Audio { .. }))
            .expect("audio path"),
        CallsPeopleRow::Directory { .. } => panic!("Ada was listed as a DirectoryPerson"),
    };

    hub.choose_calls_people_path(0, audio_index)
        .expect("place the call");

    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(
        hub.active_call_conversation_id(),
        Some("19:ada-org_me-org@unq.gbl.spaces")
    );
    assert_eq!(hub.person_kept_accounts(&person_id), vec![org]);
    assert!(hub.person_sheet().is_none());
    assert_eq!(hub.person_mail_index().people().len(), 1);
}

#[test]
fn calls_hit_offers_chat_and_call_without_the_person_card_or_hinzufuegen() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let sip = AccountId("sip-work".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: sip.clone(),
                display_name: "Nebenstelle".into(),
                provider: ProviderKind::Sip,
                context: ContextKind::Work,
            },
        ],
        sip_endpoints: vec![xbabel_core::SipEndpointConfig {
            id: "ep-1".into(),
            account_id: sip.clone(),
            context: ContextKind::Work,
            name: "Desk".into(),
            enabled: true,
            registrar: "sip:pbx.example".into(),
            username: "100".into(),
            transport: xbabel_core::SipTransport::Udp,
            stun_url: None,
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
            emails: Vec::new(),
            phones: vec!["+41791234567".into()],
            image: None,
            context: ContextKind::Work,
        },
    ]);
    hub.set_context_filter(ContextFilter::Work);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@work.example".into()),
        direct_participant_id: None,
    });
    let people_before = hub.person_mail_index().people().len();
    let sources_before = hub.config.address_book_sources.len();
    hub.note_live_session(org.clone(), 9222);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_conversation_messages("19:ada", Vec::new(), 0)
            .with_directory_hits(vec![DirectoryPerson {
                id: "nia-org".into(),
                account_id: org.clone(),
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            }]),
    );
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.set_calls_people_search_text("a");
    assert!(hub.person_sheet().is_none());

    let rows = hub.calls_people_rows();
    let ada = match &rows[0] {
        CallsPeopleRow::Person {
            display_name,
            paths,
            ..
        } => {
            assert_eq!(display_name, "Ada");
            paths.clone()
        }
        CallsPeopleRow::Directory { .. } => panic!("Ada was listed as a DirectoryPerson"),
    };
    assert_eq!(
        ada.iter()
            .map(|action| action.path.clone())
            .collect::<Vec<_>>(),
        vec![
            CallsPeoplePath::Chat {
                account_id: org.clone(),
            },
            CallsPeoplePath::Audio {
                account_id: org.clone(),
            },
            CallsPeoplePath::Video {
                account_id: org.clone(),
            },
        ]
    );
    let cam = match &rows[1] {
        CallsPeopleRow::Person {
            display_name,
            paths,
            ..
        } => {
            assert_eq!(display_name, "Cam");
            paths.clone()
        }
        CallsPeopleRow::Directory { .. } => panic!("Cam was listed as a DirectoryPerson"),
    };
    assert_eq!(
        cam.iter()
            .map(|action| action.path.clone())
            .collect::<Vec<_>>(),
        vec![CallsPeoplePath::SipAudio {
            phone: "+41791234567".into(),
        }]
    );
    match &rows[2] {
        CallsPeopleRow::Directory {
            directory_person,
            paths,
            ..
        } => {
            assert_eq!(directory_person.display_name, "Nia");
            assert_eq!(
                paths
                    .iter()
                    .map(|action| action.path.clone())
                    .collect::<Vec<_>>(),
                vec![
                    CallsPeoplePath::Chat {
                        account_id: org.clone(),
                    },
                    CallsPeoplePath::Audio {
                        account_id: org.clone(),
                    },
                    CallsPeoplePath::Video { account_id: org },
                ]
            );
        }
        CallsPeopleRow::Person { .. } => panic!("Nia was listed as a Person"),
    }

    hub.choose_calls_people_path(2, 0)
        .expect("chat on the directory hit");
    assert!(hub.person_sheet().is_none());
    assert!(hub.open_thread().is_some());
    assert_eq!(hub.person_mail_index().people().len(), people_before);
    assert_eq!(hub.config.address_book_sources.len(), sources_before);

    hub.choose_calls_people_path(0, 1).expect("audio on Ada");
    assert!(hub.person_sheet().is_none());
    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(hub.active_call_conversation_id(), Some("19:ada"));
    assert!(!hub.active_call_camera());
    assert_eq!(hub.person_mail_index().people().len(), people_before);
    assert_eq!(hub.config.address_book_sources.len(), sources_before);
}

#[test]
fn several_calls_paths_ignore_a_row_click_and_one_path_runs_from_the_row() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let sip = AccountId("sip-work".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: sip.clone(),
                display_name: "Nebenstelle".into(),
                provider: ProviderKind::Sip,
                context: ContextKind::Work,
            },
        ],
        sip_endpoints: vec![xbabel_core::SipEndpointConfig {
            id: "ep-1".into(),
            account_id: sip.clone(),
            context: ContextKind::Work,
            name: "Desk".into(),
            enabled: true,
            registrar: "sip:pbx.example".into(),
            username: "100".into(),
            transport: xbabel_core::SipTransport::Udp,
            stun_url: None,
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
            emails: Vec::new(),
            phones: vec!["+41791234567".into()],
            image: None,
            context: ContextKind::Work,
        },
    ]);
    hub.set_context_filter(ContextFilter::Work);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@work.example".into()),
        direct_participant_id: None,
    });
    hub.note_live_session(org.clone(), 9222);
    hub.note_live_session(sip.clone(), 9223);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
            .with_my_user_id("me-org")
            .with_conversation_messages("19:ada", Vec::new(), 0)
            .with_directory_hits(vec![DirectoryPerson {
                id: "unused".into(),
                account_id: org.clone(),
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            }]),
    );
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: sip.clone(),
        state: None,
    }));
    hub.set_calls_people_search_text("a");
    let ada_paths = match &hub.calls_people_rows()[0] {
        CallsPeopleRow::Person {
            display_name,
            paths,
            ..
        } => {
            assert_eq!(display_name, "Ada");
            paths.len()
        }
        CallsPeopleRow::Directory { .. } => panic!("Ada was listed as a DirectoryPerson"),
    };
    assert_eq!(ada_paths, 3);

    hub.choose_calls_people_row(0).expect("row click");
    assert!(hub.open_thread().is_none());
    assert!(hub.active_call_conversation_id().is_none());
    assert!(hub.person_sheet().is_none());
    assert!(!hub.active_call_camera());

    hub.choose_calls_people_path(0, 0).expect("chat button");
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada")
    );
    assert!(hub.active_call_conversation_id().is_none());
    assert!(hub.person_sheet().is_none());

    hub.choose_calls_people_path(0, 1).expect("audio button");
    assert_eq!(hub.active_call_conversation_id(), Some("19:ada"));
    assert!(!hub.active_call_camera());
    assert!(hub.person_sheet().is_none());
    hub.hangup_call(&org).expect("hang up audio");

    hub.choose_calls_people_path(0, 2).expect("video button");
    assert_eq!(hub.active_call_conversation_id(), Some("19:ada"));
    assert!(hub.active_call_camera());
    assert!(hub.person_sheet().is_none());
    hub.hangup_call(&org).expect("hang up video");

    let cam_paths = match &hub.calls_people_rows()[1] {
        CallsPeopleRow::Person {
            display_name,
            paths,
            ..
        } => {
            assert_eq!(display_name, "Cam");
            paths.len()
        }
        CallsPeopleRow::Directory { .. } => panic!("Cam was listed as a DirectoryPerson"),
    };
    assert_eq!(cam_paths, 1);
    hub.choose_calls_people_row(1).expect("the one path");
    assert_eq!(hub.active_call_account(), Some(&sip));
    assert!(!hub.active_call_camera());
    assert!(hub.person_sheet().is_none());
}
