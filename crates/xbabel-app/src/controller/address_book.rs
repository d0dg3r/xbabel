use xbabel_core::{AddressBookProvider, AddressBookWrite, Person, PersonId};

/// Explicit **AddressBookSource** writes. The module reads the **Person** it already holds.
pub(crate) struct AddressBook {
    people: Vec<Person>,
    providers: Vec<(String, Box<dyn AddressBookProvider>)>,
}

impl AddressBook {
    pub(crate) fn holding(people: Vec<Person>) -> Self {
        Self {
            people,
            providers: Vec::new(),
        }
    }

    pub(crate) fn attach_provider(
        &mut self,
        source_id: &str,
        provider: Box<dyn AddressBookProvider>,
    ) {
        self.providers.push((source_id.to_string(), provider));
    }

    /// Add an existing **Person** to one **AddressBookSource**. Her name, emails, and phones come from her.
    pub(crate) fn add_person(&mut self, person_id: &PersonId, source_id: &str) -> bool {
        let Some(person) = self
            .people
            .iter()
            .find(|person| &person.id == person_id)
            .cloned()
        else {
            return false;
        };
        let Some(provider) = self
            .providers
            .iter_mut()
            .find(|(id, _)| id == source_id)
            .map(|(_, provider)| provider)
        else {
            return false;
        };
        provider
            .create_entry(AddressBookWrite {
                source_id: source_id.to_string(),
                display_name: person.display_name,
                emails: person.emails,
                phones: person.phones,
            })
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use xbabel_core::{
        AccountId, AddressBookProvider, AddressBookWrite, Person, PersonId, ProviderError,
    };

    use super::*;

    struct RecordingAddressBook {
        account_id: AccountId,
        writes: Arc<Mutex<Vec<AddressBookWrite>>>,
    }

    impl AddressBookProvider for RecordingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<xbabel_core::AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
        }

        fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
            self.writes.lock().expect("writes").push(write);
            Ok(())
        }
    }

    #[test]
    fn adding_an_existing_person_writes_her_name_emails_and_phones() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
        }]);
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "home-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("home-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(book.add_person(&person_id, "home-book"));

        assert_eq!(
            writes.lock().expect("writes").as_slice(),
            &[AddressBookWrite {
                source_id: "home-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41791111111".into()],
            }]
        );
    }
}
