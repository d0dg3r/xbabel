use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeedDialRow {
    pub id: String,
    pub label: String,
    pub target: String,
    pub account_id: AccountId,
    pub account_badge: String,
}

#[derive(Clone)]
pub(super) struct PendingDial {
    target: String,
    offers: Vec<AccountId>,
}

impl HubController {
    /// Stores the current target on one **Account** as a **SpeedDial**.
    pub fn save_speed_dial(
        &mut self,
        target: &str,
        account_id: &AccountId,
    ) -> Result<(), StoreError> {
        let target = target.trim();
        if target.is_empty() {
            return Err(StoreError::new(match self.interface_language {
                InterfaceLanguage::German => "Das Ziel fehlt.",
                InterfaceLanguage::English => "The target is missing.",
            }));
        }
        if !self
            .config
            .accounts
            .iter()
            .any(|account| &account.id == account_id)
        {
            return Err(StoreError::new(
                self.settings_account_not_found(account_id.0.as_str()),
            ));
        }
        let id = format!("sd-{}", self.config.speed_dials.len() + 1);
        self.config
            .speed_dials
            .push(xbabel_store::config::SpeedDialConfig {
                id,
                label: target.to_string(),
                target: target.to_string(),
                account_id: account_id.clone(),
            });
        self.persist_config()
    }

    /// Places a **SpeedDial** on its stored **Account** while that **Account** can still place it.
    pub fn place_speed_dial(&mut self, id: &str) -> Result<(), ProviderError> {
        let saved = self
            .config
            .speed_dials
            .iter()
            .find(|saved| saved.id == id)
            .cloned()
            .ok_or_else(|| {
                ProviderError::new(match self.interface_language {
                    InterfaceLanguage::German => "Diese Kurzwahl fehlt.",
                    InterfaceLanguage::English => "This speed dial is missing.",
                })
            })?;
        let offers = self.dial_account_offers(&saved.target);
        if !offers
            .iter()
            .any(|account_id| account_id == &saved.account_id)
        {
            return self.place_from_dial_field(&saved.target);
        }
        self.pending_dial = None;
        self.dial_notice = None;
        self.place_dial_on(&saved.target, &saved.account_id)
    }

    /// **SpeedDial**s stored on the Hub.
    pub fn speed_dials(&self) -> Vec<SpeedDialRow> {
        self.config
            .speed_dials
            .iter()
            .filter(|saved| self.speed_dial_in_active_context(saved))
            .map(|saved| SpeedDialRow {
                id: saved.id.clone(),
                label: saved.label.clone(),
                target: saved.target.clone(),
                account_id: saved.account_id.clone(),
                account_badge: self.account_display_name(&saved.account_id),
            })
            .collect()
    }

