use std::collections::HashMap;

use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, AddressBookWrite,
    ContextKind, Person, PersonId, ProviderError,
};

/// Explicit **AddressBookSource** writes. The module reads the **Person** it already holds.
pub(crate) struct AddressBook {
    people: Vec<Person>,
    entries: Vec<AddressBookEntry>,
    sources: Vec<AddressBookSourceConfig>,
    providers: Vec<(String, Box<dyn AddressBookProvider>)>,
    kept_accounts: HashMap<PersonId, Vec<AccountId>>,
}

impl AddressBook {
    pub(crate) fn holding(people: Vec<Person>) -> Self {
        Self {
            people,
            entries: Vec::new(),
            sources: Vec::new(),
            providers: Vec::new(),
            kept_accounts: HashMap::new(),
        }
    }

    /// Keep the **Account** of a saved **DirectoryPerson**.
    pub(crate) fn save_directory_person(
        &mut self,
        directory_person: &xbabel_core::DirectoryPerson,
    ) -> bool {
        let Some(email) = directory_person.email.as_deref() else {
            return false;
        };
        let normalized = xbabel_core::normalize_email(email);
        if normalized.is_empty() || self.person_id_for_email(&normalized).is_some() {
            return false;
        }
        let person_id = PersonId(format!("person:{normalized}"));
        self.people.push(Person {
            id: person_id.clone(),
            display_name: directory_person.display_name.clone(),
            emails: vec![normalized],
            phones: Vec::new(),
            image: None,
        });
        self.kept_accounts
            .entry(person_id)
            .or_default()
            .push(directory_person.account_id.clone());
        true
    }

    /// Keep the **Account** a chat or a **Call** used for a **Person** who already exists.
    pub(crate) fn record_used_account(
        &mut self,
        directory_person: &xbabel_core::DirectoryPerson,
    ) -> bool {
        let Some(email) = directory_person.email.as_deref() else {
            return false;
        };
        let Some(person_id) = self.person_id_for_email(&xbabel_core::normalize_email(email)) else {
            return false;
        };
        let accounts = self.kept_accounts.entry(person_id).or_default();
        if !accounts.contains(&directory_person.account_id) {
            accounts.push(directory_person.account_id.clone());
        }
        true
    }

    fn person_id_for_email(&self, normalized_email: &str) -> Option<PersonId> {
        self.people
            .iter()
            .find(|person| person.emails.iter().any(|email| email == normalized_email))
            .map(|person| person.id.clone())
    }

