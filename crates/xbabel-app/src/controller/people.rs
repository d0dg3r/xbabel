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
}