    /// While a SIP endpoint is set up: SIP is a preview without network and audio
    /// (claims-match-code 01).
    pub fn sip_preview_note(&self) -> Option<&'static str> {
        if self.config.sip_endpoints.is_empty() {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "SIP ist eine Vorschau: ohne Netz und ohne Ton",
            InterfaceLanguage::English => "SIP is a preview: no network and no audio",
        })
    }

    /// Place action in the active **InterfaceLanguage**.
    pub fn dial_place_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anrufen",
            InterfaceLanguage::English => "Call",
        }
    }

    /// Save action in the active **InterfaceLanguage**.
    pub fn dial_save_speed_dial_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kurzwahl speichern",
            InterfaceLanguage::English => "Save speed dial",
        }
    }

    /// Titles of the three Calls side cards (call, join meeting, speed dial) in the active
    /// **InterfaceLanguage**.
    pub fn calls_side_card_titles(&self) -> [&'static str; 3] {
        match self.interface_language {
            InterfaceLanguage::German => ["Anrufen", "Meeting beitreten", "Kurzwahl"],
            InterfaceLanguage::English => ["Call", "Join meeting", "Speed dial"],
        }
    }

    /// Accounts that can place `target` from the idle dial field.
    pub fn dial_account_offers(&self, target: &str) -> Vec<AccountId> {
        let target = target.trim();
        if target.is_empty() {
            return Vec::new();
        }
        if dial_target_is_phone(target) {
            return self
                .config
                .sip_endpoints
                .iter()
                .filter(|endpoint| endpoint.enabled && self.dial_context_active(endpoint.context))
                .map(|endpoint| endpoint.account_id.clone())
                .collect();
        }
        self.config
            .accounts
            .iter()
            .filter(|account| {
                self.dial_context_active(account.context)
                    && self.account_reaches_person(account, target)
            })
            .map(|account| account.id.clone())
            .collect()
    }

    /// Places when one **Account** matches. Several matches wait for a choice.
    pub fn place_from_dial_field(&mut self, target: &str) -> Result<(), ProviderError> {
        let offers = self.dial_account_offers(target);
        self.dial_notice = None;
        if offers.is_empty() {
            self.pending_dial = None;
            self.dial_notice = Some(self.dial_no_match_sentence());
            return Ok(());
        }
        if offers.len() > 1 {
            self.pending_dial = Some(PendingDial {
                target: target.to_string(),
                offers,
            });
            return Ok(());
        }
        self.pending_dial = None;
        let account_id = offers[0].clone();
        self.place_dial_on(target, &account_id)
    }

    /// The one call field of Calls: its text is the shared person search, so it lists directory
    /// **Person**s while typing, and the `Phone` button places a number, an email, or a name.
    pub fn place_from_call_field(&mut self) -> Result<(), ProviderError> {
        let target = self.search.shared_text().to_string();
        self.place_from_dial_field(&target)
    }

    /// Enter in the shared person field. It places only on idle Calls; on Chats the same field
    /// keeps searching.
    pub fn submit_call_field(&mut self) {
        if self.section() == HubSection::Calls && self.active_call_account().is_none() {
            let _ = self.place_from_call_field();
        }
    }

    /// Places the waiting dial on the chosen **Account**.
    pub fn choose_dial_account(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        let pending = self.pending_dial.clone().ok_or_else(|| {
            ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Kein Account wartet auf eine Wahl.",
                InterfaceLanguage::English => "No Account is waiting for a choice.",
            })
        })?;
        if !pending.offers.iter().any(|id| id == account_id) {
            return Err(ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Dieser Account kann den Anruf nicht starten.",
                InterfaceLanguage::English => "This Account cannot place the Call.",
            }));
        }
        self.place_dial_on(&pending.target, account_id)?;
        self.pending_dial = None;
        Ok(())
    }

    /// One sentence when the dial field matches nothing, in the active **InterfaceLanguage**.
    pub fn dial_field_sentence(&self) -> Option<String> {
        self.dial_notice.clone()
    }

    /// **Account**s waiting for a choice after a dial with more than one match.
    pub fn dial_account_choice(&self) -> Vec<AccountId> {
        self.pending_dial
            .as_ref()
            .map(|pending| pending.offers.clone())
            .unwrap_or_default()
    }

    fn place_dial_on(&mut self, target: &str, account_id: &AccountId) -> Result<(), ProviderError> {
        let target = target.trim();
        if dial_target_is_phone(target) {
            let missing = self.settings_sip_endpoint_missing();
            let endpoint_id = self
                .config
                .sip_endpoints
                .iter()
                .find(|endpoint| &endpoint.account_id == account_id)
                .map(|endpoint| endpoint.id.clone())
                .ok_or_else(|| ProviderError::new(missing.to_string()))?;
            return self.place_sip_call(&endpoint_id, target);
        }
        let missing = self.settings_conversation_missing();
        let conversation_id = self
            .cached_conversations
            .iter()
            .find(|chat| {
                &chat.account_id == account_id
                    && chat.kind == ConversationKind::Direct
                    && direct_reaches_target(chat, target)
            })
            .map(|chat| chat.id.clone())
            .ok_or_else(|| ProviderError::new(missing.to_string()))?;
        self.place_call(&conversation_id)
    }

    fn account_reaches_person(&self, account: &AccountConfig, target: &str) -> bool {
        if !self.account_can_place_person_call(account) {
            return false;
        }
        self.cached_conversations.iter().any(|chat| {
            chat.account_id == account.id
                && chat.kind == ConversationKind::Direct
                && direct_reaches_target(chat, target)
        })
    }

    fn account_can_place_person_call(&self, account: &AccountConfig) -> bool {
        self.dial_field_may_place(&account.id)
    }

    fn dial_no_match_sentence(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Account kann diesen Anruf starten.".to_string(),
            InterfaceLanguage::English => "No Account can place this Call.".to_string(),
        }
    }

    fn speed_dial_in_active_context(&self, saved: &xbabel_store::config::SpeedDialConfig) -> bool {
        self.config
            .accounts
            .iter()
            .find(|account| account.id == saved.account_id)
            .is_some_and(|account| self.dial_context_active(account.context))
    }

    fn dial_context_active(&self, context: ContextKind) -> bool {
        match self.context_filter {
            ContextFilter::All => true,
            ContextFilter::Work => context == ContextKind::Work,
            ContextFilter::Personal => context == ContextKind::Personal,
        }
    }
}

