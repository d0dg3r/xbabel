use super::*;

#[test]
fn search_chat_call_and_sync_timer_do_not_reconcile() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, AddressBookWrite,
        CallStartMedia, ConversationKind, ConversationSummary,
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
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        }]);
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
    let writes = Arc::new(Mutex::new(Vec::new()));
    hub.attach_address_book_provider(
        "work-book",
        Box::new(RecordingAddressBook {
            account_id: org.clone(),
            writes: Arc::clone(&writes),
        }),
    );
    hub.note_live_session(org.clone(), 9222);
    hub.attach_chat_provider(Box::new(ListingChat {
        account_id: org.clone(),
    }));
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: org.clone(),
        state: None,
    }));
    let person_id = PersonId("person:ada@work.example".into());

    hub.set_personen_search_text("Ada");
    hub.choose_personen_row(&person_id, 1_700_000_200);
    hub.open_person_chat_path(&org).expect("chat");
    assert_eq!(hub.section(), HubSection::Chats);
    hub.place_person_call_path(&org, CallStartMedia::Audio)
        .expect("call");
    assert_eq!(hub.section(), HubSection::Calls);
    let start = hub.begin_hub_sync(1_700_000_300).expect("sync starts");
    let fetched = xbabel_mail::fetch_person_mail(
        &start.address_book_sources,
        &start.mail_sources,
        hub.secrets_mut(),
        start.now_epoch_secs,
        None,
        None,
    );
    let _ = hub.apply_mail_sync(fetched, start.now_epoch_secs);
    let _ = hub.poll_calls(14);
    let _ = hub.poll_reminders(1_700_000_300, 14);
    let _ = hub.apply_background_inbox_refresh(14);

    assert!(writes.lock().expect("writes").is_empty());
    let entry = hub
        .person_mail_index()
        .address_book_entries()
        .iter()
        .find(|entry| entry.source_id == "work-book")
        .expect("work entry");
    assert_eq!(entry.display_name, "Ada");
    assert_eq!(entry.emails, vec!["ada@work.example".to_string()]);
    assert_eq!(entry.phones, vec!["+41791111111".to_string()]);
}

#[test]
fn reconcile_names_a_failed_source_and_keeps_the_person_and_earlier_writes() {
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
            if write.source_id == "home-book" {
                return Err(ProviderError::new("down"));
            }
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
    ]);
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
    let person_id = PersonId("person:ada@shared.example".into());

    let err = hub
        .reconcile_person_onto_selected_address_book_sources(
            &person_id,
            &["work-book".to_string(), "home-book".to_string()],
        )
        .expect_err("home source fails");

    assert_eq!(err.message, "Privat");
    assert!(
        hub.personen_list()
            .iter()
            .any(|row| row.person_id == person_id)
    );
    assert_eq!(
        writes.lock().expect("writes").as_slice(),
        &[AddressBookWrite {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into(), "ada@work.example".into(),],
            phones: vec!["+41791111111".into(), "+41792222222".into()],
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
}
