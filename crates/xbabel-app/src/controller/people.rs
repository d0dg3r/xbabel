use super::*;
use xbabel_core::{
    MailAttachmentMeta, MailMessage, Person, PersonId, PersonMailCache, PersonMailIndex,
    ProviderError, normalize_email, normalize_phone,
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
        self.address_book.attach_provider(source_id, provider);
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
        if !self
            .config
            .address_book_sources
            .iter()
            .any(|source| source.id == source_id)
        {
            return false;
        }
        let person = Person {
            id: PersonId(format!("person:{}", emails[0])),
            display_name: person.display_name.clone(),
            emails,
            phones: person.phones.clone(),
        };
        self.prepare_address_book_write();
        if !self.address_book.create_person(&person, source_id) {
            return false;
        }
        self.person_mail_index
            .ingest_address_book(self.address_book.entries().to_vec());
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
        if !self
            .config
            .address_book_sources
            .iter()
            .any(|source| source.id == source_id)
        {
            return false;
        }
        self.prepare_address_book_write();
        if !self.address_book.replace_person(person_id, source_id) {
            return false;
        }
        self.person_mail_index
            .ingest_address_book(self.address_book.entries().to_vec());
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
        if !self
            .config
            .address_book_sources
            .iter()
            .any(|source| source.id == source_id)
        {
            return false;
        }
        self.prepare_address_book_write();
        if !self.address_book.add_person(person_id, source_id) {
            return false;
        }
        self.person_mail_index
            .ingest_address_book(self.address_book.entries().to_vec());
        true
    }

    fn prepare_address_book_write(&mut self) {
        self.prepare_address_book();
        self.address_book
            .replace_entries(self.person_mail_index.address_book_entries().to_vec());
        self.address_book
            .replace_sources(self.config.address_book_sources.clone());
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
        self.prepare_address_book_write();
        if !self.address_book.remove_person(person_id, source_id) {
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
        self.prepare_address_book_write();
        let result = self.address_book.reconcile_person(person_id, source_ids);
        self.person_mail_index
            .ingest_address_book(self.address_book.entries().to_vec());
        result
    }

    /// Open **Personen** on the cached **Person** list. Does not sync **AddressBookSource**s.
    pub fn open_personen(&mut self) {
        self.set_section(HubSection::Personen);
    }

    pub(crate) fn people_search(&self) -> &super::search::PeopleSearch {
        &self.search
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn personen_search_text(&self) -> &str {
        self.search.personen_text()
    }

    #[cfg(test)]
    pub fn personen_search_error(&self) -> Option<&str> {
        self.search.personen_error()
    }

    /// Directory hits from the current **Personen** search. A local save leaves them as **DirectoryPerson**s.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn personen_directory_hits(&self) -> &[xbabel_core::DirectoryPerson] {
        self.search.personen_hits()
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
        self.search.store_neuer_chat(Vec::new());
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
            self.search.store_shared(Vec::new());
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
        self.search.store_shared(hits);
    }

    fn search_roster(&self) -> super::search::SearchRoster {
        let mut people: Vec<super::search::SearchPerson> = self
            .personen_list()
            .into_iter()
            .filter_map(|row| {
                let person = self.person_mail_index.person(&row.person_id)?;
                Some(super::search::SearchPerson {
                    person_id: row.person_id,
                    display_name: row.display_name,
                    emails: person.emails.clone(),
                    phones: person.phones.clone(),
                    visible: true,
                })
            })
            .collect();
        for person in self.person_mail_index.people() {
            if self.person_in_active_context(person) {
                continue;
            }
            people.push(super::search::SearchPerson {
                person_id: person.id.clone(),
                display_name: person.display_name.clone(),
                emails: person.emails.clone(),
                phones: person.phones.clone(),
                visible: false,
            });
        }
        let mut accounts: Vec<super::search::SearchAccount> = self
            .config
            .accounts
            .iter()
            .map(|account| {
                let account_id = account.id.clone();
                super::search::SearchAccount {
                    label: self.account_display_name(&account_id),
                    offers_audio: self.account_offers_person_audio(&account_id),
                    offers_video: self.account_offers_person_video(&account_id),
                    in_context: self
                        .context_filter
                        .matches(self.account_context(&account_id)),
                    account_id,
                }
            })
            .collect();
        for provider in &self.chat_providers {
            let account_id = provider.account_id().clone();
            if accounts
                .iter()
                .any(|account| account.account_id == account_id)
            {
                continue;
            }
            accounts.push(super::search::SearchAccount {
                label: self.account_display_name(&account_id),
                offers_audio: self.account_offers_person_audio(&account_id),
                offers_video: self.account_offers_person_video(&account_id),
                in_context: self
                    .context_filter
                    .matches(self.account_context(&account_id)),
                account_id,
            });
        }
        let directs = self
            .cached_conversations
            .iter()
            .filter(|chat| chat.kind == ConversationKind::Direct)
            .filter_map(|chat| {
                let email = chat.direct_participant_email.clone()?;
                Some(super::search::SearchDirect {
                    account_id: chat.account_id.clone(),
                    conversation_id: chat.id.clone(),
                    in_context: self.context_filter.matches(chat.context),
                    email,
                })
            })
            .collect();
        super::search::SearchRoster {
            people,
            accounts,
            directs,
            sip_audio: self.sip_audio_in_context(),
            audio_label: self.chats_place_call_label().to_string(),
            video_label: self.calls_video_label().to_string(),
        }
    }

    /// **Person**s and **DirectoryPerson**s for Calls in the active **Context**.
    pub fn calls_people_rows(&self) -> Vec<CallsPeopleRow> {
        self.search.shared_rows(&self.search_roster())
    }

    /// One path runs from the row. Chat plus audio plus video does nothing until a button.
    pub fn choose_calls_people_row(&mut self, index: usize) -> Result<(), ProviderError> {
        let roster = self.search_roster();
        match self.search.choose_shared_row(&roster, index) {
            Some(super::search::SharedChoice::Person { .. })
            | Some(super::search::SharedChoice::Directory { .. }) => {
                self.choose_calls_people_path(index, 0)
            }
            None if self.search.shared_rows(&roster).get(index).is_none() => {
                Err(ProviderError::new("Kein Calls-Treffer"))
            }
            None => Ok(()),
        }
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
                if self.call.active_call_conversation_id.as_deref()
                    == Some(conversation.id.as_str())
                {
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
            self.search.store_neuer_chat(Vec::new());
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
        self.search.store_neuer_chat(hits);
    }

    /// **Person**s and **DirectoryPerson**s for **Neuer Chat** in the active **Context**.
    pub fn neuer_chat_rows(&self) -> Vec<NeuerChatRow> {
        self.search.neuer_chat_rows(&self.search_roster())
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
        self.search.store_personen(hits, first_error);
    }

    /// **Personen** rows for the current search text.
    pub fn personen_search_rows(&self) -> Vec<PersonenListEntry> {
        self.search.personen_rows(&self.search_roster())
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
        for hit in self.search.personen_hits() {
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
        if self.call.call_banner.is_none() {
            return;
        }
        let Some(conversation_id) = self.call.active_call_conversation_id.clone() else {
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
        self.directory_person_matching(self.search.personen_hits(), person_id, account_id)
    }

    fn directory_person_for_calls(
        &self,
        person_id: &PersonId,
        account_id: &AccountId,
    ) -> Option<xbabel_core::DirectoryPerson> {
        self.directory_person_matching(self.search.shared_hits(), person_id, account_id)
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

    /// Sheet heading. The mail address sits with the name when the **Participant** has one.
    pub fn person_sheet_heading(&self) -> Option<String> {
        let sheet = self.person_sheet.as_ref()?;
        let title = self.person_sheet_title(&sheet.display_name);
        Some(
            match sheet.email.as_deref().filter(|email| !email.is_empty()) {
                Some(email) => format!("{title} · {email}"),
                None => title,
            },
        )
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
#[path = "people_tests/mod.rs"]
mod tests;