fn direct_reaches_target(chat: &ConversationSummary, target: &str) -> bool {
    if target.contains('@') {
        chat.direct_participant_email
            .as_deref()
            .is_some_and(|email| email.eq_ignore_ascii_case(target))
    } else {
        chat.title.eq_ignore_ascii_case(target)
    }
}

fn dial_target_is_phone(target: &str) -> bool {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("sip:") || lower.starts_with("sips:") {
        return trimmed.len() > 5;
    }
    let mut digits = 0;
    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            digits += 1;
            continue;
        }
        if ch.is_whitespace() || matches!(ch, '+' | '-' | '(' | ')' | '.') {
            continue;
        }
        return false;
    }
    digits > 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::SipTransport;
    use xbabel_store::SqliteHubStore;

    fn boot_mixed_accounts() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-work".into()),
                display_name: "Teams Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.add_sip_account(
            "SIP Arbeit",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("work sip");
        let personal = hub
            .add_sip_account(
                "SIP Privat",
                "sip:home.example.test",
                "2002",
                "pw",
                ContextKind::Personal,
                SipTransport::Udp,
            )
            .expect("personal sip");
        let disabled = hub
            .add_sip_account(
                "SIP Aus",
                "sip:off.example.test",
                "1002",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("disabled sip");
        hub.set_sip_endpoint_enabled(&disabled, false)
            .expect("disable");
        hub.set_context_filter(ContextFilter::Work);
        let _ = personal;
        hub
    }

    #[test]
    fn german_calls_cards_are_anrufen_meeting_beitreten_and_kurzwahl() {
        let hub = boot_mixed_accounts();
        assert_eq!(
            hub.calls_side_card_titles(),
            ["Anrufen", "Meeting beitreten", "Kurzwahl"]
        );
    }

    #[test]
    fn english_calls_cards_are_call_join_meeting_and_speed_dial() {
        let mut hub = boot_mixed_accounts();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(
            hub.calls_side_card_titles(),
            ["Call", "Join meeting", "Speed dial"]
        );
    }

    #[test]
    fn the_call_field_places_a_number_on_its_sip_account() {
        let mut hub = boot_mixed_accounts();
        hub.set_calls_people_search_text("+41 79 123 45 67");
        hub.place_from_call_field().expect("place");
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("sip-1")
        );
    }

    #[test]
    fn the_call_field_places_an_email_on_the_account_that_reaches_it() {
        let mut hub = boot_mixed_accounts();
        let mut ada = direct_chat("ada", "teams-work", ContextKind::Work, "Ada Lovelace");
        ada.direct_participant_email = Some("ada@example.com".into());
        hub.cached_conversations.push(ada);
        hub.note_live_session(AccountId("teams-work".into()), 9222);
        hub.attach_call_provider(Box::new(ReadyCall::idle(AccountId("teams-work".into()))));
        hub.set_calls_people_search_text("ada@example.com");
        hub.place_from_call_field().expect("place");
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("teams-work")
        );
    }

    #[test]
    fn the_call_field_lists_a_directory_person_from_the_same_text() {
        use xbabel_core::DirectoryPerson;
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        let mut hub = boot_mixed_accounts();
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(AccountId("teams-work".into()), Vec::new())
                .with_directory_hits(vec![DirectoryPerson {
                    id: "nia".into(),
                    account_id: AccountId("teams-work".into()),
                    display_name: "Nia".into(),
                    email: Some("nia@example.com".into()),
                }]),
        );
        hub.set_calls_people_search_text("Nia");
        let names: Vec<String> = hub
            .calls_people_rows()
            .into_iter()
            .filter_map(|row| match row {
                CallsPeopleRow::Directory {
                    directory_person, ..
                } => Some(directory_person.display_name),
                CallsPeopleRow::Person { .. } => None,
            })
            .collect();
        assert_eq!(names, vec!["Nia".to_string()]);
    }

    #[test]
    fn enter_in_the_call_field_on_calls_places_the_number() {
        let mut hub = boot_mixed_accounts();
        hub.set_section(HubSection::Calls);
        hub.set_calls_people_search_text("+41 79 123 45 67");
        hub.submit_call_field();
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("sip-1")
        );
    }

    #[test]
    fn enter_in_the_shared_field_on_chats_places_no_call() {
        let mut hub = boot_mixed_accounts();
        hub.set_section(HubSection::Chats);
        hub.set_calls_people_search_text("+41 79 123 45 67");
        hub.submit_call_field();
        assert!(hub.active_call_account().is_none());
    }

    #[test]
    fn the_calls_shell_paints_three_cards_with_icon_buttons_and_history_row_cards() {
        let calls = include_str!("../ui_calendar/calls.rs");
        let main = include_str!("../main.rs");
        for needle in [
            "calls_side_card_titles()",
            "place_from_call_field()",
            "LucideIcon::Phone,",
            "LucideIcon::LogIn",
            "speed_dials()",
            "obsidian_row_card(",
            "provider_micro_icon",
        ] {
            assert!(calls.contains(needle), "calls.rs misses {needle}");
        }
        assert!(!calls.contains("account_badge.clone()"));
        assert!(main.contains("submit_call_field()"));
        assert!(!main.contains("dial_input"));
    }

    #[test]
    fn phone_number_offers_only_enabled_sip_accounts_in_the_active_context() {
        let hub = boot_mixed_accounts();
        assert_eq!(
            hub.dial_account_offers("+41 79 123 45 67"),
            vec![AccountId("sip-1".into())]
        );
    }

    #[test]
    fn one_matching_account_places_the_call() {
        let mut hub = boot_mixed_accounts();
        hub.place_from_dial_field("+41 79 123 45 67")
            .expect("place");
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("sip-1")
        );
    }

    #[test]
    fn two_matching_accounts_wait_without_placing() {
        let mut hub = boot_mixed_accounts();
        hub.set_context_filter(ContextFilter::All);
        hub.place_from_dial_field("+41 79 123 45 67").expect("wait");
        assert!(hub.active_call_account().is_none());
        assert_eq!(
            hub.dial_account_choice(),
            vec![AccountId("sip-1".into()), AccountId("sip-2".into())]
        );
    }

    #[test]
    fn choosing_one_account_places_the_call_on_it() {
        let mut hub = boot_mixed_accounts();
        hub.set_context_filter(ContextFilter::All);
        hub.place_from_dial_field("+41 79 123 45 67").expect("wait");
        hub.choose_dial_account(&AccountId("sip-2".into()))
            .expect("choose");
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("sip-2")
        );
        assert!(hub.dial_account_choice().is_empty());
    }

    #[test]
    fn no_match_places_no_call_and_exposes_one_german_sentence() {
        let mut hub = boot_mixed_accounts();
        hub.place_from_dial_field("Niemand").expect("no match");
        assert!(hub.active_call_account().is_none());
        assert_eq!(
            hub.dial_field_sentence().as_deref(),
            Some("Kein Account kann diesen Anruf starten.")
        );
    }

    #[test]
    fn no_match_exposes_one_english_sentence() {
        let mut hub = boot_mixed_accounts();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        hub.place_from_dial_field("Niemand").expect("no match");
        assert_eq!(
            hub.dial_field_sentence().as_deref(),
            Some("No Account can place this Call.")
        );
    }

    #[test]
    fn saving_the_target_and_account_creates_a_speed_dial() {
        let mut hub = boot_mixed_accounts();
        hub.save_speed_dial("+41 79 123 45 67", &AccountId("sip-1".into()))
            .expect("save");
        let saved = hub.speed_dials();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].target, "+41 79 123 45 67");
        assert_eq!(saved[0].account_id, AccountId("sip-1".into()));
        assert_eq!(saved[0].account_badge, "SIP Arbeit");
    }

    #[test]
    fn using_a_speed_dial_places_the_call_on_its_account() {
        let mut hub = boot_mixed_accounts();
        hub.set_context_filter(ContextFilter::All);
        hub.save_speed_dial("+41 79 123 45 67", &AccountId("sip-2".into()))
            .expect("save");
        let id = hub.speed_dials()[0].id.clone();
        hub.place_speed_dial(&id).expect("place");
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("sip-2")
        );
        assert!(hub.dial_account_choice().is_empty());
    }

    #[test]
    fn a_disabled_speed_dial_account_uses_the_fresh_dial_rule() {
        let mut hub = boot_mixed_accounts();
        hub.set_context_filter(ContextFilter::All);
        hub.save_speed_dial("+41 79 123 45 67", &AccountId("sip-1".into()))
            .expect("save");
        let id = hub.speed_dials()[0].id.clone();
        hub.set_sip_endpoint_enabled("sip-ep-1", false)
            .expect("disable");
        hub.place_speed_dial(&id).expect("place");
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("sip-2")
        );
    }

    #[test]
    fn removing_an_account_drops_its_speed_dials_and_keeps_the_other() {
        let mut hub = boot_mixed_accounts();
        hub.set_context_filter(ContextFilter::All);
        hub.save_speed_dial("+41 79 123 45 67", &AccountId("sip-1".into()))
            .expect("save work");
        hub.save_speed_dial("+41 79 123 45 67", &AccountId("sip-2".into()))
            .expect("save personal");
        hub.remove_account(&AccountId("sip-1".into()))
            .expect("remove");
        let kept: Vec<_> = hub
            .config()
            .speed_dials
            .iter()
            .map(|saved| saved.account_id.0.clone())
            .collect();
        assert_eq!(kept, vec!["sip-2".to_string()]);
    }

    #[test]
    fn a_speed_dial_outside_the_active_context_is_hidden() {
        let mut hub = boot_mixed_accounts();
        hub.set_context_filter(ContextFilter::All);
        hub.save_speed_dial("Arbeit", &AccountId("sip-1".into()))
            .expect("save work");
        hub.save_speed_dial("Privat", &AccountId("sip-2".into()))
            .expect("save personal");
        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(
            hub.speed_dials()
                .into_iter()
                .map(|row| row.account_id.0)
                .collect::<Vec<_>>(),
            vec!["sip-1".to_string()]
        );
        assert_eq!(hub.config().speed_dials.len(), 2);
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(
            hub.speed_dials()
                .into_iter()
                .map(|row| row.target)
                .collect::<Vec<_>>(),
            vec!["Privat".to_string()]
        );
    }

    #[test]
    fn a_hub_backup_restores_speed_dials() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_sip_account(
            "SIP Arbeit",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
        hub.save_speed_dial("+41791234567", &AccountId("sip-1".into()))
            .expect("save");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("backup");
        let aside = dir.path().join("koffer.bin");
        hub.save_hub_backup_aside("Koffer", &aside).expect("aside");

        let restored_dir = tempfile::tempdir().expect("restored dir");
        let mut restored = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(restored_dir.path().join("config.toml")),
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot restored");
        restored
            .begin_hub_backup_import_from_file(&aside, "correct horse")
            .expect("unseal");
        restored.confirm_hub_backup_import().expect("confirm");
        assert_eq!(restored.config().speed_dials.len(), 1);
        assert_eq!(restored.config().speed_dials[0].target, "+41791234567");
        assert_eq!(
            restored.config().speed_dials[0].account_id,
            AccountId("sip-1".into())
        );
    }

    #[test]
    fn one_matching_person_places_the_call_on_that_account() {
        let mut hub = boot_mixed_accounts();
        hub.cached_conversations
            .push(direct_chat("ada", "teams-work", ContextKind::Work, "Ada"));
        hub.note_live_session(AccountId("teams-work".into()), 9222);
        hub.attach_call_provider(Box::new(ReadyCall {
            account_id: AccountId("teams-work".into()),
            state: Some(CallState::Connected),
        }));
        hub.place_from_dial_field("Ada").expect("place");
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("teams-work")
        );
    }

    #[test]
    fn placing_from_the_field_while_a_call_is_up_keeps_that_call() {
        let mut hub = boot_mixed_accounts();
        hub.place_from_dial_field("+41 79 123 45 67")
            .expect("first");
        let second = hub.place_from_dial_field("+41 79 000 00 00");
        assert!(second.is_err());
        assert_eq!(
            hub.active_call_account().map(|id| id.0.as_str()),
            Some("sip-1")
        );
    }

    #[test]
    fn name_offers_only_call_capable_accounts_that_reach_the_person() {
        let mut hub = boot_mixed_accounts();
        hub.config.accounts.push(AccountConfig {
            id: AccountId("teams-personal".into()),
            display_name: "Teams Privat".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Personal,
        });
        hub.config.accounts.push(AccountConfig {
            id: AccountId("teams-quiet".into()),
            display_name: "Teams Still".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        hub.cached_conversations.push(direct_chat(
            "ada-work",
            "teams-work",
            ContextKind::Work,
            "Ada",
        ));
        hub.cached_conversations.push(direct_chat(
            "ada-personal",
            "teams-personal",
            ContextKind::Personal,
            "Ada",
        ));
        hub.cached_conversations.push(direct_chat(
            "ada-quiet",
            "teams-quiet",
            ContextKind::Work,
            "Ada",
        ));
        hub.note_live_session(AccountId("teams-work".into()), 9222);
        hub.note_live_session(AccountId("teams-personal".into()), 9223);
        hub.note_live_session(AccountId("teams-quiet".into()), 9224);
        hub.attach_call_provider(Box::new(ReadyCall::idle(AccountId("teams-work".into()))));
        hub.attach_call_provider(Box::new(ReadyCall::idle(AccountId(
            "teams-personal".into(),
        ))));

        assert_eq!(
            hub.dial_account_offers("Ada"),
            vec![AccountId("teams-work".into())]
        );
    }

    #[test]
    fn email_offers_only_the_call_capable_account_that_reaches_that_address() {
        let mut hub = boot_mixed_accounts();
        hub.config.accounts.push(AccountConfig {
            id: AccountId("teams-titled".into()),
            display_name: "Teams Titel".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "ada".into(),
            account_id: AccountId("teams-work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "titled".into(),
            account_id: AccountId("teams-titled".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "ada@example.com".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.note_live_session(AccountId("teams-work".into()), 9222);
        hub.note_live_session(AccountId("teams-titled".into()), 9223);
        hub.attach_call_provider(Box::new(ReadyCall::idle(AccountId("teams-work".into()))));
        hub.attach_call_provider(Box::new(ReadyCall::idle(AccountId("teams-titled".into()))));

        assert_eq!(
            hub.dial_account_offers("Ada@Example.com"),
            vec![AccountId("teams-work".into())]
        );
    }

    fn direct_chat(
        id: &str,
        account_id: &str,
        context: ContextKind,
        title: &str,
    ) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: AccountId(account_id.into()),
            context,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    struct ReadyCall {
        account_id: AccountId,
        state: Option<CallState>,
    }

    impl ReadyCall {
        fn idle(account_id: AccountId) -> Self {
            Self {
                account_id,
                state: None,
            }
        }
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
        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }
}
