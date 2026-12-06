use super::*;
use xbabel_core::{
    AddressBookEntry, MailAttachmentMeta, MailMessage, Person, PersonId, PersonMailCache,
    PersonMailIndex, ProviderError, normalize_email, normalize_phone,
};
use xbabel_mail::sync::{MailSyncReport, sync_address_book_sources, sync_mail_sources};

#[derive(Default)]
#[allow(dead_code)]
struct CountingPersonMailCache {
    people: usize,
    messages: usize,
}

impl PersonMailCache for CountingPersonMailCache {
    fn upsert_person(&mut self, _person: &Person) -> Result<(), ProviderError> {
        self.people += 1;
        Ok(())
    }

    fn upsert_mail_message(&mut self, _message: &MailMessage) -> Result<(), ProviderError> {
        self.messages += 1;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonenRow {
    pub person_id: PersonId,
    pub display_name: String,
    /// Every email, or the phones when the **Person** has no email.
    pub emails_or_phones: Vec<String>,
}

/// One **AddressBookSource**'s own fields on the person card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonAddressBookSourceFields {
    pub source_id: String,
    pub source_name: String,
    pub display_name: String,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
}

/// Staged «Neu» form. Confirm writes one **AddressBookSource**. Cancel drops it.
#[derive(Clone)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct NewPersonDraft {
    display_name: String,
    emails: Vec<String>,
    phones: Vec<String>,
    source_id: String,
}

/// One chat path in **Neuer Chat**. A **Conversation** id is set when that 1:1 already exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NeuerChatPath {
    pub account_id: AccountId,
    pub label: String,
    pub conversation_id: Option<String>,
    /// Set when this path is a **DirectoryPerson** and no 1:1 exists yet.
    pub directory_person: Option<xbabel_core::DirectoryPerson>,
}

/// Chat or call from a Calls people hit. SIP stays audio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CallsPeoplePath {
    Chat { account_id: AccountId },
    Audio { account_id: AccountId },
    Video { account_id: AccountId },
    SipAudio { phone: String },
}

/// A button on a Calls people hit. There is no «Hinzufügen» action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CallsPeopleAction {
    pub label: String,
    pub path: CallsPeoplePath,
}

/// One switched-on **AddressBookSource** the Personen surface can write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SwitchedOnAddressBookSource {
    pub id: String,
    pub name: String,
}

/// One line in the Calls people search: a **Person** or a **DirectoryPerson**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CallsPeopleRow {
    Person {
        person_id: PersonId,
        display_name: String,
        paths: Vec<CallsPeopleAction>,
    },
    Directory {
        directory_person: xbabel_core::DirectoryPerson,
        account_label: String,
        paths: Vec<CallsPeopleAction>,
    },
}

/// One line in **Neuer Chat**: a **Person** or a **DirectoryPerson**, chat only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NeuerChatRow {
    Person {
        person_id: PersonId,
        display_name: String,
        paths: Vec<NeuerChatPath>,
    },
    Directory {
        directory_person: xbabel_core::DirectoryPerson,
        account_label: String,
    },
}

/// One line in **Personen**: a merged **Person**, or a **DirectoryPerson** hit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PersonenListEntry {
    Person(PersonenRow),
    Directory {
        directory_person: xbabel_core::DirectoryPerson,
        account_label: String,
        /// «Hinzufügen» when the email is present and is not already a **Person**.
        offers_add: bool,
    },
}

/// One way to reach a **Person** from the person card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PersonPath {
    Chat { account_id: AccountId },
    Audio { account_id: AccountId },
    Video { account_id: AccountId },
    SipAudio { phone: String },
}

/// A path button labeled with the **Account** Hub name or a phone number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonPathButton {
    pub label: String,
    pub path: PersonPath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonSheet {
    pub person_id: Option<PersonId>,
    pub display_name: String,
    pub email: Option<String>,
    pub empty_reason: Option<String>,
    pub messages: Vec<MailMessage>,
    pub selected_message_id: Option<String>,
    pub selected_body: Option<String>,
    pub selected_attachments: Vec<MailAttachmentMeta>,
    pub opened_ids: HashSet<String>,
}

impl HubController {
    pub(crate) fn person_mail_index(&self) -> &PersonMailIndex {
        &self.person_mail_index
    }

    #[allow(dead_code)]
    pub(crate) fn person_mail_index_mut(&mut self) -> &mut PersonMailIndex {
        &mut self.person_mail_index
    }

