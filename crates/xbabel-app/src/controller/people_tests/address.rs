use super::*;

#[test]
fn person_sheet_heading_puts_the_mail_address_next_to_the_name() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("en");
    hub.open_person_sheet_for_participant("Jo Example", Some("joe@example.net"), 1_700_000_000);
    assert_eq!(
        hub.person_sheet_heading().as_deref(),
        Some("Person · Jo Example · joe@example.net")
    );
    assert!(hub.person_sheet().expect("sheet").empty_reason.is_none());
}

#[test]
fn personen_lists_only_switched_on_address_book_sources() {
    use xbabel_core::{AddressBookSourceConfig, AddressBookSourceKind};

    let work = AccountId("work".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(
        HubConfig {
            address_book_sources: vec![
                AddressBookSourceConfig {
                    id: "work-book".into(),
                    account_id: work.clone(),
                    kind: AddressBookSourceKind::GraphContacts,
                    context: ContextKind::Work,
                    name: "Arbeit".into(),
                    enabled: true,
                    url: String::new(),
                    username: None,
                },
                AddressBookSourceConfig {
                    id: "off-book".into(),
                    account_id: work,
                    kind: AddressBookSourceKind::GraphContacts,
                    context: ContextKind::Work,
                    name: "Aus".into(),
                    enabled: false,
                    url: String::new(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        },
        Box::new(store),
    )
    .expect("boot");
    assert_eq!(
        hub.switched_on_address_book_sources(),
        vec![SwitchedOnAddressBookSource {
            id: "work-book".into(),
            name: "Arbeit".into(),
        }]
    );
}

#[test]
fn opening_personen_does_not_sync_address_book_sources() {
    use xbabel_core::{AddressBookSourceConfig, AddressBookSourceKind};

    let mut config = HubConfig::default();
    config.address_book_sources.push(AddressBookSourceConfig {
        id: "graph-work".into(),
        account_id: AccountId("teams-org".into()),
        kind: AddressBookSourceKind::GraphContacts,
        context: ContextKind::Work,
        name: "Arbeit".into(),
        enabled: true,
        url: String::new(),
        username: None,
    });
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        config,
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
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
    let now = 1_700_000_000;
    assert!(hub.is_mail_sync_due(now));

    hub.open_personen();

    assert_eq!(hub.section(), HubSection::Personen);
    assert!(
        hub.is_mail_sync_due(now),
        "opening Personen synced AddressBookSources"
    );
    assert_eq!(hub.personen_list().len(), 1);
    assert_eq!(hub.personen_list()[0].display_name, "Ada");
}

#[test]
fn search_writes_no_address_book_source() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
        DirectoryPerson,
    };
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: org.clone(),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: org.clone(),
            writes: Arc::clone(&writes),
        }),
    );
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "ada-org".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@work.example".into()),
            },
        ]),
    );

    hub.set_personen_search_text("Ada");

    assert!(writes.lock().expect("writes").is_empty());
    assert!(hub.person_mail_index().address_book_entries().is_empty());
}

#[test]
fn opening_a_conversation_writes_no_address_book_source() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
        DirectoryPerson,
    };
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: org.clone(),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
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
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: org.clone(),
            writes: Arc::clone(&writes),
        }),
    );
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, Vec::new())
            .with_my_user_id("me-org")
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-org".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@work.example".into()),
            }]),
    );
    hub.set_personen_search_text("Ada");

    hub.open_person_chat_path(&AccountId("teams-org".into()))
        .expect("open the 1:1");

    assert!(writes.lock().expect("writes").is_empty());
    assert_eq!(hub.person_mail_index().address_book_entries().len(), 1);
}

#[test]
fn placing_a_call_writes_no_address_book_source() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
        CallStartMedia, DirectoryPerson,
    };
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: org.clone(),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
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
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: org.clone(),
            writes: Arc::clone(&writes),
        }),
    );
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

    assert!(writes.lock().expect("writes").is_empty());
    assert_eq!(hub.person_mail_index().address_book_entries().len(), 1);
}

#[test]
fn chat_reports_the_used_account_to_the_address_book() {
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

    hub.open_person_chat_path(&org).expect("open the 1:1");

    assert_eq!(hub.address_book.kept_accounts(&person_id), vec![org]);
}

#[test]
fn call_reports_the_used_account_to_the_address_book() {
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

    assert_eq!(hub.address_book.kept_accounts(&person_id), vec![org]);
}

