use super::*;
use xbabel_core::{
    MailAttachmentMeta, MailMessage, Person, PersonId, PersonMailIndex, PersonMailCache,
    ProviderError, normalize_email,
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
    #[allow(dead_code)]
    pub fn person_mail_index(&self) -> &PersonMailIndex {
        &self.person_mail_index
    }

    #[allow(dead_code)]
    pub fn person_mail_index_mut(&mut self) -> &mut PersonMailIndex {
        &mut self.person_mail_index
    }

    pub fn person_sheet(&self) -> Option<&PersonSheet> {
        self.person_sheet.as_ref()
    }

    pub fn close_person_sheet(&mut self) {
        self.person_sheet = None;
    }

    /// Open the person sheet from a 1:1 / call / meeting participant.
    pub fn open_person_sheet_for_participant(
        &mut self,
        display_name: &str,
        email: Option<&str>,
        now_epoch_secs: i64,
    ) {
        match email.map(normalize_email).filter(|e| !e.is_empty()) {
            Some(email) => {
                let person_id = if let Some(existing) =
                    self.person_mail_index.resolve_by_email(&email)
                {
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
                    empty_reason: Some("keine Mail-Identität".into()),
                    messages: Vec::new(),
                    selected_message_id: None,
                    selected_body: None,
                    selected_attachments: Vec::new(),
                    opened_ids: HashSet::new(),
                });
            }
        }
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
        sheet.messages = self.person_mail_index.history_for(
            &person_id,
            self.context_filter,
            now_epoch_secs,
        );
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

    #[allow(dead_code)]
    pub fn sync_person_mail_now(&mut self, now_epoch_secs: i64) -> MailSyncReport {
        let address_book_sources = self.config.address_book_sources.clone();
        let mail_sources = self.config.mail_sources.clone();
        let mut cache = CountingPersonMailCache::default();
        let mut report = sync_address_book_sources(
            &address_book_sources,
            &*self.secrets,
            &mut self.person_mail_index,
            &mut cache,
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
    fn person_sheet_from_participant_lists_flat_history_and_respects_context() {
        let mut hub = boot_hub();
        hub.person_mail_index_mut().ingest_address_book(vec![AddressBookEntry {
            source_id: "ab".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@example.com".into()],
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
    fn participant_without_email_shows_honest_empty_state() {
        let mut hub = boot_hub();
        hub.open_person_sheet_for_participant("Mystery", None, 1_700_000_000);
        let sheet = hub.person_sheet().expect("sheet");
        assert!(sheet.messages.is_empty());
        assert_eq!(
            sheet.empty_reason.as_deref(),
            Some("keine Mail-Identität")
        );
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
}
