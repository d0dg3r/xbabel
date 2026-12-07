use super::*;

#[test]
fn adding_an_existing_person_writes_only_that_address_book_source() {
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
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        }]);
    let person_id = PersonId("person:ada@work.example".into());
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

    assert!(hub.add_person_to_address_book_source(&person_id, "home-book"));

    assert_eq!(
        writes.lock().expect("writes").as_slice(),
        &[AddressBookWrite {
            source_id: "home-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
        }]
    );
    let work_entry = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "work-book")
        .expect("work entry");
    assert_eq!(work_entry.display_name, "Ada");
    assert_eq!(work_entry.phones, vec!["+41791111111".to_string()]);
    let home_entry = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "home-book")
        .expect("home entry");
    assert_eq!(home_entry.display_name, "Ada");
    assert_eq!(home_entry.emails, vec!["ada@work.example".to_string()]);
    assert_eq!(home_entry.phones, vec!["+41791111111".to_string()]);
    assert_eq!(hub.person_mail_index().people().len(), 1);
}

#[test]
fn replacing_one_address_book_source_shows_its_fields_and_leaves_the_other() {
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

        fn replace_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let home = AccountId("home-account".into());
    let config = HubConfig {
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
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Ada Home".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41792222222".into()],
            image: None,
            context: ContextKind::Personal,
        },
    ]);
    let person_id = PersonId("person:ada@work.example".into());
    let writes = Arc::new(Mutex::new(Vec::new()));
    for (source_id, account_id) in [("work-book", work), ("home-book", home)] {
        hub.attach_address_book_provider(
            source_id,
            Box::new(RecordingAddressBook {
                account_id,
                writes: Arc::clone(&writes),
            }),
        );
    }

    assert!(hub.replace_person_on_address_book_source(&person_id, "work-book"));

    assert_eq!(
        writes.lock().expect("writes").as_slice(),
        &[AddressBookWrite {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into(), "+41792222222".into()],
        }]
    );
    assert_eq!(
        hub.person_address_book_source_fields(&person_id),
        vec![
            PersonAddressBookSourceFields {
                source_id: "home-book".into(),
                source_name: "Privat".into(),
                display_name: "Ada Home".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41792222222".into()],
            },
            PersonAddressBookSourceFields {
                source_id: "work-book".into(),
                source_name: "Arbeit".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41791111111".into(), "+41792222222".into()],
            },
        ]
    );
    let shown = hub
        .person_mail_index()
        .person(&person_id)
        .expect("person")
        .emails
        .clone();
    assert_eq!(shown, vec!["ada@work.example".to_string()]);
}

#[test]
fn removing_one_address_book_source_records_only_that_removal() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind};

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct RecordedRemoval {
        source_id: String,
        email: String,
    }

    struct RecordingAddressBook {
        account_id: AccountId,
        removals: Arc<Mutex<Vec<RecordedRemoval>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn remove_entry(&mut self, source_id: &str, email: &str) -> Result<(), ProviderError> {
            self.removals
                .lock()
                .expect("removals")
                .push(RecordedRemoval {
                    source_id: source_id.to_string(),
                    email: email.to_string(),
                });
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let home = AccountId("home-account".into());
    let config = HubConfig {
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
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Ada Home".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41792222222".into()],
            image: None,
            context: ContextKind::Personal,
        },
    ]);
    let person_id = PersonId("person:ada@work.example".into());
    let removals = Arc::new(Mutex::new(Vec::new()));
    for (source_id, account_id) in [("work-book", work), ("home-book", home)] {
        hub.attach_address_book_provider(
            source_id,
            Box::new(RecordingAddressBook {
                account_id,
                removals: Arc::clone(&removals),
            }),
        );
    }

    assert!(hub.remove_person_from_address_book_source(&person_id, "work-book"));

    assert_eq!(
        removals.lock().expect("removals").as_slice(),
        &[RecordedRemoval {
            source_id: "work-book".into(),
            email: "ada@work.example".into(),
        }]
    );
    assert!(
        hub.person_mail_index()
            .address_book_entries()
            .iter()
            .all(|entry| entry.source_id != "work-book")
    );
    let home_entry = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "home-book")
        .expect("home entry");
    assert_eq!(home_entry.display_name, "Ada Home");
    assert_eq!(home_entry.phones, vec!["+41792222222".to_string()]);
    assert_eq!(
        hub.personen_list()
            .iter()
            .map(|row| row.display_name.clone())
            .collect::<Vec<_>>(),
        vec!["Ada Home".to_string()]
    );
}