#[test]
fn saving_a_directory_person_stores_name_email_context_and_account_without_an_address_book_write() {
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
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "nia-org".into(),
                account_id: org.clone(),
                display_name: "Nia Keller".into(),
                email: Some("Nia@Org.Example".into()),
            },
        ]),
    );
    hub.set_personen_search_text("Nia");
    let before_entries = hub.person_mail_index().address_book_entries().to_vec();

    let directory_person = match &hub.personen_search_rows()[0] {
        PersonenListEntry::Directory {
            directory_person,
            offers_add,
            account_label,
        } => {
            assert!(*offers_add);
            assert_eq!(account_label, "Arbeit");
            directory_person.clone()
        }
        PersonenListEntry::Person(_) => panic!("DirectoryPerson was listed as a Person"),
    };

    assert!(hub.save_directory_person(&directory_person));

    let rows = hub.personen_list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].display_name, "Nia Keller");
    assert_eq!(
        rows[0].emails_or_phones,
        vec!["nia@org.example".to_string()]
    );
    assert_eq!(rows[0].person_id, PersonId("person:nia@org.example".into()));
    assert!(
        hub.person_mail_index()
            .in_context(&rows[0].person_id, ContextFilter::Work)
    );
    assert!(
        !hub.person_mail_index()
            .in_context(&rows[0].person_id, ContextFilter::Personal)
    );
    assert_eq!(
        hub.person_kept_accounts(&rows[0].person_id),
        vec![org.clone()]
    );
    hub.set_context_filter(ContextFilter::Personal);
    assert!(hub.personen_list().is_empty());

    hub.set_context_filter(ContextFilter::Work);
    let shown: Vec<String> = hub
        .personen_search_rows()
        .iter()
        .map(|row| match row {
            PersonenListEntry::Person(person) => person.display_name.clone(),
            PersonenListEntry::Directory {
                directory_person, ..
            } => panic!(
                "saved email stayed a second DirectoryPerson row: {}",
                directory_person.display_name
            ),
        })
        .collect();
    assert_eq!(shown, vec!["Nia Keller".to_string()]);
    assert_eq!(
        hub.personen_directory_hits(),
        &[DirectoryPerson {
            id: "nia-org".into(),
            account_id: org,
            display_name: "Nia Keller".into(),
            email: Some("Nia@Org.Example".into()),
        }]
    );
    assert_eq!(
        hub.person_mail_index().address_book_entries(),
        before_entries.as_slice()
    );
}

#[test]
fn saved_person_and_kept_account_survive_restart_and_address_book_removal() {
    use xbabel_core::{AddressBookSourceConfig, AddressBookSourceKind, DirectoryPerson};

    let org = AccountId("teams-org".into());
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("hub.sqlite");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: org.clone(),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: "https://contacts.example.ch/work".into(),
            username: Some("joe".into()),
        }],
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
    }

    let store = SqliteHubStore::open(&db_path).expect("reopen");
    let mut hub = HubController::boot(config, Box::new(store)).expect("reboot");
    hub.set_context_filter(ContextFilter::Work);
    let rows = hub.personen_list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].display_name, "Nia Keller");
    assert_eq!(
        rows[0].emails_or_phones,
        vec!["nia@org.example".to_string()]
    );
    assert_eq!(rows[0].person_id, PersonId("person:nia@org.example".into()));
    assert_eq!(
        hub.person_kept_accounts(&rows[0].person_id),
        vec![org.clone()]
    );
    assert!(
        hub.person_mail_index()
            .in_context(&rows[0].person_id, ContextFilter::Work)
    );
    assert!(hub.person_mail_index().address_book_entries().is_empty());

    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Nia Keller".into(),
            emails: vec!["nia@org.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.arm_settings_source_removal("work-book").expect("armed");
    hub.commit_settings_source_removal().expect("removed");

    let rows = hub.personen_list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].display_name, "Nia Keller");
    assert_eq!(rows[0].person_id, PersonId("person:nia@org.example".into()));
    assert_eq!(hub.person_kept_accounts(&rows[0].person_id), vec![org]);
    assert!(hub.person_mail_index().address_book_entries().is_empty());
}