    /// **Account**s kept for this **Person**.
    pub(crate) fn kept_accounts(&self, person_id: &PersonId) -> Vec<AccountId> {
        self.kept_accounts
            .get(person_id)
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn replace_people(&mut self, people: Vec<Person>) {
        self.people = people;
    }

    pub(crate) fn remember_entry(&mut self, entry: AddressBookEntry) {
        self.entries.push(entry);
    }

    pub(crate) fn remember_source(&mut self, source: AddressBookSourceConfig) {
        self.sources.push(source);
    }

    pub(crate) fn replace_entries(&mut self, entries: Vec<AddressBookEntry>) {
        self.entries.clear();
        for entry in entries {
            self.remember_entry(entry);
        }
    }

    pub(crate) fn replace_sources(&mut self, sources: Vec<AddressBookSourceConfig>) {
        self.sources.clear();
        for source in sources {
            self.remember_source(source);
        }
    }

    fn switched_on(&self, source_id: &str) -> bool {
        if self.sources.is_empty() {
            return true;
        }
        self.sources
            .iter()
            .any(|source| source.id == source_id && source.enabled)
    }

    pub(crate) fn attach_provider(
        &mut self,
        source_id: &str,
        provider: Box<dyn AddressBookProvider>,
    ) {
        if let Some((_, existing)) = self.providers.iter_mut().find(|(id, _)| id == source_id) {
            *existing = provider;
            return;
        }
        self.providers.push((source_id.to_string(), provider));
    }

    pub(crate) fn entries(&self) -> &[AddressBookEntry] {
        &self.entries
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
        if !self.switched_on(source_id) {
            return false;
        }
        let wrote = {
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
                    display_name: person.display_name.clone(),
                    emails: person.emails.clone(),
                    phones: person.phones.clone(),
                })
                .is_ok()
        };
        if wrote {
            self.record_person_on_source(source_id, &person, false);
        }
        wrote
    }

    /// Replace one source's entry with the **Person** the module already holds.
    pub(crate) fn replace_person(&mut self, person_id: &PersonId, source_id: &str) -> bool {
        let Some(person) = self
            .people
            .iter()
            .find(|person| &person.id == person_id)
            .cloned()
        else {
            return false;
        };
        if !self.switched_on(source_id) {
            return false;
        }
        let on_source = self.entries.iter().any(|entry| {
            entry.source_id == source_id
                && entry
                    .emails
                    .iter()
                    .any(|email| person.emails.iter().any(|own| own == email))
        });
        if !on_source {
            return false;
        }
        let wrote = {
            let Some(provider) = self
                .providers
                .iter_mut()
                .find(|(id, _)| id == source_id)
                .map(|(_, provider)| provider)
            else {
                return false;
            };
            provider
                .replace_entry(AddressBookWrite {
                    source_id: source_id.to_string(),
                    display_name: person.display_name.clone(),
                    emails: person.emails.clone(),
                    phones: person.phones.clone(),
                })
                .is_ok()
        };
        if wrote {
            self.record_person_on_source(source_id, &person, true);
        }
        wrote
    }

    /// Create one entry from a **Person**. Her name, emails, and phones come from her.
    pub(crate) fn create_person(&mut self, person: &Person, source_id: &str) -> bool {
        if !self.switched_on(source_id) {
            return false;
        }
        let wrote = {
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
                    display_name: person.display_name.clone(),
                    emails: person.emails.clone(),
                    phones: person.phones.clone(),
                })
                .is_ok()
        };
        if wrote {
            self.record_person_on_source(source_id, person, false);
        }
        wrote
    }

    /// Remove one source's entry. The email comes from the **Person** already on that source.
    pub(crate) fn remove_person(&mut self, person_id: &PersonId, source_id: &str) -> bool {
        let Some(person) = self
            .people
            .iter()
            .find(|person| &person.id == person_id)
            .cloned()
        else {
            return false;
        };
        if !self.switched_on(source_id) {
            return false;
        }
        let Some(email) = self
            .entries
            .iter()
            .find(|entry| {
                entry.source_id == source_id
                    && entry
                        .emails
                        .iter()
                        .any(|email| person.emails.iter().any(|own| own == email))
            })
            .and_then(|entry| {
                entry
                    .emails
                    .iter()
                    .find(|email| person.emails.iter().any(|own| own == *email))
                    .cloned()
            })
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
        provider.remove_entry(source_id, &email).is_ok()
    }

    /// Copy the **Person** onto each selected **AddressBookSource**.
    pub(crate) fn reconcile_person(
        &mut self,
        person_id: &PersonId,
        source_ids: &[String],
    ) -> Result<(), ProviderError> {
        let Some(person) = self
            .people
            .iter()
            .find(|person| &person.id == person_id)
            .cloned()
        else {
            return Err(ProviderError::new("Person nicht gefunden"));
        };
        for source_id in source_ids {
            if !self.switched_on(source_id) {
                continue;
            }
            let on_source = self.entries.iter().any(|entry| {
                entry.source_id == *source_id
                    && entry
                        .emails
                        .iter()
                        .any(|email| person.emails.iter().any(|own| own == email))
            });
            let Some(provider) = self
                .providers
                .iter_mut()
                .find(|(id, _)| id == source_id)
                .map(|(_, provider)| provider)
            else {
                return Err(ProviderError::new("AddressBookSource fehlt"));
            };
            let write = AddressBookWrite {
                source_id: source_id.clone(),
                display_name: person.display_name.clone(),
                emails: person.emails.clone(),
                phones: person.phones.clone(),
            };
            let wrote = if on_source {
                provider.replace_entry(write)
            } else {
                provider.create_entry(write)
            };
            if wrote.is_err() {
                let name = self
                    .sources
                    .iter()
                    .find(|source| source.id == *source_id)
                    .map(|source| source.name.clone())
                    .unwrap_or_else(|| source_id.clone());
                return Err(ProviderError::new(name));
            }
            self.record_person_on_source(source_id, &person, on_source);
        }
        Ok(())
    }

    fn record_person_on_source(&mut self, source_id: &str, person: &Person, on_source: bool) {
        let context = self
            .sources
            .iter()
            .find(|source| source.id == source_id)
            .map(|source| source.context)
            .unwrap_or(ContextKind::Work);
        let entry = AddressBookEntry {
            source_id: source_id.to_string(),
            display_name: person.display_name.clone(),
            emails: person.emails.clone(),
            phones: person.phones.clone(),
            image: person.image.clone(),
            context,
        };
        if on_source {
            if let Some(existing) = self.entries.iter_mut().find(|entry| {
                entry.source_id == source_id
                    && entry
                        .emails
                        .iter()
                        .any(|email| person.emails.iter().any(|own| own == email))
            }) {
                *existing = entry;
            }
        } else {
            self.entries.push(entry);
        }
    }
}