#[test]
fn removing_the_address_book_source_keeps_the_person_when_mail_remains() {
    use xbabel_core::{AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind};

    struct AcceptingAddressBook {
        account_id: AccountId,
    }

    impl AddressBookProvider for AcceptingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn remove_entry(&mut self, _source_id: &str, _email: &str) -> Result<(), ProviderError> {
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
        id: "mail-ada".into(),
        source_id: "mail".into(),
        context: ContextKind::Work,
        subject: "An Ada".into(),
        snippet: "kurz".into(),
        sent_at_epoch_secs: 1_700_000_100,
        from: vec!["ada@work.example".into()],
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        body: None,
        attachments: Vec::new(),
    }]);
    hub.attach_address_book_provider(
        "work-book",
        Box::new(AcceptingAddressBook { account_id: work }),
    );
    let person_id = PersonId("person:ada@work.example".into());

    assert!(hub.remove_person_from_address_book_source(&person_id, "work-book"));

    hub.set_context_filter(ContextFilter::Work);
    let rows = hub.personen_list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].display_name, "Ada");
    assert_eq!(rows[0].person_id, person_id);
    assert!(hub.person_mail_index().address_book_entries().is_empty());
}

#[test]
fn removing_the_address_book_source_keeps_a_locally_saved_person() {
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, DirectoryPerson,
    };

    struct AcceptingAddressBook {
        account_id: AccountId,
    }

    impl AddressBookProvider for AcceptingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn remove_entry(&mut self, _source_id: &str, _email: &str) -> Result<(), ProviderError> {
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
    hub.set_context_filter(ContextFilter::Work);
    assert!(hub.save_directory_person(&DirectoryPerson {
        id: "ada-org".into(),
        account_id: org.clone(),
        display_name: "Ada".into(),
        email: Some("ada@work.example".into()),
    }));
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Book".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.attach_address_book_provider(
        "work-book",
        Box::new(AcceptingAddressBook { account_id: org }),
    );
    let person_id = PersonId("person:ada@work.example".into());

    assert!(hub.remove_person_from_address_book_source(&person_id, "work-book"));

    let rows = hub.personen_list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].person_id, person_id);
    assert_eq!(rows[0].display_name, "Ada");
    assert!(hub.person_mail_index().address_book_entries().is_empty());
}

#[test]
fn saving_a_directory_person_records_no_address_book_source_write() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
        DirectoryPerson,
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

        fn replace_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }

        fn remove_entry(&mut self, source_id: &str, email: &str) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(AddressBookWrite {
                source_id: source_id.to_string(),
                display_name: String::new(),
                emails: vec![email.to_string()],
                phones: Vec::new(),
            });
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

    assert!(hub.save_directory_person(&DirectoryPerson {
        id: "ada-org".into(),
        account_id: org,
        display_name: "Ada".into(),
        email: Some("ada@work.example".into()),
    }));

    assert!(writes.lock().expect("writes").is_empty());
    assert!(hub.person_mail_index().address_book_entries().is_empty());
    assert_eq!(hub.personen_list().len(), 1);
}

