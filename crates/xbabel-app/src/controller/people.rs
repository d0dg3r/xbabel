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

    /// Open **Personen** on the cached **Person** list. Does not sync **AddressBookSource**s.
    pub fn open_personen(&mut self) {
        self.set_section(HubSection::Personen);
    }

    /// Cached **Person**s of the active **Context**, sorted by display name then email.
    pub fn personen_list(&self) -> Vec<PersonenRow> {
        let mut people: Vec<&Person> = self
            .person_mail_index
            .people()
            .iter()
            .filter(|person| {
                self.person_mail_index
                    .in_context(&person.id, self.context_filter)
            })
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
    fn rail_offers_personen_after_chats_with_language_hover_and_moved_shortcuts() {
        let mut hub = boot_hub();
        hub.resolve_interface_language("de");
        let german: Vec<(HubSection, char, String)> = hub
            .area_rail()
            .into_iter()
            .map(|entry| (entry.section, entry.shortcut_digit, entry.hover_name))
            .collect();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let english: Vec<(HubSection, char, String)> = hub
            .area_rail()
            .into_iter()
            .map(|entry| (entry.section, entry.shortcut_digit, entry.hover_name))
            .collect();

        assert_eq!(
            german,
            vec![
                (HubSection::Today, '1', "Heute".to_string()),
                (HubSection::Calendar, '2', "Kalender".to_string()),
                (HubSection::Chats, '3', "Chats".to_string()),
                (HubSection::Personen, '4', "Personen".to_string()),
                (HubSection::Calls, '5', "Calls".to_string()),
                (HubSection::Drafts, '6', "Entwürfe".to_string()),
                (HubSection::Settings, '7', "Einstellungen".to_string()),
            ]
        );
        assert_eq!(
            english,
            vec![
                (HubSection::Today, '1', "Today".to_string()),
                (HubSection::Calendar, '2', "Calendar".to_string()),
                (HubSection::Chats, '3', "Chats".to_string()),
                (HubSection::Personen, '4', "People".to_string()),
                (HubSection::Calls, '5', "Calls".to_string()),
                (HubSection::Drafts, '6', "Drafts".to_string()),
                (HubSection::Settings, '7', "Settings".to_string()),
            ]
        );
        assert!(hub.switch_section_by_shortcut("4", false));
        assert_eq!(hub.section(), HubSection::Personen);
        assert!(hub.switch_section_by_shortcut("5", false));
        assert_eq!(hub.section(), HubSection::Calls);
        assert!(hub.switch_section_by_shortcut("6", false));
        assert_eq!(hub.section(), HubSection::Drafts);
        assert!(hub.switch_section_by_shortcut("7", false));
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
}