impl super::HubController {
    /// Synchronize configured address book and mail sources into `person_mail_index`.
    pub fn sync_person_mail_now(&mut self, now_epoch_secs: i64) -> xbabel_mail::MailSyncReport {
        #[derive(Default)]
        struct NoopPersonMailCache;
        impl xbabel_core::PersonMailCache for NoopPersonMailCache {
            fn upsert_person(&mut self, _person: &Person) -> Result<(), ProviderError> {
                Ok(())
            }
            fn upsert_mail_message(
                &mut self,
                _message: &xbabel_core::MailMessage,
            ) -> Result<(), ProviderError> {
                Ok(())
            }
        }
        let address_book_sources = self.config.address_book_sources.clone();
        let mail_sources = self.config.mail_sources.clone();
        let mut cache = NoopPersonMailCache;
        let mut report = xbabel_mail::sync_address_book_sources(
            &address_book_sources,
            &*self.secrets,
            &mut self.person_mail_index,
            &mut cache,
            None,
        );
        let mail_report = xbabel_mail::sync_mail_sources(
            &mail_sources,
            &*self.secrets,
            &mut self.person_mail_index,
            &mut cache,
            now_epoch_secs,
            None,
        );
        report.synced_mailboxes = mail_report.synced_mailboxes;
        report.upserted_messages = mail_report.upserted_messages;
        report.errors.extend(mail_report.errors);
        self.last_mail_sync_epoch_secs = Some(now_epoch_secs);
        report
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use xbabel_core::{
        AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig,
        AddressBookSourceKind, AddressBookWrite, ContextKind, Person, PersonId, ProviderError,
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

    struct RefusingAddressBook {
        account_id: AccountId,
    }

    impl AddressBookProvider for RefusingAddressBook {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn list_entries(&self) -> Result<Vec<xbabel_core::AddressBookEntry>, ProviderError> {
            Ok(Vec::new())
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
            image: None,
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

    #[test]
    fn replacing_one_source_writes_the_person_not_that_sources_own_fields() {
        let person_id = PersonId("person:ada@shared.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@shared.example".into(), "ada@work.example".into()],
            phones: vec!["+41791111111".into(), "+41792222222".into()],
            image: None,
        }]);
        book.remember_entry(AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(book.replace_person(&person_id, "work-book"));

        assert_eq!(
            writes.lock().expect("writes").as_slice(),
            &[AddressBookWrite {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@shared.example".into(), "ada@work.example".into(),],
                phones: vec!["+41791111111".into(), "+41792222222".into()],
            }]
        );
    }

    #[test]
    fn creating_a_person_writes_her_name_emails_and_phones() {
        let person = Person {
            id: PersonId("person:ada@work.example".into()),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791234567".into()],
            image: None,
        };
        let mut book = AddressBook::holding(Vec::new());
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(book.create_person(&person, "work-book"));

        assert_eq!(
            writes.lock().expect("writes").as_slice(),
            &[AddressBookWrite {
                source_id: "work-book".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41791234567".into()],
            }]
        );
    }

    #[test]
    fn creating_a_person_keeps_her_name_emails_and_phones() {
        let person = Person {
            id: PersonId("person:ada@work.example".into()),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791234567".into()],
            image: None,
        };
        let mut book = AddressBook::holding(vec![person.clone()]);
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("work-account".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
        });
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::new(Mutex::new(Vec::new())),
            }),
        );

        assert!(book.create_person(&person, "work-book"));

        assert_eq!(
            book.entries(),
            &[AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41791234567".into()],
                image: None,
                context: ContextKind::Work,
            }]
        );
    }

    #[test]
    fn removing_one_source_removes_the_email_the_person_already_has() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
        }]);
        book.remember_entry(AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(book.remove_person(&person_id, "work-book"));

        assert_eq!(
            writes.lock().expect("writes").as_slice(),
            &[AddressBookWrite {
                source_id: "work-book".into(),
                display_name: String::new(),
                emails: vec!["ada@work.example".into()],
                phones: Vec::new(),
            }]
        );
    }

    #[test]
    fn reconciling_a_selected_source_writes_the_person_she_already_is() {
        let person_id = PersonId("person:ada@shared.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@shared.example".into(), "ada@work.example".into()],
            phones: vec!["+41791111111".into(), "+41792222222".into()],
            image: None,
        }]);
        book.remember_entry(AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        book.reconcile_person(&person_id, &["work-book".to_string()])
            .expect("selected source");

        assert_eq!(
            writes.lock().expect("writes").as_slice(),
            &[AddressBookWrite {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@shared.example".into(), "ada@work.example".into(),],
                phones: vec!["+41791111111".into(), "+41792222222".into()],
            }]
        );
    }

    #[test]
    fn reconciling_a_selected_source_where_she_is_new_writes_the_person() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
        }]);
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "home-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("home-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        book.reconcile_person(&person_id, &["home-book".to_string()])
            .expect("new source");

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

    #[test]
    fn a_switched_off_source_refuses_an_add() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
        }]);
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("work-account".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: false,
            url: String::new(),
            username: None,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(!book.add_person(&person_id, "work-book"));
        assert!(writes.lock().expect("writes").is_empty());
    }

    #[test]
    fn a_switched_off_source_refuses_a_replace() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
        }]);
        book.remember_entry(AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        });
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("work-account".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: false,
            url: String::new(),
            username: None,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(!book.replace_person(&person_id, "work-book"));
        assert!(writes.lock().expect("writes").is_empty());
    }

    #[test]
    fn a_switched_off_source_refuses_a_create() {
        let person = Person {
            id: PersonId("person:ada@work.example".into()),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
        };
        let mut book = AddressBook::holding(Vec::new());
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("work-account".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: false,
            url: String::new(),
            username: None,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(!book.create_person(&person, "work-book"));
        assert!(writes.lock().expect("writes").is_empty());
    }

    #[test]
    fn a_switched_off_source_refuses_a_remove() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
        }]);
        book.remember_entry(AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        });
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("work-account".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: false,
            url: String::new(),
            username: None,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(!book.remove_person(&person_id, "work-book"));
        assert!(writes.lock().expect("writes").is_empty());
    }

    #[test]
    fn reconciling_skips_a_switched_off_source() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
        }]);
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("work-account".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: false,
            url: String::new(),
            username: None,
        });
        book.remember_source(AddressBookSourceConfig {
            id: "home-book".into(),
            account_id: AccountId("home-account".into()),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Personal,
            name: "Privat".into(),
            enabled: true,
            url: String::new(),
            username: None,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );
        book.attach_provider(
            "home-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("home-account".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(
            book.reconcile_person(
                &person_id,
                &["work-book".to_string(), "home-book".to_string()],
            )
            .is_ok()
        );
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

    #[test]
    fn a_failed_source_is_named_and_the_person_and_earlier_write_stay() {
        let person_id = PersonId("person:ada@shared.example".into());
        let person = Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@shared.example".into(), "ada@work.example".into()],
            phones: vec!["+41791111111".into(), "+41792222222".into()],
            image: None,
        };
        let mut book = AddressBook::holding(vec![person.clone()]);
        book.remember_entry(AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Work".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        });
        book.remember_entry(AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Ada Home".into(),
            emails: vec!["ada@shared.example".into()],
            phones: vec!["+41792222222".into()],
            image: None,
            context: ContextKind::Personal,
        });
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("work-account".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
        });
        book.remember_source(AddressBookSourceConfig {
            id: "home-book".into(),
            account_id: AccountId("home-account".into()),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Personal,
            name: "Privat".into(),
            enabled: true,
            url: String::new(),
            username: None,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("work-account".into()),
                writes: Arc::clone(&writes),
            }),
        );
        book.attach_provider(
            "home-book",
            Box::new(RefusingAddressBook {
                account_id: AccountId("home-account".into()),
            }),
        );

        let err = book
            .reconcile_person(
                &person_id,
                &["work-book".to_string(), "home-book".to_string()],
            )
            .expect_err("home source fails");

        assert_eq!(err.message, "Privat");
        assert_eq!(
            book.people.iter().find(|kept| kept.id == person_id),
            Some(&person)
        );
        assert_eq!(
            writes.lock().expect("writes").as_slice(),
            &[AddressBookWrite {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@shared.example".into(), "ada@work.example".into(),],
                phones: vec!["+41791111111".into(), "+41792222222".into()],
            }]
        );
        let home = book
            .entries
            .iter()
            .find(|entry| entry.source_id == "home-book")
            .expect("home entry");
        assert_eq!(home.display_name, "Ada Home");
    }

    #[test]
    fn saving_a_directory_person_keeps_her_account() {
        let mut book = AddressBook::holding(Vec::new());
        let account = AccountId("teams-org".into());

        assert!(book.save_directory_person(&xbabel_core::DirectoryPerson {
            id: "nia-org".into(),
            account_id: account.clone(),
            display_name: "Nia Keller".into(),
            email: Some("Nia@Org.Example".into()),
        }));

        assert_eq!(
            book.kept_accounts(&PersonId("person:nia@org.example".into())),
            vec![account]
        );
    }

    #[test]
    fn saving_a_directory_person_who_already_exists_does_not_keep_her_account() {
        let person_id = PersonId("person:ada@work.example".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
        }]);

        assert!(!book.save_directory_person(&xbabel_core::DirectoryPerson {
            id: "ada-org".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Ada Lovelace".into(),
            email: Some("Ada@Work.Example".into()),
        }));
        assert!(book.kept_accounts(&person_id).is_empty());
    }

    #[test]
    fn saving_the_same_directory_person_again_keeps_one_account() {
        let mut book = AddressBook::holding(Vec::new());
        let account = AccountId("teams-org".into());
        let directory_person = xbabel_core::DirectoryPerson {
            id: "nia-org".into(),
            account_id: account.clone(),
            display_name: "Nia Keller".into(),
            email: Some("Nia@Org.Example".into()),
        };

        assert!(book.save_directory_person(&directory_person));
        assert!(!book.save_directory_person(&directory_person));
        assert_eq!(
            book.kept_accounts(&PersonId("person:nia@org.example".into())),
            vec![account]
        );
    }

    #[test]
    fn recording_a_used_account_keeps_it_when_the_person_exists() {
        let person_id = PersonId("person:ada@work.example".into());
        let account = AccountId("teams-org".into());
        let mut book = AddressBook::holding(vec![Person {
            id: person_id.clone(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
        }]);

        assert!(book.record_used_account(&xbabel_core::DirectoryPerson {
            id: "ada-org".into(),
            account_id: account.clone(),
            display_name: "Ada Lovelace".into(),
            email: Some("Ada@Work.Example".into()),
        }));
        assert_eq!(book.kept_accounts(&person_id), vec![account]);
    }

    #[test]
    fn saving_a_directory_person_writes_no_address_book_source() {
        let mut book = AddressBook::holding(Vec::new());
        book.remember_source(AddressBookSourceConfig {
            id: "work-book".into(),
            account_id: AccountId("teams-org".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            enabled: true,
            url: String::new(),
            username: None,
        });
        let writes = Arc::new(Mutex::new(Vec::new()));
        book.attach_provider(
            "work-book",
            Box::new(RecordingAddressBook {
                account_id: AccountId("teams-org".into()),
                writes: Arc::clone(&writes),
            }),
        );

        assert!(book.save_directory_person(&xbabel_core::DirectoryPerson {
            id: "nia-org".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Nia Keller".into(),
            email: Some("nia@org.example".into()),
        }));

        assert!(book.entries().is_empty());
        assert!(writes.lock().expect("writes").is_empty());
    }
}