#[test]
fn reconcile_writes_the_merged_person_only_to_selected_switched_on_sources() {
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

        fn replace_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let home = AccountId("home-account".into());
    let archive = AccountId("archive-account".into());
    let config = HubConfig {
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
            AddressBookSourceConfig {
                id: "off-book".into(),
                account_id: archive.clone(),
                kind: AddressBookSourceKind::GraphContacts,
                context: ContextKind::Work,
                name: "Archiv".into(),
                enabled: false,
                url: String::new(),
                username: None,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into(), "ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Ada Home".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41792222222".into()],
            image: None,
            context: ContextKind::Personal,
        },
        AddressBookEntry {
            source_id: "off-book".into(),
            display_name: "Ada Off".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41793333333".into()],
            image: None,
            context: ContextKind::Work,
        },
    ]);
    let writes = Arc::new(Mutex::new(Vec::new()));
    for (source_id, account_id) in [
        ("work-book", work),
        ("home-book", home),
        ("off-book", archive),
    ] {
        hub.attach_address_book_provider(
            source_id,
            Box::new(RecordingAddressBook {
                account_id,
                writes: Arc::clone(&writes),
            }),
        );
    }
    let person_id = PersonId("person:ada@shared.example".into());

    assert!(
        hub.reconcile_person_onto_selected_address_book_sources(
            &person_id,
            &["work-book".to_string(), "off-book".to_string()],
        )
        .is_ok()
    );

    assert_eq!(
        writes.lock().expect("writes").as_slice(),
        &[AddressBookWrite {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into(), "ada@work.example".into(),],
            phones: vec![
                "+41791111111".into(),
                "+41792222222".into(),
                "+41793333333".into(),
            ],
        }]
    );
    let home = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "home-book")
        .expect("home entry");
    assert_eq!(home.display_name, "Ada Home");
    assert_eq!(home.emails, vec!["ada@shared.example".to_string()]);
    assert_eq!(home.phones, vec!["+41792222222".to_string()]);
    let off = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "off-book")
        .expect("off entry");
    assert_eq!(off.display_name, "Ada Off");
    assert_eq!(off.phones, vec!["+41793333333".to_string()]);
}

#[test]
fn reconcile_writes_a_selected_switched_on_source_where_she_is_new() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
    };

    struct RecordingAddressBook {
        account_id: AccountId,
        creates: Arc<Mutex<Vec<AddressBookWrite>>>,
        replaces: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.creates.lock().expect("creates").push(write);
            Ok(())
        }

        fn replace_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.replaces.lock().expect("replaces").push(write);
            Ok(())
        }
    }

    let work = AccountId("work-account".into());
    let home = AccountId("home-account".into());
    let config = HubConfig {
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
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        }]);
    let creates = Arc::new(Mutex::new(Vec::new()));
    let replaces = Arc::new(Mutex::new(Vec::new()));
    for (source_id, account_id) in [("work-book", work), ("home-book", home)] {
        hub.attach_address_book_provider(
            source_id,
            Box::new(RecordingAddressBook {
                account_id,
                creates: Arc::clone(&creates),
                replaces: Arc::clone(&replaces),
            }),
        );
    }
    let person_id = PersonId("person:ada@shared.example".into());

    assert!(
        hub.reconcile_person_onto_selected_address_book_sources(
            &person_id,
            &["home-book".to_string()],
        )
        .is_ok()
    );

    assert_eq!(
        creates.lock().expect("creates").as_slice(),
        &[AddressBookWrite {
            source_id: "home-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41791111111".into()],
        }]
    );
    assert!(replaces.lock().expect("replaces").is_empty());
    let home = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "home-book")
        .expect("home entry");
    assert_eq!(home.display_name, "Ada Work");
    assert_eq!(home.emails, vec!["ada@shared.example".to_string()]);
    assert_eq!(home.phones, vec!["+41791111111".to_string()]);
    let work_entry = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "work-book")
        .expect("work entry");
    assert_eq!(work_entry.display_name, "Ada Work");
    assert_eq!(work_entry.phones, vec!["+41791111111".to_string()]);
    assert!(
        hub.personen_list()
            .iter()
            .any(|row| row.person_id == person_id)
    );
}
