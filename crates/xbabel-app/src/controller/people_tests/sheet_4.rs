use super::*;

#[test]
fn removing_the_last_anchor_drops_the_person_from_the_list() {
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
    hub.attach_address_book_provider(
        "work-book",
        Box::new(AcceptingAddressBook { account_id: work }),
    );
    let person_id = PersonId("person:ada@work.example".into());

    assert!(hub.remove_person_from_address_book_source(&person_id, "work-book"));

    assert!(hub.personen_list().is_empty());
    assert!(hub.person_mail_index().person(&person_id).is_none());
    assert!(hub.person_mail_index().address_book_entries().is_empty());
}