    /// Attach the provider that records or performs writes for one **AddressBookSource**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_address_book_provider(
        &mut self,
        source_id: &str,
        provider: Box<dyn AddressBookProvider>,
    ) {
        if let Some((_, existing)) = self
            .address_book_providers
            .iter_mut()
            .find(|(id, _)| id == source_id)
        {
            *existing = provider;
            return;
        }
        self.address_book_providers
            .push((source_id.to_string(), provider));
    }

    /// «Neu»: create one entry on a switched-on **AddressBookSource** from a **Person**.
    pub fn create_person_on_address_book_source(
        &mut self,
        person: &Person,
        source_id: &str,
    ) -> bool {
        let emails: Vec<String> = person
            .emails
            .iter()
            .map(|email| normalize_email(email))
            .filter(|email| !email.is_empty())
            .collect();
        if emails.is_empty() {
            return false;
        }
        let Some(source) = self
            .config
            .address_book_sources
            .iter()
            .find(|source| source.id == source_id)
            .cloned()
        else {
            return false;
        };
        let person = Person {
            id: PersonId(format!("person:{}", emails[0])),
            display_name: person.display_name.clone(),
            emails,
            phones: person.phones.clone(),
        };
        let mut book = self.address_book_session();
        let wrote = book.create_person(&person, source_id);
        self.restore_address_book_session(&mut book);
        if !wrote {
            return false;
        }
        self.person_mail_index
            .insert_address_book_entry(AddressBookEntry {
                source_id: source.id,
                display_name: person.display_name,
                emails: person.emails,
                phones: person.phones,
                context: source.context,
            });
        true
    }

    /// Fields each contributing **AddressBookSource** stores for this **Person**.
    pub fn person_address_book_source_fields(
        &self,
        person_id: &PersonId,
    ) -> Vec<PersonAddressBookSourceFields> {
        let Some(person) = self.person_mail_index.person(person_id) else {
            return Vec::new();
        };
        let mut fields: Vec<PersonAddressBookSourceFields> = self
            .person_mail_index
            .address_book_entries()
            .iter()
            .filter(|entry| {
                entry
                    .emails
                    .iter()
                    .any(|email| person.emails.iter().any(|own| own == email))
            })
            .map(|entry| PersonAddressBookSourceFields {
                source_id: entry.source_id.clone(),
                source_name: self
                    .config
                    .address_book_sources
                    .iter()
                    .find(|source| source.id == entry.source_id)
                    .map(|source| source.name.clone())
                    .unwrap_or_else(|| entry.source_id.clone()),
                display_name: entry.display_name.clone(),
                emails: entry.emails.clone(),
                phones: entry.phones.clone(),
            })
            .collect();
        fields.sort_by(|left, right| left.source_id.cmp(&right.source_id));
        fields
    }

    /// Switched-on **AddressBookSource**s. A switched-off source is not offered for a write.
    pub fn switched_on_address_book_sources(&self) -> Vec<SwitchedOnAddressBookSource> {
        self.config
            .address_book_sources
            .iter()
            .filter(|source| source.enabled)
            .map(|source| SwitchedOnAddressBookSource {
                id: source.id.clone(),
                name: source.name.clone(),
            })
            .collect()
    }

    /// Replace one source's entry with the **Person**. Other **AddressBookSource**s are not written.
    pub fn replace_person_on_address_book_source(
        &mut self,
        person_id: &PersonId,
        source_id: &str,
    ) -> bool {
        let Some(person) = self.person_mail_index().person(person_id).cloned() else {
            return false;
        };
        if person.emails.is_empty() {
            return false;
        }
        let Some(source) = self
            .config
            .address_book_sources
            .iter()
            .find(|source| source.id == source_id)
            .cloned()
        else {
            return false;
        };
        let mut book = self.address_book_session();
        let wrote = book.replace_person(person_id, source_id);
        self.restore_address_book_session(&mut book);
        if !wrote {
            return false;
        }
        self.person_mail_index.replace_address_book_entry(
            source_id,
            &person.emails,
            AddressBookEntry {
                source_id: source.id,
                display_name: person.display_name,
                emails: person.emails.clone(),
                phones: person.phones,
                context: source.context,
            },
        );
        true
    }

    /// Remember «Neu» until confirm or cancel. Does not write.
    pub fn stage_new_person(
        &mut self,
        display_name: &str,
        emails: &[String],
        phones: &[String],
        source_id: &str,
    ) {
        self.new_person_draft = Some(NewPersonDraft {
            display_name: display_name.to_string(),
            emails: emails.to_vec(),
            phones: phones.to_vec(),
            source_id: source_id.to_string(),
        });
    }

    /// Drop a staged «Neu» without writing an **AddressBookSource**.
    pub fn cancel_new_person(&mut self) {
        self.new_person_draft = None;
    }

    /// Write the staged «Neu» onto its **AddressBookSource**.
    pub fn confirm_new_person(&mut self) -> bool {
        let Some(draft) = self.new_person_draft.clone() else {
            return false;
        };
        let emails: Vec<String> = draft
            .emails
            .iter()
            .map(|email| normalize_email(email))
            .filter(|email| !email.is_empty())
            .collect();
        if emails.is_empty() {
            return false;
        }
        let person = Person {
            id: PersonId(format!("person:{}", emails[0])),
            display_name: draft.display_name,
            emails,
            phones: draft.phones,
        };
        let wrote = self.create_person_on_address_book_source(&person, &draft.source_id);
        if wrote {
            self.new_person_draft = None;
        }
        wrote
    }

    /// Add an existing **Person** to one switched-on **AddressBookSource** that does not have her.
    pub fn add_person_to_address_book_source(
        &mut self,
        person_id: &PersonId,
        source_id: &str,
    ) -> bool {
        let Some(person) = self.person_mail_index().person(person_id).cloned() else {
            return false;
        };
        if person
            .emails
            .iter()
            .all(|email| normalize_email(email).is_empty())
        {
            return false;
        }
        let already_on_source =
            self.person_mail_index()
                .address_book_entries()
                .iter()
                .any(|entry| {
                    entry.source_id == source_id
                        && entry
                            .emails
                            .iter()
                            .any(|email| person.emails.iter().any(|own| own == email))
                });
        if already_on_source {
            return false;
        }
        let Some(source) = self
            .config
            .address_book_sources
            .iter()
            .find(|source| source.id == source_id)
            .cloned()
        else {
            return false;
        };
        let mut book = self.address_book_session();
        let wrote = book.add_person(person_id, source_id);
        self.restore_address_book_session(&mut book);
        if !wrote {
            return false;
        }
        self.person_mail_index
            .insert_address_book_entry(AddressBookEntry {
                source_id: source.id,
                display_name: person.display_name,
                emails: person.emails,
                phones: person.phones,
                context: source.context,
            });
        true
    }

    fn address_book_session(&mut self) -> super::address_book::AddressBook {
        let mut book =
            super::address_book::AddressBook::holding(self.person_mail_index.people().to_vec());
        for entry in self.person_mail_index.address_book_entries().to_vec() {
            book.remember_entry(entry);
        }
        for source in self.config.address_book_sources.clone() {
            book.remember_source(source);
        }
        for (id, provider) in std::mem::take(&mut self.address_book_providers) {
            book.attach_provider(&id, provider);
        }
        book
    }

    fn restore_address_book_session(&mut self, book: &mut super::address_book::AddressBook) {
        self.address_book_providers = book.take_providers();
    }

    /// Remove one source's entry for an existing **Person**. Other sources are not written.
    pub fn remove_person_from_address_book_source(
        &mut self,
        person_id: &PersonId,
        source_id: &str,
    ) -> bool {
        let Some(person) = self.person_mail_index().person(person_id).cloned() else {
            return false;
        };
        if !self
            .config
            .address_book_sources
            .iter()
            .any(|source| source.id == source_id)
        {
            return false;
        }
        let Some(email) = self
            .person_mail_index()
            .address_book_entries()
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
        let mut book = self.address_book_session();
        let wrote = book.remove_person(person_id, source_id);
        self.restore_address_book_session(&mut book);
        if !wrote {
            return false;
        }
        self.person_mail_index
            .remove_address_book_entry(source_id, &email);
        true
    }

    /// Copy the **Person** onto each switched-on **AddressBookSource** the user selected.
    pub fn reconcile_person_onto_selected_address_book_sources(
        &mut self,
        person_id: &PersonId,
        source_ids: &[String],
    ) -> Result<(), ProviderError> {
        if self.person_mail_index().person(person_id).is_none() {
            return Err(ProviderError::new("Person nicht gefunden"));
        }
        let mut book = self.address_book_session();
        let result = book.reconcile_person(person_id, source_ids);
        let entries = book.entries().to_vec();
        self.restore_address_book_session(&mut book);
        self.person_mail_index.ingest_address_book(entries);
        result
    }

    /// Open **Personen** on the cached **Person** list. Does not sync **AddressBookSource**s.
    pub fn open_personen(&mut self) {
        self.set_section(HubSection::Personen);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn people_search(&self) -> &super::search::PeopleSearch {
        &self.search
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn personen_search_text(&self) -> &str {
        self.search.personen_text()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn personen_search_error(&self) -> Option<&str> {
        self.personen_search_error.as_deref()
    }

    /// Directory hits from the current **Personen** search. A local save leaves them as **DirectoryPerson**s.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn personen_directory_hits(&self) -> &[xbabel_core::DirectoryPerson] {
        &self.personen_directory_hits
    }

    /// Save a **DirectoryPerson** who has an email and is not yet a **Person**.
    /// Stores her name, email, the **Context** of her **Account**, and that **Account**.
    /// Does not write an **AddressBookSource**.
    pub fn save_directory_person(
        &mut self,
        directory_person: &xbabel_core::DirectoryPerson,
    ) -> bool {
        let Some(email) = directory_person.email.as_deref() else {
            return false;
        };
        let normalized = normalize_email(email);
        if normalized.is_empty()
            || self
                .person_mail_index
                .resolve_by_email(&normalized)
                .is_some()
        {
            return false;
        }
        self.prepare_address_book();
        if !self.address_book.save_directory_person(directory_person) {
            return false;
        }
        let context = self.account_context(&directory_person.account_id);
        self.person_mail_index
            .save_local_person(&directory_person.display_name, email, context);
        self.store
            .upsert_local_person(&LocalPersonRecord {
                display_name: directory_person.display_name.clone(),
                email: normalized,
                context,
                account_id: directory_person.account_id.clone(),
            })
            .is_ok()
    }

    pub(crate) fn restore_local_people(&mut self, records: Vec<LocalPersonRecord>) {
        for record in records {
            self.person_mail_index.save_local_person(
                &record.display_name,
                &record.email,
                record.context,
            );
            self.prepare_address_book();
            let _ = self
                .address_book
                .record_used_account(&xbabel_core::DirectoryPerson {
                    id: String::new(),
                    account_id: record.account_id,
                    display_name: record.display_name,
                    email: Some(record.email),
                });
        }
    }

    fn prepare_address_book(&mut self) {
        let people = self.person_mail_index.people().to_vec();
        self.address_book.replace_people(people);
    }

    /// **Account**s recorded on this **Person**. Looking her up does not add one.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn person_kept_accounts(&self, person_id: &PersonId) -> Vec<AccountId> {
        self.address_book.kept_accounts(person_id)
    }

    /// **Neuer Chat** is showing in place of the conversation list.
    pub fn neuer_chat_replaces_conversation_list(&self) -> bool {
        self.neuer_chat_open
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn neuer_chat_text(&self) -> &str {
        self.search.neuer_chat_text()
    }

    /// Restore the conversation list. Writes no **Person** and no **AddressBookSource**.
    pub fn cancel_neuer_chat(&mut self) {
        self.neuer_chat_open = false;
        self.search.set_neuer_chat_text("");
        self.neuer_chat_directory_hits.clear();
    }

    /// **Neuer Chat** stays on Chats and on Calls. Groups and Channels do not gain it.
    pub fn conversation_list_shows_neuer_chat(&self) -> bool {
        matches!(self.section, HubSection::Chats | HubSection::Calls)
    }

    /// Replace the conversation list with **Neuer Chat**. Does not write a **Person**.
    /// Groups and Channels do not open it. The button is painted only on Chats and Calls.
    pub fn begin_neuer_chat(&mut self) {
        if matches!(self.section, HubSection::Groups | HubSection::Channels) {
            return;
        }
        self.neuer_chat_open = true;
        self.person_sheet = None;
    }

    /// Calls people search text. It is not the **Personen** text and not the **Neuer Chat** text.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn calls_people_search_text(&self) -> &str {
        self.search.shared_text()
    }

    /// Search **Person**s and **DirectoryPerson**s for the idle Calls panel and the in-call cockpit.
    /// Does not write a **Person** or an **AddressBookSource**. The same text searches once.
    pub fn set_calls_people_search_text(&mut self, text: &str) -> Option<String> {
        let before = self.search.shared_text().to_string();
        let query = self.search.set_shared_text(text);
        if self.search.shared_text() == before {
            return None;
        }
        self.directory_dropdown_open = true;
        self.refresh_calls_people_directory();
        query
    }

    /// Focus keeps the shared text and does not search again.
    pub fn focus_shared(&mut self) {
        self.search.focus_shared();
    }

    fn refresh_calls_people_directory(&mut self) {
        let trimmed = self.search.shared_text().trim().to_string();
        if trimmed.is_empty() {
            self.calls_people_directory_hits.clear();
            return;
        }
        let account_ids: Vec<AccountId> = self
            .chat_providers
            .iter()
            .map(|provider| provider.account_id().clone())
            .filter(|account_id| {
                !self.chat_account_disabled(account_id)
                    && self
                        .context_filter
                        .matches(self.account_context(account_id))
            })
            .collect();
        let mut hits = Vec::new();
        for account_id in account_ids {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            else {
                continue;
            };
            if let Ok(people) = provider.search_directory_people(&trimmed) {
                hits.extend(people);
            }
        }
        self.calls_people_directory_hits = hits;
    }

    /// **Person**s and **DirectoryPerson**s for Calls in the active **Context**.
    pub fn calls_people_rows(&self) -> Vec<CallsPeopleRow> {
        let needle = self.search.shared_text().trim().to_lowercase();
        let persons: Vec<PersonenRow> = self
            .personen_list()
            .into_iter()
            .filter(|person| {
                needle.is_empty() || self.person_matches_personen_search(&person.person_id, &needle)
            })
            .collect();
        let visible_emails: HashSet<String> = persons
            .iter()
            .filter_map(|row| self.person_mail_index.person(&row.person_id))
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        let mut rows: Vec<CallsPeopleRow> = persons
            .into_iter()
            .map(|person| CallsPeopleRow::Person {
                paths: self.calls_people_paths_for_person(&person.person_id),
                person_id: person.person_id,
                display_name: person.display_name,
            })
            .collect();
        if needle.is_empty() {
            return rows;
        }
        for hit in &self.calls_people_directory_hits {
            if !self
                .context_filter
                .matches(self.account_context(&hit.account_id))
            {
                continue;
            }
            if hit
                .email
                .as_deref()
                .is_some_and(|email| visible_emails.contains(&normalize_email(email)))
            {
                continue;
            }
            let account_label = self.account_display_name(&hit.account_id);
            rows.push(CallsPeopleRow::Directory {
                paths: self.calls_people_paths_for_directory(hit),
                directory_person: hit.clone(),
                account_label,
            });
        }
        rows
    }

    fn calls_people_paths_for_person(&self, person_id: &PersonId) -> Vec<CallsPeopleAction> {
        let Some(person) = self.person_mail_index.person(person_id) else {
            return Vec::new();
        };
        let emails: HashSet<String> = person.emails.iter().cloned().collect();
        let mut chats: Vec<&ConversationSummary> = self
            .cached_conversations
            .iter()
            .filter(|chat| {
                chat.kind == ConversationKind::Direct
                    && self.context_filter.matches(chat.context)
                    && chat
                        .direct_participant_email
                        .as_ref()
                        .is_some_and(|email| emails.contains(&normalize_email(email)))
            })
            .collect();
        chats.sort_by(|left, right| {
            self.account_display_name(&left.account_id)
                .cmp(&self.account_display_name(&right.account_id))
                .then_with(|| left.account_id.0.cmp(&right.account_id.0))
                .then_with(|| left.id.cmp(&right.id))
        });
        let mut paths = Vec::new();
        let mut reached = HashSet::new();
        for chat in chats {
            reached.insert(chat.account_id.clone());
            paths.extend(self.calls_people_account_actions(&chat.account_id));
        }
        if !self.search.shared_text().trim().is_empty() {
            for hit in &self.calls_people_directory_hits {
                let Some(email) = hit.email.as_deref() else {
                    continue;
                };
                if !emails.contains(&normalize_email(email))
                    || !self
                        .context_filter
                        .matches(self.account_context(&hit.account_id))
                    || !reached.insert(hit.account_id.clone())
                {
                    continue;
                }
                paths.extend(self.calls_people_account_actions(&hit.account_id));
            }
        }
        if self.sip_audio_in_context() {
            for phone in &person.phones {
                paths.push(CallsPeopleAction {
                    label: phone.clone(),
                    path: CallsPeoplePath::SipAudio {
                        phone: phone.clone(),
                    },
                });
            }
        }
        paths
    }

    fn calls_people_paths_for_directory(
        &self,
        hit: &xbabel_core::DirectoryPerson,
    ) -> Vec<CallsPeopleAction> {
        self.calls_people_account_actions(&hit.account_id)
    }

    fn calls_people_account_actions(&self, account_id: &AccountId) -> Vec<CallsPeopleAction> {
        let label = self.account_display_name(account_id);
        let mut paths = vec![CallsPeopleAction {
            label: label.clone(),
            path: CallsPeoplePath::Chat {
                account_id: account_id.clone(),
            },
        }];
        if self.account_offers_person_audio(account_id) {
            paths.push(CallsPeopleAction {
                label: self.chats_place_call_label().to_string(),
                path: CallsPeoplePath::Audio {
                    account_id: account_id.clone(),
                },
            });
        }
        if self.account_offers_person_video(account_id) {
            paths.push(CallsPeopleAction {
                label: self.calls_video_label().to_string(),
                path: CallsPeoplePath::Video {
                    account_id: account_id.clone(),
                },
            });
        }
        paths
    }

    /// One path runs from the row. Chat plus audio plus video does nothing until a button.
    pub fn choose_calls_people_row(&mut self, index: usize) -> Result<(), ProviderError> {
        let paths_len = match self.calls_people_rows().get(index) {
            Some(CallsPeopleRow::Person { paths, .. }) => paths.len(),
            Some(CallsPeopleRow::Directory { paths, .. }) => paths.len(),
            None => return Err(ProviderError::new("Kein Calls-Treffer")),
        };
        if paths_len != 1 {
            return Ok(());
        }
        self.choose_calls_people_path(index, 0)
    }

    /// Run one chat or call path. Does not open the person card and does not add a **Person**.
    pub fn choose_calls_people_path(
        &mut self,
        row_index: usize,
        path_index: usize,
    ) -> Result<(), ProviderError> {
        let row = self
            .calls_people_rows()
            .get(row_index)
            .cloned()
            .ok_or_else(|| ProviderError::new("Kein Calls-Treffer"))?;
        match row {
            CallsPeopleRow::Person {
                person_id, paths, ..
            } => {
                let action = paths
                    .get(path_index)
                    .cloned()
                    .ok_or_else(|| ProviderError::new("Kein Calls-Pfad"))?;
                self.run_calls_person_path(&person_id, &action.path)
            }
            CallsPeopleRow::Directory {
                directory_person,
                paths,
                ..
            } => {
                let action = paths
                    .get(path_index)
                    .cloned()
                    .ok_or_else(|| ProviderError::new("Kein Calls-Pfad"))?;
                self.run_calls_directory_path(&directory_person, &action.path)
            }
        }
    }

    fn run_calls_person_path(
        &mut self,
        person_id: &PersonId,
        path: &CallsPeoplePath,
    ) -> Result<(), ProviderError> {
        match path {
            CallsPeoplePath::Chat { account_id } => {
                if let Some(conversation_id) =
                    self.direct_conversation_for_person(person_id, account_id)
                {
                    self.open_conversation(&conversation_id)?;
                    self.person_sheet = None;
                    self.directory_dropdown_open = false;
                    self.set_section(HubSection::Chats);
                    return Ok(());
                }
                let Some(directory_person) = self.directory_person_for_calls(person_id, account_id)
                else {
                    return Err(ProviderError::new("Keine 1:1 Conversation"));
                };
                self.record_directory_account_on_existing_person(&directory_person);
                self.open_directory_person(&directory_person)?;
                self.person_sheet = None;
                self.directory_dropdown_open = false;
                self.set_section(HubSection::Chats);
                Ok(())
            }
            CallsPeoplePath::Audio { account_id } => self.place_calls_person_media(
                person_id,
                account_id,
                xbabel_core::CallStartMedia::Audio,
            ),
            CallsPeoplePath::Video { account_id } => self.place_calls_person_media(
                person_id,
                account_id,
                xbabel_core::CallStartMedia::Video,
            ),
            CallsPeoplePath::SipAudio { phone } => {
                let preferred = match self.context_filter {
                    ContextFilter::Personal => ContextKind::Personal,
                    ContextFilter::Work | ContextFilter::All => ContextKind::Work,
                };
                self.dial_person_phone(person_id, phone, preferred)?;
                self.person_sheet = None;
                self.directory_dropdown_open = false;
                self.set_section(HubSection::Calls);
                Ok(())
            }
        }
    }

    fn place_calls_person_media(
        &mut self,
        person_id: &PersonId,
        account_id: &AccountId,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        if let Some(conversation_id) = self.direct_conversation_for_person(person_id, account_id) {
            self.place_call_with_media(&conversation_id, media)?;
            self.person_sheet = None;
            self.directory_dropdown_open = false;
            self.set_section(HubSection::Calls);
            return Ok(());
        }
        let Some(directory_person) = self.directory_person_for_calls(person_id, account_id) else {
            return Err(ProviderError::new("Keine 1:1 Conversation"));
        };
        self.record_directory_account_on_existing_person(&directory_person);
        self.call_directory_person(&directory_person, media)?;
        self.person_sheet = None;
        self.directory_dropdown_open = false;
        self.set_section(HubSection::Calls);
        Ok(())
    }

    fn direct_conversation_for_person(
        &self,
        person_id: &PersonId,
        account_id: &AccountId,
    ) -> Option<String> {
        let person = self.person_mail_index.person(person_id)?;
        let emails: HashSet<String> = person.emails.iter().cloned().collect();
        self.cached_conversations
            .iter()
            .find(|chat| {
                &chat.account_id == account_id
                    && chat.kind == ConversationKind::Direct
                    && self.context_filter.matches(chat.context)
                    && chat
                        .direct_participant_email
                        .as_ref()
                        .is_some_and(|email| emails.contains(&normalize_email(email)))
            })
            .map(|chat| chat.id.clone())
    }

    fn run_calls_directory_path(
        &mut self,
        directory_person: &xbabel_core::DirectoryPerson,
        path: &CallsPeoplePath,
    ) -> Result<(), ProviderError> {
        match path {
            CallsPeoplePath::Chat { .. } => {
                let (conversation, _) = self.open_directory_person(directory_person)?;
                self.person_sheet = None;
                self.directory_dropdown_open = false;
                if self.active_call_conversation_id.as_deref() == Some(conversation.id.as_str()) {
                    self.set_section(HubSection::Calls);
                    self.expand_call_chat();
                } else {
                    self.set_section(HubSection::Chats);
                }
                Ok(())
            }
            CallsPeoplePath::Audio { .. } => {
                self.call_directory_person(directory_person, xbabel_core::CallStartMedia::Audio)?;
                self.person_sheet = None;
                self.set_section(HubSection::Calls);
                Ok(())
            }
            CallsPeoplePath::Video { .. } => {
                self.call_directory_person(directory_person, xbabel_core::CallStartMedia::Video)?;
                self.person_sheet = None;
                self.set_section(HubSection::Calls);
                Ok(())
            }
            CallsPeoplePath::SipAudio { .. } => {
                Err(ProviderError::new("SIP ist kein DirectoryPerson"))
            }
        }
    }

    /// Keep the **Neuer Chat** text. Does not write **Personen** or Calls, and does not create a **Person**.
    pub fn set_neuer_chat_text(&mut self, text: &str) {
        let before = self.search.neuer_chat_text().to_string();
        self.search.set_neuer_chat_text(text);
        if self.search.neuer_chat_text() != before {
            self.refresh_neuer_chat_directory();
        }
    }

    fn refresh_neuer_chat_directory(&mut self) {
        let trimmed = self.search.neuer_chat_text().trim().to_string();
        if trimmed.is_empty() {
            self.neuer_chat_directory_hits.clear();
            return;
        }
        let account_ids: Vec<AccountId> = self
            .chat_providers
            .iter()
            .map(|provider| provider.account_id().clone())
            .filter(|account_id| {
                !self.chat_account_disabled(account_id)
                    && self
                        .context_filter
                        .matches(self.account_context(account_id))
            })
            .collect();
        let mut hits = Vec::new();
        for account_id in account_ids {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            else {
                continue;
            };
            if let Ok(people) = provider.search_directory_people(&trimmed) {
                hits.extend(people);
            }
        }
        self.neuer_chat_directory_hits = hits;
    }

    /// **Person**s and **DirectoryPerson**s for **Neuer Chat** in the active **Context**.
    pub fn neuer_chat_rows(&self) -> Vec<NeuerChatRow> {
        let needle = self.search.neuer_chat_text().trim().to_lowercase();
        let persons: Vec<PersonenRow> = self
            .personen_list()
            .into_iter()
            .filter(|person| {
                needle.is_empty() || self.person_matches_personen_search(&person.person_id, &needle)
            })
            .collect();
        let visible_emails: HashSet<String> = persons
            .iter()
            .filter_map(|row| self.person_mail_index.person(&row.person_id))
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        let mut rows: Vec<NeuerChatRow> = persons
            .into_iter()
            .map(|person| NeuerChatRow::Person {
                paths: self.neuer_chat_paths_for_person(&person.person_id),
                person_id: person.person_id,
                display_name: person.display_name,
            })
            .collect();
        if needle.is_empty() {
            return rows;
        }
        for hit in &self.neuer_chat_directory_hits {
            if !self
                .context_filter
                .matches(self.account_context(&hit.account_id))
            {
                continue;
            }
            if hit
                .email
                .as_deref()
                .is_some_and(|email| visible_emails.contains(&normalize_email(email)))
            {
                continue;
            }
            rows.push(NeuerChatRow::Directory {
                directory_person: hit.clone(),
                account_label: self.account_display_name(&hit.account_id),
            });
        }
        rows
    }

    fn neuer_chat_paths_for_person(&self, person_id: &PersonId) -> Vec<NeuerChatPath> {
        let Some(person) = self.person_mail_index.person(person_id) else {
            return Vec::new();
        };
        let emails: HashSet<String> = person.emails.iter().cloned().collect();
        let mut chats: Vec<&ConversationSummary> = self
            .cached_conversations
            .iter()
            .filter(|chat| {
                chat.kind == ConversationKind::Direct
                    && self.context_filter.matches(chat.context)
                    && chat
                        .direct_participant_email
                        .as_ref()
                        .is_some_and(|email| emails.contains(&normalize_email(email)))
            })
            .collect();
        chats.sort_by(|left, right| {
            self.account_display_name(&left.account_id)
                .cmp(&self.account_display_name(&right.account_id))
                .then_with(|| left.account_id.0.cmp(&right.account_id.0))
                .then_with(|| left.id.cmp(&right.id))
        });
        let mut paths = Vec::new();
        let mut reached = HashSet::new();
        for chat in chats {
            reached.insert(chat.account_id.clone());
            paths.push(NeuerChatPath {
                label: self.account_display_name(&chat.account_id),
                account_id: chat.account_id.clone(),
                conversation_id: Some(chat.id.clone()),
                directory_person: None,
            });
        }
        if self.search.neuer_chat_text().trim().is_empty() {
            return paths;
        }
        for hit in &self.neuer_chat_directory_hits {
            let Some(email) = hit.email.as_deref() else {
                continue;
            };
            if !emails.contains(&normalize_email(email))
                || !self
                    .context_filter
                    .matches(self.account_context(&hit.account_id))
                || !reached.insert(hit.account_id.clone())
            {
                continue;
            }
            paths.push(NeuerChatPath {
                label: self.account_display_name(&hit.account_id),
                account_id: hit.account_id.clone(),
                conversation_id: None,
                directory_person: Some(hit.clone()),
            });
        }
        paths
    }

    /// Open the chosen chat path and end **Neuer Chat**.
    pub fn choose_neuer_chat_path(
        &mut self,
        row: usize,
        path_index: usize,
    ) -> Result<(), ProviderError> {
        let path = {
            let rows = self.neuer_chat_rows();
            match rows.get(row) {
                Some(NeuerChatRow::Person { paths, .. }) => paths.get(path_index).cloned(),
                Some(NeuerChatRow::Directory { .. }) | None => None,
            }
        };
        let Some(path) = path else {
            return Err(ProviderError::new("Kein Chat-Pfad"));
        };
        self.open_neuer_chat_path(&path)
    }

    /// One chat path opens that 1:1 and ends **Neuer Chat**. Several paths do nothing.
    pub fn choose_neuer_chat_row(&mut self, index: usize) -> Result<(), ProviderError> {
        let Some(row) = self.neuer_chat_rows().get(index).cloned() else {
            return Err(ProviderError::new("Kein Neuer-Chat-Treffer"));
        };
        match row {
            NeuerChatRow::Person { paths, .. } if paths.len() == 1 => {
                let path = paths[0].clone();
                self.open_neuer_chat_path(&path)
            }
            NeuerChatRow::Person { .. } => Ok(()),
            NeuerChatRow::Directory {
                directory_person, ..
            } => {
                self.open_directory_person(&directory_person)?;
                self.neuer_chat_open = false;
                self.set_section(HubSection::Chats);
                Ok(())
            }
        }
    }

    fn open_neuer_chat_path(&mut self, path: &NeuerChatPath) -> Result<(), ProviderError> {
        if let Some(conversation_id) = path.conversation_id.as_deref() {
            self.open_account_conversation(&path.account_id, conversation_id)?;
        } else if let Some(directory_person) = path.directory_person.clone() {
            self.open_directory_person(&directory_person)?;
        } else {
            return Err(ProviderError::new("Keine 1:1 Conversation"));
        }
        self.neuer_chat_open = false;
        self.set_section(HubSection::Chats);
        Ok(())
    }

    /// Keep the **Personen** search text. Does not write the Chats or Calls search.
    pub fn set_personen_search_text(&mut self, text: &str) {
        let before = self.search.personen_text().to_string();
        self.search.set_personen_text(text);
        if self.search.personen_text() != before {
            self.refresh_personen_directory();
        }
    }

    fn refresh_personen_directory(&mut self) {
        let trimmed = self.search.personen_text().trim().to_string();
        if trimmed.is_empty() {
            self.personen_directory_hits.clear();
            self.personen_search_error = None;
            self.search.store_personen(Vec::new(), None);
            return;
        }
        let account_ids: Vec<AccountId> = self
            .chat_providers
            .iter()
            .map(|provider| provider.account_id().clone())
            .filter(|account_id| {
                !self.chat_account_disabled(account_id)
                    && self
                        .context_filter
                        .matches(self.account_context(account_id))
            })
            .collect();
        let mut hits = Vec::new();
        let mut first_error: Option<String> = None;
        for account_id in account_ids {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            else {
                continue;
            };
            match provider.search_directory_people(&trimmed) {
                Ok(people) => hits.extend(people),
                Err(err) if err.is_gated() => {}
                Err(err) => {
                    if first_error.is_none() {
                        first_error = Some(err.message);
                    }
                }
            }
        }
        self.search
            .store_personen(hits.clone(), first_error.clone());
        self.personen_directory_hits = hits;
        self.personen_search_error = first_error;
    }

    fn person_matches_personen_search(&self, person_id: &PersonId, needle: &str) -> bool {
        let Some(person) = self.person_mail_index.person(person_id) else {
            return false;
        };
        person.display_name.to_lowercase().contains(needle)
            || person
                .emails
                .iter()
                .any(|email| email.to_lowercase().contains(needle))
            || person
                .phones
                .iter()
                .any(|phone| phone.to_lowercase().contains(needle))
    }

    /// **Personen** rows for the current search text.
    pub fn personen_search_rows(&self) -> Vec<PersonenListEntry> {
        let needle = self.search.personen_text().trim().to_lowercase();
        let persons: Vec<PersonenRow> = self
            .personen_list()
            .into_iter()
            .filter(|person| {
                needle.is_empty() || self.person_matches_personen_search(&person.person_id, &needle)
            })
            .collect();
        let visible_emails: HashSet<String> = persons
            .iter()
            .filter_map(|row| self.person_mail_index.person(&row.person_id))
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        let mut rows: Vec<PersonenListEntry> =
            persons.into_iter().map(PersonenListEntry::Person).collect();
        if needle.is_empty() {
            return rows;
        }
        for hit in &self.personen_directory_hits {
            if !self
                .context_filter
                .matches(self.account_context(&hit.account_id))
            {
                continue;
            }
            if hit
                .email
                .as_deref()
                .is_some_and(|email| visible_emails.contains(&normalize_email(email)))
            {
                continue;
            }
            let email_is_new = hit.email.as_deref().is_some_and(|email| {
                let normalized = normalize_email(email);
                !normalized.is_empty()
                    && self
                        .person_mail_index
                        .resolve_by_email(&normalized)
                        .is_none()
            });
            rows.push(PersonenListEntry::Directory {
                directory_person: hit.clone(),
                account_label: self.account_display_name(&hit.account_id),
                offers_add: email_is_new,
            });
        }
        rows
    }

    /// Cached **Person**s of the active **Context**, sorted by display name then email.
    pub fn personen_list(&self) -> Vec<PersonenRow> {
        let mut people: Vec<&Person> = self
            .person_mail_index
            .people()
            .iter()
            .filter(|person| self.person_in_active_context(person))
            .collect();
        people.sort_by(|left, right| {
            left.display_name.cmp(&right.display_name).then_with(|| {
                left.emails
                    .first()
                    .map(String::as_str)
                    .unwrap_or("")
                    .cmp(right.emails.first().map(String::as_str).unwrap_or(""))
            })
        });
        people
            .into_iter()
            .map(|person| PersonenRow {
                person_id: person.id.clone(),
                display_name: person.display_name.clone(),
                emails_or_phones: if person.emails.is_empty() {
                    person.phones.clone()
                } else {
                    person.emails.clone()
                },
            })
            .collect()
    }

    fn person_in_active_context(&self, person: &Person) -> bool {
        self.person_mail_index
            .in_context(&person.id, self.context_filter)
            || self
                .address_book
                .kept_accounts(&person.id)
                .iter()
                .any(|account_id| {
                    self.context_filter
                        .matches(self.account_context(account_id))
                })
    }

    pub(crate) fn record_directory_account_on_existing_person(
        &mut self,
        directory_person: &xbabel_core::DirectoryPerson,
    ) {
        let Some(email) = directory_person.email.as_deref() else {
            return;
        };
        let normalized = normalize_email(email);
        self.prepare_address_book();
        if !self.address_book.record_used_account(directory_person) {
            return;
        }
        let Ok(saved) = self.store.list_local_people() else {
            return;
        };
        let Some(saved_person) = saved.iter().find(|row| row.email == normalized) else {
            return;
        };
        let _ = self.store.upsert_local_person(&LocalPersonRecord {
            display_name: saved_person.display_name.clone(),
            email: normalized,
            context: saved_person.context,
            account_id: directory_person.account_id.clone(),
        });
    }

    /// Chat on a **DirectoryPerson** row. Records the **Account** when she is already a **Person**.
    pub fn open_personen_directory_chat(
        &mut self,
        directory_person: &xbabel_core::DirectoryPerson,
    ) -> Result<(), ProviderError> {
        self.record_directory_account_on_existing_person(directory_person);
        self.open_directory_person(directory_person)?;
        self.set_section(HubSection::Chats);
        Ok(())
    }

    /// Call on a **DirectoryPerson** row. Records the **Account** when she is already a **Person**.
    pub fn call_personen_directory_person(
        &mut self,
        directory_person: &xbabel_core::DirectoryPerson,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        self.record_directory_account_on_existing_person(directory_person);
        self.call_directory_person(directory_person, media)
    }

    /// Stay in **Personen** and open that **Person**'s existing **MailMessage** card.
    pub fn choose_personen_row(&mut self, person_id: &PersonId, now_epoch_secs: i64) {
        let Some(person) = self.person_mail_index.person(person_id).cloned() else {
            return;
        };
        let messages =
            self.person_mail_index
                .history_for(person_id, self.context_filter, now_epoch_secs);
        let email = person.emails.first().cloned();
        self.person_sheet = Some(PersonSheet {
            person_id: Some(person.id),
            display_name: person.display_name,
            email: email.clone(),
            empty_reason: if email.is_none() {
                Some(self.person_missing_mail_identity().into())
            } else {
                None
            },
            messages,
            selected_message_id: None,
            selected_body: None,
            selected_attachments: Vec::new(),
            opened_ids: HashSet::new(),
        });
    }

    pub fn person_sheet(&self) -> Option<&PersonSheet> {
        self.person_sheet.as_ref()
    }

    pub fn close_person_sheet(&mut self) {
        self.person_sheet = None;
    }

    /// Path buttons for the open person card. The same list from **Personen**,
    /// a 1:1 **Conversation**, a **Call**, and a **MeetingStage** **Participant**.
    pub fn person_path_buttons(&self) -> Vec<PersonPathButton> {
        let Some(person_id) = self
            .person_sheet
            .as_ref()
            .and_then(|sheet| sheet.person_id.as_ref())
        else {
            return Vec::new();
        };
        let Some(person) = self.person_mail_index.person(person_id) else {
            return Vec::new();
        };
        let emails: HashSet<String> = person.emails.iter().cloned().collect();
        let mut chats: Vec<&ConversationSummary> = self
            .cached_conversations
            .iter()
            .filter(|chat| {
                chat.kind == ConversationKind::Direct
                    && self.context_filter.matches(chat.context)
                    && chat
                        .direct_participant_email
                        .as_ref()
                        .is_some_and(|email| emails.contains(&normalize_email(email)))
            })
            .collect();
        chats.sort_by(|left, right| {
            self.account_display_name(&left.account_id)
                .cmp(&self.account_display_name(&right.account_id))
                .then_with(|| left.account_id.0.cmp(&right.account_id.0))
                .then_with(|| left.id.cmp(&right.id))
        });
        let mut buttons = Vec::new();
        for chat in chats {
            let label = self.account_display_name(&chat.account_id);
            buttons.push(PersonPathButton {
                label: label.clone(),
                path: PersonPath::Chat {
                    account_id: chat.account_id.clone(),
                },
            });
            if self.account_offers_person_audio(&chat.account_id) {
                buttons.push(PersonPathButton {
                    label: label.clone(),
                    path: PersonPath::Audio {
                        account_id: chat.account_id.clone(),
                    },
                });
            }
            if self.account_offers_person_video(&chat.account_id) {
                buttons.push(PersonPathButton {
                    label,
                    path: PersonPath::Video {
                        account_id: chat.account_id.clone(),
                    },
                });
            }
        }
        let mut reached_accounts: HashSet<AccountId> = buttons
            .iter()
            .filter_map(|button| match &button.path {
                PersonPath::Chat { account_id }
                | PersonPath::Audio { account_id }
                | PersonPath::Video { account_id } => Some(account_id.clone()),
                PersonPath::SipAudio { .. } => None,
            })
            .collect();
        for hit in &self.personen_directory_hits {
            let Some(email) = hit.email.as_deref() else {
                continue;
            };
            if !emails.contains(&normalize_email(email))
                || !self
                    .context_filter
                    .matches(self.account_context(&hit.account_id))
                || !reached_accounts.insert(hit.account_id.clone())
            {
                continue;
            }
            let label = self.account_display_name(&hit.account_id);
            buttons.push(PersonPathButton {
                label: label.clone(),
                path: PersonPath::Chat {
                    account_id: hit.account_id.clone(),
                },
            });
            if self.account_offers_person_audio(&hit.account_id) {
                buttons.push(PersonPathButton {
                    label: label.clone(),
                    path: PersonPath::Audio {
                        account_id: hit.account_id.clone(),
                    },
                });
            }
            if self.account_offers_person_video(&hit.account_id) {
                buttons.push(PersonPathButton {
                    label,
                    path: PersonPath::Video {
                        account_id: hit.account_id.clone(),
                    },
                });
            }
        }
        if self.sip_audio_in_context() {
            for phone in &person.phones {
                buttons.push(PersonPathButton {
                    label: phone.clone(),
                    path: PersonPath::SipAudio {
                        phone: phone.clone(),
                    },
                });
            }
        }
        buttons
    }

    fn sip_audio_in_context(&self) -> bool {
        self.config
            .sip_endpoints
            .iter()
            .any(|endpoint| endpoint.enabled && self.context_filter.matches(endpoint.context))
    }

    fn account_offers_person_video(&self, account_id: &AccountId) -> bool {
        self.person_path_offers_video(account_id)
    }

    fn account_offers_person_audio(&self, account_id: &AccountId) -> bool {
        self.person_path_offers_audio(account_id)
    }

    /// Open the person card for the other **Participant** of a 1:1 **Conversation**.
    pub fn open_person_sheet_from_conversation(
        &mut self,
        conversation_id: &str,
        now_epoch_secs: i64,
    ) {
        let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id && chat.kind == ConversationKind::Direct)
            .cloned()
        else {
            return;
        };
        self.open_person_sheet_for_participant(
            &chat.title,
            chat.direct_participant_email.as_deref(),
            now_epoch_secs,
        );
    }

    /// Open the person card for the **Participant** of the active **Call**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open_person_sheet_from_call(&mut self, now_epoch_secs: i64) {
        if self.call_banner.is_none() {
            return;
        }
        let Some(conversation_id) = self.active_call_conversation_id.clone() else {
            return;
        };
        self.open_person_sheet_from_conversation(&conversation_id, now_epoch_secs);
    }

    /// Open the person card for a **MeetingStage** **Participant**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open_person_sheet_from_meeting_participant(
        &mut self,
        participant: &xbabel_core::Participant,
        now_epoch_secs: i64,
    ) {
        if self.active_stage.is_none() {
            return;
        }
        self.open_person_sheet_for_participant(
            &participant.display_name,
            participant.email.as_deref(),
            now_epoch_secs,
        );
    }

    /// Focus the existing 1:1 on this **Account**, or open the directory 1:1 when she is already a **Person**.
    pub fn open_person_chat_path(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        if let Some(conversation_id) = self.direct_for_open_person(account_id) {
            self.open_conversation(&conversation_id)?;
            self.set_section(HubSection::Chats);
            return Ok(());
        }
        let Some(directory_person) = self.directory_person_for_open_card(account_id) else {
            return Err(ProviderError::new("Keine 1:1 Conversation"));
        };
        self.record_directory_account_on_existing_person(&directory_person);
        self.open_directory_person(&directory_person)?;
        self.set_section(HubSection::Chats);
        Ok(())
    }

    fn directory_person_for_open_card(
        &self,
        account_id: &AccountId,
    ) -> Option<xbabel_core::DirectoryPerson> {
        let person_id = self.person_sheet.as_ref()?.person_id.as_ref()?;
        self.directory_person_matching(&self.personen_directory_hits, person_id, account_id)
    }

    fn directory_person_for_calls(
        &self,
        person_id: &PersonId,
        account_id: &AccountId,
    ) -> Option<xbabel_core::DirectoryPerson> {
        self.directory_person_matching(&self.calls_people_directory_hits, person_id, account_id)
    }

    fn directory_person_matching(
        &self,
        hits: &[xbabel_core::DirectoryPerson],
        person_id: &PersonId,
        account_id: &AccountId,
    ) -> Option<xbabel_core::DirectoryPerson> {
        let person = self.person_mail_index.person(person_id)?;
        hits.iter()
            .find(|hit| {
                &hit.account_id == account_id
                    && hit.email.as_deref().is_some_and(|email| {
                        person
                            .emails
                            .iter()
                            .any(|own| own == &normalize_email(email))
                    })
            })
            .cloned()
    }

    /// Place the **Call** for this **Account** and switch to Calls. A headless provider dials; no browser.
    pub fn place_person_call_path(
        &mut self,
        account_id: &AccountId,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        if let Some(conversation_id) = self.direct_for_open_person(account_id) {
            self.place_call_with_media(&conversation_id, media)?;
            self.set_section(HubSection::Calls);
            return Ok(());
        }
        let Some(directory_person) = self.directory_person_for_open_card(account_id) else {
            return Err(ProviderError::new("Keine 1:1 Conversation"));
        };
        self.record_directory_account_on_existing_person(&directory_person);
        self.call_directory_person(&directory_person, media)?;
        self.set_section(HubSection::Calls);
        Ok(())
    }

    fn place_person_phone_call(&mut self, phone: &str) -> Result<(), ProviderError> {
        let person_id = self
            .person_sheet
            .as_ref()
            .and_then(|sheet| sheet.person_id.clone())
            .ok_or_else(|| ProviderError::new("keine Person-Sheet offen"))?;
        let preferred = match self.context_filter {
            ContextFilter::Personal => ContextKind::Personal,
            ContextFilter::Work | ContextFilter::All => ContextKind::Work,
        };
        self.dial_person_phone(&person_id, phone, preferred)?;
        self.set_section(HubSection::Calls);
        Ok(())
    }

    /// Run the path button at `index` on the open person card.
    pub fn activate_person_path(&mut self, index: usize) -> Result<(), ProviderError> {
        let path = self
            .person_path_buttons()
            .get(index)
            .map(|button| button.path.clone())
            .ok_or_else(|| ProviderError::new("Kein Pfad"))?;
        match path {
            PersonPath::Chat { account_id } => self.open_person_chat_path(&account_id),
            PersonPath::Audio { account_id } => {
                self.place_person_call_path(&account_id, xbabel_core::CallStartMedia::Audio)
            }
            PersonPath::Video { account_id } => {
                self.place_person_call_path(&account_id, xbabel_core::CallStartMedia::Video)
            }
            PersonPath::SipAudio { phone } => self.place_person_phone_call(&phone),
        }
    }

    fn direct_for_open_person(&self, account_id: &AccountId) -> Option<String> {
        let person_id = self.person_sheet.as_ref()?.person_id.as_ref()?;
        let person = self.person_mail_index.person(person_id)?;
        let emails: HashSet<String> = person.emails.iter().cloned().collect();
        self.cached_conversations
            .iter()
            .find(|chat| {
                &chat.account_id == account_id
                    && chat.kind == ConversationKind::Direct
                    && self.context_filter.matches(chat.context)
                    && chat
                        .direct_participant_email
                        .as_ref()
                        .is_some_and(|email| emails.contains(&normalize_email(email)))
            })
            .map(|chat| chat.id.clone())
    }

    /// Open the person sheet from a 1:1 / call / meeting participant.
    pub fn person_missing_subject(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "(ohne Betreff)",
            InterfaceLanguage::English => "(no subject)",
        }
    }

    /// Sheet title. **Person** stays the shared product name.
    pub fn person_sheet_title(&self, display_name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => {
                format!("Person · {display_name}")
            }
        }
    }

    pub fn person_close(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Schliessen",
            InterfaceLanguage::English => "Close",
        }
    }

    pub fn person_missing_mail_identity(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "keine Mail-Identität",
            InterfaceLanguage::English => "No mail identity",
        }
    }

    pub fn open_person_sheet_for_participant(
        &mut self,
        display_name: &str,
        email: Option<&str>,
        now_epoch_secs: i64,
    ) {
        match email.map(normalize_email).filter(|e| !e.is_empty()) {
            Some(email) => {
                let person_id =
                    if let Some(existing) = self.person_mail_index.resolve_by_email(&email) {
                        existing.id.clone()
                    } else {
                        self.person_mail_index
                            .ensure_person_for_email(display_name, &email)
                    };
                let messages = self.person_mail_index.history_for(
                    &person_id,
                    self.context_filter,
                    now_epoch_secs,
                );
                self.person_sheet = Some(PersonSheet {
                    person_id: Some(person_id),
                    display_name: display_name.to_string(),
                    email: Some(email),
                    empty_reason: None,
                    messages,
                    selected_message_id: None,
                    selected_body: None,
                    selected_attachments: Vec::new(),
                    opened_ids: HashSet::new(),
                });
            }
            None => {
                self.person_sheet = Some(PersonSheet {
                    person_id: None,
                    display_name: display_name.to_string(),
                    email: None,
                    empty_reason: Some(self.person_missing_mail_identity().into()),
                    messages: Vec::new(),
                    selected_message_id: None,
                    selected_body: None,
                    selected_attachments: Vec::new(),
                    opened_ids: HashSet::new(),
                });
            }
        }
    }

    /// Open the person sheet for the open **Conversation**. A Direct uses its participant email.
    pub fn open_person_sheet_for_open_conversation(&mut self, now_epoch_secs: i64) {
        let Some(conversation_id) = self
            .open_thread
            .as_ref()
            .map(|thread| thread.conversation_id.clone())
        else {
            return;
        };
        let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id)
            .cloned()
        else {
            if let Some(channel) = self
                .cached_channels
                .iter()
                .find(|channel| channel.id == conversation_id)
                .cloned()
            {
                self.open_person_sheet_for_participant(&channel.title, None, now_epoch_secs);
            }
            return;
        };
        if chat.kind == ConversationKind::Group {
            let _ = self.open_person_sheet_from_group_requires_pick();
            self.open_person_sheet_for_participant(&chat.title, None, now_epoch_secs);
            return;
        }
        self.open_person_sheet_for_participant(
            &chat.title,
            chat.direct_participant_email.as_deref(),
            now_epoch_secs,
        );
    }

    /// Group chats must pick a participant first — this records that gate.
    pub fn open_person_sheet_from_group_requires_pick(&self) -> bool {
        true
    }

    #[allow(dead_code)]
    pub fn assign_manual_email_to_open_person(
        &mut self,
        email: &str,
        now_epoch_secs: i64,
    ) -> Result<(), String> {
        let normalized = normalize_email(email);
        if normalized.is_empty() {
            return Err("E-Mail fehlt".into());
        }
        let sheet = self
            .person_sheet
            .as_mut()
            .ok_or_else(|| "keine Person-Sheet offen".to_string())?;
        let person_id = match &sheet.person_id {
            Some(id) => {
                self.person_mail_index.assign_email(id, &normalized);
                id.clone()
            }
            None => {
                let id = self
                    .person_mail_index
                    .ensure_person_for_email(&sheet.display_name, &normalized);
                sheet.person_id = Some(id.clone());
                id
            }
        };
        sheet.email = Some(normalized);
        sheet.empty_reason = None;
        sheet.messages =
            self.person_mail_index
                .history_for(&person_id, self.context_filter, now_epoch_secs);
        Ok(())
    }

    pub fn open_mail_message_in_sheet(
        &mut self,
        message_id: &str,
        body: Option<String>,
        attachments: Vec<MailAttachmentMeta>,
    ) -> Result<(), String> {
        let sheet = self
            .person_sheet
            .as_mut()
            .ok_or_else(|| "keine Person-Sheet offen".to_string())?;
        let message = sheet
            .messages
            .iter()
            .find(|m| m.id == message_id)
            .cloned()
            .ok_or_else(|| "Mail nicht in der Historie".to_string())?;
        sheet.selected_message_id = Some(message.id.clone());
        sheet.selected_body = body.or(message.body.clone());
        sheet.selected_attachments = if attachments.is_empty() {
            message.attachments.clone()
        } else {
            attachments
        };
        sheet.opened_ids.insert(message_id.to_string());
        Ok(())
    }

    #[allow(dead_code)]
    pub fn person_sheet_message_opened(&self, message_id: &str) -> bool {
        self.person_sheet
            .as_ref()
            .is_some_and(|sheet| sheet.opened_ids.contains(message_id))
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn assign_phone_to_person(
        &mut self,
        person_id: &PersonId,
        phone: &str,
    ) -> Result<(), String> {
        self.person_mail_index.assign_phone(person_id, phone)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dial_sip_target(
        &mut self,
        endpoint_id: &str,
        target: &str,
    ) -> Result<(), ProviderError> {
        let normalized = normalize_phone(target);
        if normalized.is_empty() {
            return Err(ProviderError::new(self.settings_dial_target_missing()));
        }
        self.place_sip_call(endpoint_id, &normalized)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dial_person_phone(
        &mut self,
        person_id: &PersonId,
        phone: &str,
        preferred_context: ContextKind,
    ) -> Result<(), ProviderError> {
        let normalized = normalize_phone(phone);
        let person = self
            .person_mail_index
            .person(person_id)
            .ok_or_else(|| ProviderError::new("Person nicht gefunden"))?;
        if !person.phones.iter().any(|p| p == &normalized) {
            return Err(ProviderError::new("Nummer gehört nicht zu dieser Person"));
        }
        let endpoint_id = self
            .config
            .sip_endpoints
            .iter()
            .find(|ep| ep.enabled && ep.context == preferred_context)
            .or_else(|| self.config.sip_endpoints.iter().find(|ep| ep.enabled))
            .map(|ep| ep.id.clone())
            .ok_or_else(|| ProviderError::new("Kein SIP-Endpoint verfügbar"))?;
        self.place_sip_call(&endpoint_id, &normalized)
    }

    pub fn sync_person_mail_now(&mut self, now_epoch_secs: i64) -> MailSyncReport {
        let address_book_sources = self.config.address_book_sources.clone();
        let mail_sources = self.config.mail_sources.clone();
        let mut cache = CountingPersonMailCache::default();
        let mut report = sync_address_book_sources(
            &address_book_sources,
            &*self.secrets,
            &mut self.person_mail_index,
            &mut cache,
            None,
        );
        let mail_report = sync_mail_sources(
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
    use super::*;
    use xbabel_core::{AddressBookEntry, MailMessage};
    use xbabel_store::SqliteHubStore;

    fn boot_hub() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot")
    }

    #[test]
    fn english_person_sheet_title_keeps_the_word_person() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("en");
        assert_eq!(hub.person_sheet_title("Ada"), "Person · Ada");
    }

    #[test]
    fn personen_write_labels_follow_interface_language() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("de");
        assert_eq!(hub.personen_add_label(), "Hinzufügen");
        assert_eq!(hub.personen_new_label(), "Neu");
        assert_eq!(hub.neuer_chat_cancel_label(), "Abbrechen");
        assert_eq!(hub.personen_save_label(), "Speichern");
        assert_eq!(hub.personen_name_placeholder(), "Name");
        assert_eq!(hub.personen_email_placeholder(), "E-Mail");
        assert_eq!(hub.personen_phone_placeholder(), "Telefon");
        assert_eq!(hub.personen_edit_label(), "Bearbeiten");
        assert_eq!(hub.personen_remove_label(), "Entfernen");
        assert_eq!(hub.personen_add_to_source_label(), "Zur Quelle");
        assert_eq!(hub.personen_reconcile_label(), "Abgleichen");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.personen_add_label(), "Add");
        assert_eq!(hub.personen_new_label(), "New");
        assert_eq!(hub.neuer_chat_cancel_label(), "Cancel");
        assert_eq!(hub.personen_save_label(), "Save");
        assert_eq!(hub.personen_name_placeholder(), "Name");
        assert_eq!(hub.personen_email_placeholder(), "Email");
        assert_eq!(hub.personen_phone_placeholder(), "Phone");
        assert_eq!(hub.personen_edit_label(), "Edit");
        assert_eq!(hub.personen_remove_label(), "Remove");
        assert_eq!(hub.personen_add_to_source_label(), "Add to source");
        assert_eq!(hub.personen_reconcile_label(), "Reconcile");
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
    fn person_sheet_from_participant_lists_flat_history_and_respects_context() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "ab".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.person_mail_index_mut().ingest_mail(vec![
            MailMessage {
                id: "w".into(),
                source_id: "m".into(),
                context: ContextKind::Work,
                subject: "Work".into(),
                snippet: "w".into(),
                sent_at_epoch_secs: 1_700_000_200,
                from: vec!["ada@example.com".into()],
                to: Vec::new(),
                cc: Vec::new(),
                bcc: Vec::new(),
                body: None,
                attachments: Vec::new(),
            },
            MailMessage {
                id: "p".into(),
                source_id: "m".into(),
                context: ContextKind::Personal,
                subject: "Personal".into(),
                snippet: "p".into(),
                sent_at_epoch_secs: 1_700_000_100,
                from: vec!["ada@example.com".into()],
                to: Vec::new(),
                cc: Vec::new(),
                bcc: Vec::new(),
                body: None,
                attachments: Vec::new(),
            },
        ]);

        hub.set_context_filter(ContextFilter::Work);
        hub.open_person_sheet_for_participant("Ada", Some("ada@example.com"), 1_700_000_300);
        let sheet = hub.person_sheet().expect("sheet");
        assert_eq!(sheet.messages.len(), 1);
        assert_eq!(sheet.messages[0].id, "w");
        assert!(sheet.empty_reason.is_none());
    }

    #[test]
    fn mails_on_a_direct_opens_the_sheet_with_the_participant_email() {
        let mut hub = boot_hub();
        hub.cached_conversations.push(ConversationSummary {
            id: "19:ada".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        });
        hub.open_thread = Some(super::chats::OpenThread {
            conversation_id: "19:ada".into(),
            lines: Vec::new(),
        });
        hub.open_person_sheet_for_open_conversation(1_700_000_000);
        let sheet = hub.person_sheet().expect("sheet");
        assert_eq!(sheet.email.as_deref(), Some("ada@example.com"));
        assert!(sheet.empty_reason.is_none());
    }

    #[test]
    fn participant_without_email_shows_honest_empty_state() {
        let mut hub = boot_hub();
        hub.open_person_sheet_for_participant("Mystery", None, 1_700_000_000);
        let sheet = hub.person_sheet().expect("sheet");
        assert!(sheet.messages.is_empty());
        assert_eq!(sheet.empty_reason.as_deref(), Some("keine Mail-Identität"));
    }

    #[test]
    fn english_person_without_email_explains_the_missing_identity() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("en");
        hub.open_person_sheet_for_participant("Mystery", None, 1_700_000_000);
        let sheet = hub.person_sheet().expect("sheet");
        assert_eq!(sheet.empty_reason.as_deref(), Some("No mail identity"));
    }

    #[test]
    fn german_person_sheet_closes_with_swiss_spelling() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("de");
        assert_eq!(hub.person_close(), "Schliessen");
    }

    #[test]
    fn english_person_sheet_closes() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("en");
        assert_eq!(hub.person_close(), "Close");
    }

    #[test]
    fn english_person_sheet_names_a_missing_subject() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("en");
        assert_eq!(hub.person_missing_subject(), "(no subject)");
    }

    #[test]
    fn german_person_sheet_names_a_missing_subject() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("de");
        assert_eq!(hub.person_missing_subject(), "(ohne Betreff)");
    }

    #[test]
    fn manual_email_links_locally_and_body_open_is_local_only() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "m1".into(),
            source_id: "imap".into(),
            context: ContextKind::Personal,
            subject: "Hi".into(),
            snippet: "hello".into(),
            sent_at_epoch_secs: 1_700_000_000,
            from: vec!["ada@example.com".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: Some("full body".into()),
            attachments: vec![MailAttachmentMeta {
                name: "a.pdf".into(),
                size_bytes: 12,
                content_type: "application/pdf".into(),
            }],
        }]);

        hub.open_person_sheet_for_participant("Ada", None, 1_700_000_100);
        hub.assign_manual_email_to_open_person("ada@example.com", 1_700_000_100)
            .expect("assign");
        let sheet = hub.person_sheet().expect("sheet");
        assert_eq!(sheet.messages.len(), 1);

        hub.open_mail_message_in_sheet("m1", None, Vec::new())
            .expect("open");
        assert!(hub.person_sheet_message_opened("m1"));
        let sheet = hub.person_sheet().expect("sheet");
        assert_eq!(sheet.selected_body.as_deref(), Some("full body"));
        assert_eq!(sheet.selected_attachments.len(), 1);
        assert_eq!(sheet.selected_attachments[0].name, "a.pdf");
    }

    #[test]
    fn group_conversation_requires_participant_pick() {
        let hub = boot_hub();
        assert!(hub.open_person_sheet_from_group_requires_pick());
    }

    #[test]
    fn dialer_and_person_phone_place_sip_call_on_context_account() {
        use xbabel_core::SipTransport;

        let mut hub = boot_hub();
        let endpoint_id = hub
            .add_sip_account(
                "Work SIP",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");

        hub.dial_sip_target(&endpoint_id, "+41 79 123 45 67")
            .expect("dial e164");
        assert_eq!(
            hub.call_banner().map(|b| b.state),
            Some(CallState::Connected)
        );
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.hangup_call(&account_id).expect("hangup");

        let person_id = hub
            .person_mail_index_mut()
            .ensure_person_for_email("Ada", "ada@example.com");
        hub.assign_phone_to_person(&person_id, "+41 79 123 45 67")
            .expect("assign phone");
        assert_eq!(
            hub.person_mail_index()
                .person(&person_id)
                .expect("person")
                .phones,
            vec!["+41791234567".to_string()]
        );

        hub.dial_person_phone(&person_id, "+41791234567", ContextKind::Work)
            .expect("dial person");
        assert_eq!(
            hub.call_banner().map(|b| b.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn rail_offers_groups_after_chats_with_language_hover_and_shortcuts() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("de");
        let german: Vec<(HubSection, char, String, RailIcon)> = hub
            .area_rail()
            .into_iter()
            .map(|entry| {
                (
                    entry.section,
                    entry.shortcut_digit,
                    entry.hover_name,
                    entry.icon,
                )
            })
            .collect();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let english: Vec<(HubSection, char, String, RailIcon)> = hub
            .area_rail()
            .into_iter()
            .map(|entry| {
                (
                    entry.section,
                    entry.shortcut_digit,
                    entry.hover_name,
                    entry.icon,
                )
            })
            .collect();

        assert_eq!(
            german,
            vec![
                (HubSection::Today, '1', "Heute".to_string(), RailIcon::Today),
                (
                    HubSection::Calendar,
                    '2',
                    "Kalender".to_string(),
                    RailIcon::Calendar,
                ),
                (HubSection::Chats, '3', "Chats".to_string(), RailIcon::Chats),
                (
                    HubSection::Groups,
                    '4',
                    "Gruppen".to_string(),
                    RailIcon::Groups,
                ),
                (
                    HubSection::Channels,
                    '5',
                    "Kanäle".to_string(),
                    RailIcon::Channels,
                ),
                (
                    HubSection::Personen,
                    '6',
                    "Personen".to_string(),
                    RailIcon::Personen,
                ),
                (HubSection::Calls, '7', "Calls".to_string(), RailIcon::Calls),
                (
                    HubSection::Drafts,
                    '8',
                    "Entwürfe".to_string(),
                    RailIcon::Drafts,
                ),
                (
                    HubSection::Settings,
                    '9',
                    "Einstellungen".to_string(),
                    RailIcon::Settings,
                ),
            ]
        );
        assert_eq!(
            english,
            vec![
                (HubSection::Today, '1', "Today".to_string(), RailIcon::Today),
                (
                    HubSection::Calendar,
                    '2',
                    "Calendar".to_string(),
                    RailIcon::Calendar,
                ),
                (HubSection::Chats, '3', "Chats".to_string(), RailIcon::Chats),
                (
                    HubSection::Groups,
                    '4',
                    "Groups".to_string(),
                    RailIcon::Groups,
                ),
                (
                    HubSection::Channels,
                    '5',
                    "Channels".to_string(),
                    RailIcon::Channels,
                ),
                (
                    HubSection::Personen,
                    '6',
                    "People".to_string(),
                    RailIcon::Personen,
                ),
                (HubSection::Calls, '7', "Calls".to_string(), RailIcon::Calls),
                (
                    HubSection::Drafts,
                    '8',
                    "Drafts".to_string(),
                    RailIcon::Drafts,
                ),
                (
                    HubSection::Settings,
                    '9',
                    "Settings".to_string(),
                    RailIcon::Settings,
                ),
            ]
        );
        assert!(hub.switch_section_by_shortcut("4", false));
        assert_eq!(hub.section(), HubSection::Groups);
        assert!(hub.switch_section_by_shortcut("5", false));
        assert_eq!(hub.section(), HubSection::Channels);
        assert!(hub.switch_section_by_shortcut("6", false));
        assert_eq!(hub.section(), HubSection::Personen);
        assert!(hub.switch_section_by_shortcut("7", false));
        assert_eq!(hub.section(), HubSection::Calls);
        assert!(hub.switch_section_by_shortcut("8", false));
        assert_eq!(hub.section(), HubSection::Drafts);
        assert!(hub.switch_section_by_shortcut("9", false));
        assert_eq!(hub.section(), HubSection::Settings);
    }

    #[test]
    fn personen_list_shows_cached_people_of_the_active_context() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut().ingest_address_book(vec![
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Sam".into(),
                emails: vec!["sam.z@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Sam".into(),
                emails: vec!["sam.a@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada.alt@work.example".into(), "ada@work.example".into()],
                phones: vec!["+41 79 000 00 01".into()],
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Bea".into(),
                emails: vec!["bea@personal.example".into()],
                phones: Vec::new(),
                context: ContextKind::Personal,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Cam".into(),
                emails: Vec::new(),
                phones: vec!["+41 79 111 11 11".into(), "079 222 22 22".into()],
                context: ContextKind::Work,
            },
        ]);
        hub.set_context_filter(ContextFilter::Work);

        let rows = hub.personen_list();
        let shown: Vec<(String, Vec<String>)> = rows
            .iter()
            .map(|row| (row.display_name.clone(), row.emails_or_phones.clone()))
            .collect();
        assert_eq!(
            shown,
            vec![
                (
                    "Ada".into(),
                    vec!["ada.alt@work.example".into(), "ada@work.example".into(),]
                ),
                (
                    "Cam".into(),
                    vec!["+41791111111".into(), "0792222222".into()]
                ),
                ("Sam".into(), vec!["sam.a@work.example".into()]),
                ("Sam".into(), vec!["sam.z@work.example".into()]),
            ]
        );
        assert_eq!(
            rows[0].person_id,
            PersonId("person:ada.alt@work.example".into())
        );
        assert!(rows.iter().all(|row| !row.display_name.eq("Bea")));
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
    fn choosing_a_personen_row_stays_there_and_shows_the_mail_card() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "mail-1".into(),
            source_id: "mail".into(),
            context: ContextKind::Work,
            subject: "Hallo Ada".into(),
            snippet: "kurz".into(),
            sent_at_epoch_secs: 1_700_000_100,
            from: vec!["ada@work.example".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: Some("Der ganze Brief".into()),
            attachments: Vec::new(),
        }]);
        hub.set_context_filter(ContextFilter::Work);
        hub.open_personen();
        let person_id = hub.personen_list()[0].person_id.clone();

        hub.choose_personen_row(&person_id, 1_700_000_200);

        assert_eq!(hub.section(), HubSection::Personen);
        let sheet = hub.person_sheet().expect("mail card");
        assert_eq!(sheet.person_id.as_ref(), Some(&person_id));
        assert_eq!(sheet.display_name, "Ada");
        assert_eq!(sheet.messages.len(), 1);
        assert_eq!(sheet.messages[0].id, "mail-1");
        assert_eq!(sheet.messages[0].subject, "Hallo Ada");
    }

    #[test]
    fn an_empty_context_shows_an_empty_personen_list() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.set_context_filter(ContextFilter::Personal);
        hub.open_personen();

        assert_eq!(hub.section(), HubSection::Personen);
        assert!(hub.personen_list().is_empty());
    }

    #[test]
    fn command_palette_still_searches_unified_events_only() {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-sprint".into(),
                title: "Sprint Planning".into(),
                start_epoch_secs: 100,
                end_epoch_secs: 200,
                ..UnifiedEvent::default()
            })
            .expect("event");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.open_personen();

        let people = hub.search_palette("Ada Lovelace").expect("palette");
        assert!(people.is_empty(), "command palette must not list Personen");
        let events = hub.search_palette("Sprint Planning").expect("palette");
        assert!(events.iter().any(|item| matches!(
            item,
            PaletteItem::Event { title, .. } if title == "Sprint Planning"
        )));
    }

    fn ada_with_org_conversation() -> (HubController, PersonId) {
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
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.set_context_filter(ContextFilter::Work);
        hub.cached_conversations.push(ConversationSummary {
            id: "19:ada".into(),
            account_id: AccountId("teams-org".into()),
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
        let person_id = hub.personen_list()[0].person_id.clone();
        (hub, person_id)
    }

    fn assert_arbeit_chat_path(buttons: &[PersonPathButton]) {
        assert!(
            buttons.iter().any(|button| {
                button.label == "Arbeit"
                    && matches!(
                        &button.path,
                        PersonPath::Chat { account_id }
                            if account_id == &AccountId("teams-org".into())
                    )
            }),
            "expected a chat path labeled with the Account Hub name"
        );
    }

    #[test]
    fn person_card_shows_the_same_path_buttons_from_every_origin() {
        let (mut hub, person_id) = ada_with_org_conversation();
        let now = 1_700_000_200;

        hub.open_personen();
        hub.choose_personen_row(&person_id, now);
        let from_personen = hub.person_path_buttons();
        assert_arbeit_chat_path(&from_personen);
        hub.close_person_sheet();

        hub.open_person_sheet_from_conversation("19:ada", now);
        let from_conversation = hub.person_path_buttons();
        assert_eq!(from_conversation, from_personen);

        hub.close_person_sheet();
        hub.active_call_conversation_id = Some("19:ada".into());
        hub.call_banner = Some(super::chats::CallBanner {
            account_id: AccountId("teams-org".into()),
            state: CallState::Connected,
        });
        hub.open_person_sheet_from_call(now);
        let from_call = hub.person_path_buttons();
        assert_eq!(from_call, from_personen);

        hub.close_person_sheet();
        hub.call_banner = None;
        hub.active_call_conversation_id = None;
        hub.cached_events.push(UnifiedEvent {
            id: "ev-ada".into(),
            title: "Sync".into(),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_000_600,
            source_accounts: vec![AccountId("teams-org".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/ada".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting("ev-ada", now).expect("MeetingStage");
        hub.open_person_sheet_from_meeting_participant(
            &xbabel_core::Participant {
                id: "ada".into(),
                display_name: "Ada".into(),
                email: Some("ada@work.example".into()),
            },
            now,
        );
        let from_meeting = hub.person_path_buttons();
        assert_eq!(from_meeting, from_personen);
    }

    struct ListingChat {
        account_id: AccountId,
    }

    impl ChatProvider for ListingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }
        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(Vec::new())
        }
        fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }
        fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn existing_direct_opens_that_conversation_and_does_not_start_another() {
        let (mut hub, person_id) = ada_with_org_conversation();
        hub.note_live_session(AccountId("teams-org".into()), 9222);
        hub.attach_chat_provider(Box::new(ListingChat {
            account_id: AccountId("teams-org".into()),
        }));
        hub.open_personen();
        hub.choose_personen_row(&person_id, 1_700_000_200);
        let before: Vec<String> = hub
            .visible_conversations()
            .iter()
            .map(|chat| chat.id.clone())
            .collect();
        assert_eq!(before, vec!["19:ada".to_string()]);

        hub.open_person_chat_path(&AccountId("teams-org".into()))
            .expect("focus existing 1:1");

        assert_eq!(hub.section(), HubSection::Chats);
        assert_eq!(
            hub.open_thread().map(|open| open.conversation_id.as_str()),
            Some("19:ada")
        );
        let after: Vec<String> = hub
            .visible_conversations()
            .iter()
            .map(|chat| chat.id.clone())
            .collect();
        assert_eq!(after, vec!["19:ada".to_string()]);
        assert!(hub.chat_error().is_none());
    }

    struct ReadyCall {
        account_id: AccountId,
        state: Option<CallState>,
    }

    impl CallProvider for ReadyCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            self.state
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            self.state = Some(CallState::Connected);
            Ok(())
        }
        fn place_call_with_media(
            &mut self,
            conversation_id: &str,
            _media: xbabel_core::CallStartMedia,
        ) -> Result<(), ProviderError> {
            self.place_call(conversation_id)
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            self.state = Some(CallState::Ended);
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn call_path_switches_to_calls() {
        let (mut hub, person_id) = ada_with_org_conversation();
        hub.note_live_session(AccountId("teams-org".into()), 9222);
        hub.attach_chat_provider(Box::new(ListingChat {
            account_id: AccountId("teams-org".into()),
        }));
        hub.attach_call_provider(Box::new(ReadyCall {
            account_id: AccountId("teams-org".into()),
            state: None,
        }));
        hub.open_personen();
        hub.choose_personen_row(&person_id, 1_700_000_200);
        assert!(hub.person_path_buttons().iter().any(|button| {
            button.label == "Arbeit"
                && matches!(
                    &button.path,
                    PersonPath::Audio { account_id }
                        if account_id == &AccountId("teams-org".into())
                )
        }));

        hub.place_person_call_path(
            &AccountId("teams-org".into()),
            xbabel_core::CallStartMedia::Audio,
        )
        .expect("audio call");

        assert_eq!(hub.section(), HubSection::Calls);
        assert_eq!(hub.active_call_conversation_id(), Some("19:ada"));
        assert!(hub.active_stage().is_none());
        assert!(!hub.active_call_camera());
    }

    #[test]
    fn video_account_offers_audio_and_video() {
        let (mut hub, person_id) = ada_with_org_conversation();
        hub.open_personen();
        hub.choose_personen_row(&person_id, 1_700_000_200);
        let buttons = hub.person_path_buttons();
        let org = AccountId("teams-org".into());
        assert!(buttons.iter().any(|button| {
            button.label == "Arbeit"
                && matches!(&button.path, PersonPath::Audio { account_id } if account_id == &org)
        }));
        assert!(buttons.iter().any(|button| {
            button.label == "Arbeit"
                && matches!(&button.path, PersonPath::Video { account_id } if account_id == &org)
        }));
    }

    #[test]
    fn sip_path_offers_audio_only() {
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("sip-work".into()),
                display_name: "Nebenstelle".into(),
                provider: ProviderKind::Sip,
                context: ContextKind::Work,
            }],
            sip_endpoints: vec![xbabel_core::SipEndpointConfig {
                id: "ep-1".into(),
                account_id: AccountId("sip-work".into()),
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
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Cam".into(),
                emails: Vec::new(),
                phones: vec!["+41791234567".into()],
                context: ContextKind::Work,
            }]);
        hub.set_context_filter(ContextFilter::Work);
        hub.open_personen();
        let person_id = hub.personen_list()[0].person_id.clone();
        hub.choose_personen_row(&person_id, 1_700_000_200);

        let buttons = hub.person_path_buttons();
        assert!(buttons.iter().any(|button| {
            button.label == "+41791234567"
                && matches!(&button.path, PersonPath::SipAudio { phone } if phone == "+41791234567")
        }));
        assert!(
            buttons
                .iter()
                .all(|button| !matches!(button.path, PersonPath::Video { .. }))
        );
    }

    #[test]
    fn account_that_cannot_call_shows_unavailable_and_does_not_dial() {
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@live.example".into()],
                phones: Vec::new(),
                context: ContextKind::Personal,
            }]);
        hub.set_context_filter(ContextFilter::Personal);
        hub.cached_conversations.push(ConversationSummary {
            id: "19:ada-personal".into(),
            account_id: AccountId("teams-personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@live.example".into()),
            direct_participant_id: None,
        });
        hub.attach_call_provider(Box::new(ReadyCall {
            account_id: AccountId("teams-personal".into()),
            state: None,
        }));
        hub.open_personen();
        let person_id = hub.personen_list()[0].person_id.clone();
        hub.choose_personen_row(&person_id, 1_700_000_200);

        let error = hub
            .place_person_call_path(
                &AccountId("teams-personal".into()),
                xbabel_core::CallStartMedia::Audio,
            )
            .expect_err("must not dial");

        assert_eq!(
            error.message,
            "Personal-Anruf für Ada ist erst in Welle 2 verfügbar (teams.live.com noch nicht erfasst)"
        );
        assert_eq!(
            hub.chat_error(),
            Some(
                "Personal-Anruf für Ada ist erst in Welle 2 verfügbar (teams.live.com noch nicht erfasst)"
            )
        );
        assert_eq!(hub.section(), HubSection::Personen);
        assert!(hub.call_banner().is_none());
        assert!(hub.active_call_conversation_id().is_none());
    }

    #[test]
    fn several_paths_are_separate_buttons() {
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("teams-personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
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
                context: ContextKind::Work,
            }]);
        hub.cached_conversations.push(ConversationSummary {
            id: "19:ada-org".into(),
            account_id: AccountId("teams-org".into()),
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
            account_id: AccountId("teams-personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@work.example".into()),
            direct_participant_id: None,
        });
        hub.open_personen();
        let person_id = hub.personen_list()[0].person_id.clone();
        hub.choose_personen_row(&person_id, 1_700_000_200);

        let buttons = hub.person_path_buttons();
        let chat_labels: Vec<&str> = buttons
            .iter()
            .filter(|button| matches!(button.path, PersonPath::Chat { .. }))
            .map(|button| button.label.as_str())
            .collect();
        assert_eq!(chat_labels, vec!["Arbeit", "Privat"]);
    }

    #[test]
    fn person_without_a_path_keeps_the_mail_list() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "mail-1".into(),
            source_id: "mail".into(),
            context: ContextKind::Work,
            subject: "Hallo Ada".into(),
            snippet: "kurz".into(),
            sent_at_epoch_secs: 1_700_000_100,
            from: vec!["ada@work.example".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: Some("Der ganze Brief".into()),
            attachments: Vec::new(),
        }]);
        hub.set_context_filter(ContextFilter::Work);
        hub.open_personen();
        let person_id = hub.personen_list()[0].person_id.clone();
        hub.choose_personen_row(&person_id, 1_700_000_200);

        assert!(hub.person_path_buttons().is_empty());
        let sheet = hub.person_sheet().expect("mail card");
        assert_eq!(sheet.messages.len(), 1);
        assert_eq!(sheet.messages[0].id, "mail-1");
        assert_eq!(sheet.messages[0].subject, "Hallo Ada");
    }

    #[test]
    fn personen_search_text_stays_separate_and_empty_lists_the_active_context() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut().ingest_address_book(vec![
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Bea".into(),
                emails: vec!["bea@personal.example".into()],
                phones: Vec::new(),
                context: ContextKind::Personal,
            },
        ]);
        hub.set_context_filter(ContextFilter::Work);
        hub.set_chat_filter_query("Chats needle");
        hub.search_directory_in_context("Calls needle")
            .expect("Calls search");

        hub.set_personen_search_text("");

        assert_eq!(hub.personen_search_text(), "");
        assert_eq!(hub.chat_filter_query(), "Chats needle");
        assert_eq!(hub.calls_people_search_text(), "Calls needle");
        let names: Vec<String> = hub
            .personen_search_rows()
            .iter()
            .map(|row| match row {
                PersonenListEntry::Person(person) => person.display_name.clone(),
                PersonenListEntry::Directory { .. } => {
                    panic!("empty Personen search listed a DirectoryPerson")
                }
            })
            .collect();
        assert_eq!(names, vec!["Ada".to_string()]);
    }

    #[test]
    fn chats_calls_and_the_cockpit_keep_one_shared_search_text() {
        let mut hub = boot_hub();
        hub.set_section(HubSection::Chats);
        hub.set_calls_people_search_text("Ada");
        hub.set_personen_search_text("Bea");
        hub.set_neuer_chat_text("Cam");
        assert_eq!(hub.people_search().shared_text(), "Ada");
        assert_eq!(hub.people_search().personen_text(), "Bea");
        assert_eq!(hub.people_search().neuer_chat_text(), "Cam");

        hub.set_section(HubSection::Calls);
        assert_eq!(hub.people_search().shared_text(), "Ada");
        hub.set_active_call_conversation(Some("19:ada".into()));
        hub.set_section(HubSection::Chats);
        hub.return_to_active_call();
        assert_eq!(hub.section(), HubSection::Calls);
        assert_eq!(hub.people_search().shared_text(), "Ada");
        assert_eq!(hub.people_search().personen_text(), "Bea");
        assert_eq!(hub.people_search().neuer_chat_text(), "Cam");
        assert_eq!(hub.set_calls_people_search_text("Ada"), None);
    }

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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Cam".into(),
                emails: vec!["cam@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Bea".into(),
                emails: vec!["bea@personal.example".into()],
                phones: Vec::new(),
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
            TeamsPersonalLibraryChat::connected(home.clone(), Vec::new()).with_directory_hits(
                vec![DirectoryPerson {
                    id: "ida-home".into(),
                    account_id: home,
                    display_name: "Ida".into(),
                    email: Some("ida@home.example".into()),
                }],
            ),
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Cam".into(),
                emails: vec!["cam@work.example".into()],
                phones: Vec::new(),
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Cam".into(),
                emails: vec!["cam@work.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Bea".into(),
                emails: vec!["bea@personal.example".into()],
                phones: Vec::new(),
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
            TeamsPersonalLibraryChat::connected(home.clone(), Vec::new()).with_directory_hits(
                vec![DirectoryPerson {
                    id: "ida-home".into(),
                    account_id: home,
                    display_name: "Ida".into(),
                    email: Some("ida@home.example".into()),
                }],
            ),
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
    fn saving_a_directory_person_stores_name_email_context_and_account_without_an_address_book_write()
     {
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Bea".into(),
                emails: vec!["bea@personal.example".into()],
                phones: Vec::new(),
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

        hub.call_banner = Some(super::chats::CallBanner {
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Cam".into(),
                emails: Vec::new(),
                phones: vec!["+41791234567".into()],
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Cam".into(),
                emails: Vec::new(),
                phones: vec!["+41791234567".into()],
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
            },
            "work-book",
        ));
        assert!(!hub.create_person_on_address_book_source(
            &Person {
                id: PersonId("person:".into()),
                display_name: "Ada Lovelace".into(),
                emails: vec!["   ".into()],
                phones: Vec::new(),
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
            },
            "work-book",
        ));

        assert!(writes.lock().expect("writes").is_empty());
        assert!(hub.personen_list().is_empty());
    }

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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Ada Home".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41792222222".into()],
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Ada Home".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41792222222".into()],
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

            fn remove_entry(
                &mut self,
                _source_id: &str,
                _email: &str,
            ) -> Result<(), ProviderError> {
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

            fn remove_entry(
                &mut self,
                _source_id: &str,
                _email: &str,
            ) -> Result<(), ProviderError> {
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

            fn remove_entry(
                &mut self,
                _source_id: &str,
                _email: &str,
            ) -> Result<(), ProviderError> {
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Ada Home".into(),
                emails: vec!["ada@shared.example".into()],
                phones: vec!["+41792222222".into()],
                context: ContextKind::Personal,
            },
            AddressBookEntry {
                source_id: "off-book".into(),
                display_name: "Ada Off".into(),
                emails: vec!["ada@shared.example".into()],
                phones: vec!["+41793333333".into()],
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
        let _ = hub.sync_person_mail_now(1_700_000_300);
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
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "home-book".into(),
                display_name: "Ada Home".into(),
                emails: vec!["ada@shared.example".into()],
                phones: vec!["+41792222222".into()],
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
}