#[test]
fn neu_writes_one_switched_on_address_book_source_and_creates_the_person() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
    };

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let home = AccountId("home-account".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: home.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        address_book_sources: vec![
            AddressBookSourceConfig {
                id: "work-book".into(),
                account_id: work.clone(),
                kind: AddressBookSourceKind::GraphContacts,
                context: ContextKind::Work,
                name: "Arbeit".into(),
                enabled: true,
                url: String::new(),
                username: None,
            },
            AddressBookSourceConfig {
                id: "home-book".into(),
                account_id: home.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Personal,
                name: "Privat".into(),
                enabled: true,
                url: "https://carddav.example".into(),
                username: None,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Bea".into(),
            emails: vec!["bea@home.example".into()],
            phones: vec!["+41790000000".into()],
            image: None,
            context: ContextKind::Personal,
        }]);
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: work,
            writes: Arc::clone(&writes),
        }),
    );
    hub.attach_address_book_provider(
        "home-book",
        Box::new(RecordingAddressBook {
            account_id: home,
            writes: Arc::clone(&writes),
        }),
    );

    assert!(hub.create_person_on_address_book_source(
        &Person {
            id: PersonId("person:ada@work.example".into()),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791234567".into()],
            image: None,
        },
        "work-book",
    ));

    assert_eq!(
        writes.lock().expect("writes").as_slice(),
        &[AddressBookWrite {
            source_id: "work-book".into(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791234567".into()],
        }]
    );
    hub.set_context_filter(ContextFilter::Work);
    let work_rows = hub.personen_list();
    assert_eq!(work_rows.len(), 1);
    assert_eq!(work_rows[0].display_name, "Ada Lovelace");
    assert_eq!(
        work_rows[0].emails_or_phones,
        vec!["ada@work.example".to_string()]
    );
    assert!(
        hub.person_mail_index()
            .in_context(&work_rows[0].person_id, ContextFilter::Work)
    );
    hub.set_context_filter(ContextFilter::Personal);
    let personal_rows = hub.personen_list();
    assert_eq!(personal_rows.len(), 1);
    assert_eq!(personal_rows[0].display_name, "Bea");
    let home = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "home-book")
        .expect("home entry");
    assert_eq!(home.display_name, "Bea");
    assert_eq!(home.emails, vec!["bea@home.example".to_string()]);
    assert_eq!(home.phones, vec!["+41790000000".to_string()]);
}

#[test]
fn neu_without_an_email_records_no_address_book_write() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
    };

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let config = HubConfig {
        address_book_sources: vec![AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: work.clone(),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: work,
            writes: Arc::clone(&writes),
        }),
    );
    let before = hub.person_mail_index().people().to_vec();

    assert!(!hub.create_person_on_address_book_source(
        &Person {
            id: PersonId("person:".into()),
            display_name: "Ada Lovelace".into(),
            emails: Vec::new(),
            phones: vec!["+41791234567".into()],
            image: None,
        },
        "work-book",
    ));
    assert!(!hub.create_person_on_address_book_source(
        &Person {
            id: PersonId("person:".into()),
            display_name: "Ada Lovelace".into(),
            emails: vec!["   ".into()],
            phones: Vec::new(),
            image: None,
        },
        "work-book",
    ));

    assert!(writes.lock().expect("writes").is_empty());
    assert_eq!(hub.person_mail_index().people(), before.as_slice());
    assert!(hub.personen_list().is_empty());
}

#[test]
fn cancelling_neu_records_no_address_book_write() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
    };

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let config = HubConfig {
        address_book_sources: vec![AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: work.clone(),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: work,
            writes: Arc::clone(&writes),
        }),
    );

    hub.stage_new_person(
        "Ada Lovelace",
        &["ada@work.example".to_string()],
        &["+41791234567".to_string()],
        "work-book",
    );
    hub.cancel_new_person();

    assert!(!hub.confirm_new_person());
    assert!(writes.lock().expect("writes").is_empty());
    assert!(hub.personen_list().is_empty());
}

#[test]
fn a_switched_off_address_book_source_records_no_write() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
    };

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let config = HubConfig {
        address_book_sources: vec![AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: work.clone(),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: false,
            url: String::new(),
            username: None,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: work,
            writes: Arc::clone(&writes),
        }),
    );

    assert!(!hub.create_person_on_address_book_source(
        &Person {
            id: PersonId("person:ada@work.example".into()),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791234567".into()],
            image: None,
        },
        "work-book",
    ));

    assert!(writes.lock().expect("writes").is_empty());
    assert!(hub.personen_list().is_empty());
}
