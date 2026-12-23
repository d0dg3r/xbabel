//! Babelfish «Entwürfe» rail: list / preview / discard / accept-prefill via `DraftStore`.

use super::*;
use xbabel_babelfish::{
    BabelfishError, BabelfishLlm, DraftTarget, FakeBabelfishLlm, OllamaHttpLlm,
    create_summary_draft, create_translate_draft,
};
use xbabel_core::{DraftProposal, DraftProposalKind};

impl HubController {
    fn open_thread_draft_target(
        &self,
        id_prefix: &str,
    ) -> Result<(DraftTarget, String), BabelfishError> {
        if !crate::babelfish::babelfish_actions_visible(&self.config) {
            return Err(BabelfishError::new("Babelfish ist deaktiviert"));
        }
        let thread = self
            .open_thread
            .as_ref()
            .ok_or_else(|| BabelfishError::new("Keine offene Conversation"))?;
        let conversation_id = thread.conversation_id.clone();
        let whitelist_text = thread
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let (context_id, account_id) = if let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|c| c.id == conversation_id)
        {
            (chat.context, chat.account_id.clone())
        } else if let Some(channel) = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == conversation_id)
        {
            (
                self.context_of_account(&channel.account_id),
                channel.account_id.clone(),
            )
        } else {
            return Err(BabelfishError::new(self.settings_conversation_missing()));
        };
        let target = DraftTarget {
            id: format!("{id_prefix}-{}", Utc::now().timestamp_millis()),
            context_id,
            account_id,
            conversation_id: Some(conversation_id),
        };
        Ok((target, whitelist_text))
    }

    fn babelfish_llm_from_config(config: &HubConfig) -> Box<dyn BabelfishLlm> {
        // Unit tests must never hit the network (Fake). Live Hub uses configured Ollama.
        if cfg!(test) {
            Box::new(FakeBabelfishLlm)
        } else {
            Box::new(OllamaHttpLlm::new(
                config.babelfish.ollama_base_url.clone(),
                config.babelfish.model.clone(),
            ))
        }
    }

    fn translate_lang<'a>(&'a self, lang_override: Option<&'a str>) -> &'a str {
        lang_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(self.config.babelfish.translate_default.as_str())
    }

    /// Summarise the open thread into a **DraftProposal** (Babelfish opt-in).
    pub fn summarize_open_thread(&mut self) -> Result<DraftProposal, BabelfishError> {
        let (target, whitelist_text) = self.open_thread_draft_target("draft-summary")?;
        let llm = Self::babelfish_llm_from_config(&self.config);
        create_summary_draft(&*llm, &mut *self.store, &target, &whitelist_text)
    }

    /// Translate the open thread into a **DraftProposal** (Babelfish opt-in).
    ///
    /// `lang_override` replaces Settings `translate_default` when `Some`.
    pub fn translate_open_thread(
        &mut self,
        lang_override: Option<&str>,
    ) -> Result<DraftProposal, BabelfishError> {
        let (target, whitelist_text) = self.open_thread_draft_target("draft-translate")?;
        let lang = self.translate_lang(lang_override).to_string();
        let llm = Self::babelfish_llm_from_config(&self.config);
        create_translate_draft(&*llm, &mut *self.store, &target, &whitelist_text, &lang)
    }

    fn selected_event_draft_target(
        &self,
        id_prefix: &str,
    ) -> Result<(DraftTarget, String), BabelfishError> {
        if !crate::babelfish::babelfish_actions_visible(&self.config) {
            return Err(BabelfishError::new("Babelfish ist deaktiviert"));
        }
        let event = self
            .selected_event()
            .ok_or_else(|| BabelfishError::new("Kein ausgewähltes Ereignis"))?;
        let mut parts = vec![event.title.clone()];
        if let Some(description) = event.description.as_ref().filter(|d| !d.is_empty()) {
            parts.push(description.clone());
        }
        if let Some(location) = event.location.as_ref().filter(|l| !l.is_empty()) {
            parts.push(location.clone());
        }
        let whitelist_text = parts.join("\n");
        let context_id = self.resolve_event_context(event);
        let account_id = event
            .source_accounts
            .first()
            .cloned()
            .ok_or_else(|| BabelfishError::new("Ereignis ohne Account"))?;
        let target = DraftTarget {
            id: format!("{id_prefix}-{}", Utc::now().timestamp_millis()),
            context_id,
            account_id,
            conversation_id: None,
        };
        Ok((target, whitelist_text))
    }

    /// Summarise the selected **UnifiedEvent** into a **DraftProposal** (Babelfish opt-in).
    pub fn summarize_selected_event(&mut self) -> Result<DraftProposal, BabelfishError> {
        let (target, whitelist_text) = self.selected_event_draft_target("draft-summary")?;
        let llm = Self::babelfish_llm_from_config(&self.config);
        create_summary_draft(&*llm, &mut *self.store, &target, &whitelist_text)
    }

    /// Translate the selected **UnifiedEvent** into a **DraftProposal** (Babelfish opt-in).
    pub fn translate_selected_event(
        &mut self,
        lang_override: Option<&str>,
    ) -> Result<DraftProposal, BabelfishError> {
        let (target, whitelist_text) = self.selected_event_draft_target("draft-translate")?;
        let lang = self.translate_lang(lang_override).to_string();
        let llm = Self::babelfish_llm_from_config(&self.config);
        create_translate_draft(&*llm, &mut *self.store, &target, &whitelist_text, &lang)
    }

    /// Drafts visible under the active **Context** filter (Work / Personal / All).
    pub fn list_drafts_for_active_context(&self) -> Result<Vec<DraftProposal>, StoreError> {
        match self.context_filter {
            ContextFilter::All => {
                let mut drafts = self.store.list_drafts_by_context(ContextKind::Work)?;
                drafts.extend(self.store.list_drafts_by_context(ContextKind::Personal)?);
                Ok(drafts)
            }
            ContextFilter::Work => self.store.list_drafts_by_context(ContextKind::Work),
            ContextFilter::Personal => self.store.list_drafts_by_context(ContextKind::Personal),
        }
    }

    /// Badge count for the «Entwürfe» rail (= drafts for the active **Context**).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn drafts_badge_count(&self) -> Result<usize, StoreError> {
        Ok(self.list_drafts_for_active_context()?.len())
    }

    /// Discard a **DraftProposal** via the shared `DraftStore` (delete from SQLite).
    pub fn discard_draft(&mut self, id: &str) -> Result<(), StoreError> {
        self.store.discard_draft(id)?;
        if self.selected_draft_id.as_deref() == Some(id) {
            self.selected_draft_id = None;
        }
        Ok(())
    }

    /// Whether the «Entwürfe» rail should appear (Babelfish opt-in).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn drafts_rail_visible(&self) -> bool {
        crate::babelfish::babelfish_actions_visible(&self.config)
    }

    pub fn select_draft(&mut self, id: Option<&str>) {
        self.selected_draft_id = id.map(str::to_string);
    }

    pub fn selected_draft_id(&self) -> Option<&str> {
        self.selected_draft_id.as_deref()
    }

    /// Body preview for the selected draft (if still present under the active **Context**).
    pub fn selected_draft_preview(&self) -> Result<Option<String>, StoreError> {
        let Some(id) = self.selected_draft_id.as_deref() else {
            return Ok(None);
        };
        Ok(self
            .list_drafts_for_active_context()?
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.body))
    }

    /// Accept a draft: prefill Composer (`ChatReply`) or Event-Editor (calendar kinds).
    /// Never calls `send_text` or calendar write; discards the draft after successful prefill.
    pub fn accept_draft(&mut self, id: &str) -> Result<(), StoreError> {
        let draft = self
            .list_drafts_for_active_context()?
            .into_iter()
            .find(|d| d.id == id)
            .ok_or_else(|| StoreError::new(format!("Draft not found: {id}")))?;

        match draft.kind {
            DraftProposalKind::ChatReply => {
                // Prefill only the draft's own Conversation, once it is open (audit B7).
                let missing = || StoreError::new(self.drafts_conversation_missing());
                let conversation_id = draft.conversation_id.as_deref().ok_or_else(missing)?;
                let owner = self.open_row_owner(conversation_id).ok_or_else(missing)?;
                self.open_conversation(conversation_id)
                    .map_err(|_| StoreError::new(self.drafts_conversation_missing()))?;
                self.composer_prefill = Some(ComposerPrefill {
                    conversation_id: draft.conversation_id.clone(),
                    body: draft.body.clone(),
                });
                self.event_editor_prefill = None;
                self.set_section(match Some(owner) {
                    Some(HubSection::Groups) => HubSection::Groups,
                    _ => HubSection::Chats,
                });
            }
            DraftProposalKind::CalendarCreate | DraftProposalKind::CalendarUpdate => {
                let start = draft
                    .start_epoch_secs
                    .unwrap_or_else(|| Local::now().timestamp());
                let end = draft.end_epoch_secs.unwrap_or(start + 3_600);
                self.event_editor_prefill = Some(EventEditorPrefill {
                    event_id: draft.event_id.clone(),
                    title: draft.title.clone().unwrap_or_default(),
                    start_epoch_secs: start,
                    end_epoch_secs: end,
                    description: draft.description.clone(),
                    location: draft.location.clone(),
                    attendee_email: None,
                });
                self.composer_prefill = None;
                self.set_section(HubSection::Calendar);
            }
        }

        self.store.discard_draft(id)?;
        if self.selected_draft_id.as_deref() == Some(id) {
            self.selected_draft_id = None;
        }
        Ok(())
    }

    /// Take Composer prefill once the UI has applied it to the input.
    pub fn take_composer_prefill(&mut self) -> Option<ComposerPrefill> {
        self.composer_prefill.take()
    }

    /// Take Event-Editor prefill once the UI has applied it to the editor.
    pub fn take_event_editor_prefill(&mut self) -> Option<EventEditorPrefill> {
        self.event_editor_prefill.take()
    }

    pub fn drafts_preview_title(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Vorschau",
            InterfaceLanguage::English => "Preview",
        }
    }
    pub fn drafts_preview_prompt(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Wähle einen Entwurf für die Vorschau.",
            InterfaceLanguage::English => "Choose a draft to preview.",
        }
    }
    pub fn drafts_context_filter(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gefiltert nach aktivem Kontext",
            InterfaceLanguage::English => "Filtered by the active Context",
        }
    }
    pub fn draft_kind_label(&self, kind: DraftProposalKind) -> &'static str {
        match (self.interface_language, kind) {
            (InterfaceLanguage::German, DraftProposalKind::ChatReply) => "Chat-Antwort",
            (InterfaceLanguage::English, DraftProposalKind::ChatReply) => "Chat reply",
            (InterfaceLanguage::German, DraftProposalKind::CalendarCreate) => "Termin erstellen",
            (InterfaceLanguage::English, DraftProposalKind::CalendarCreate) => "Create event",
            (InterfaceLanguage::German, DraftProposalKind::CalendarUpdate) => {
                "Termin aktualisieren"
            }
            (InterfaceLanguage::English, DraftProposalKind::CalendarUpdate) => "Update event",
        }
    }
    pub fn drafts_discard(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verwerfen",
            InterfaceLanguage::English => "Discard",
        }
    }
    /// A chat **DraftProposal** whose **Conversation** does not open.
    pub fn drafts_conversation_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Die Conversation dieses Entwurfs lässt sich nicht öffnen",
            InterfaceLanguage::English => "This draft's Conversation does not open",
        }
    }
    pub fn drafts_accept(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Annehmen",
            InterfaceLanguage::English => "Accept",
        }
    }
    pub fn drafts_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Entwürfe",
            InterfaceLanguage::English => "Drafts",
        }
    }
}

/// Nav label for the «Entwürfe» rail, including badge count when non-zero.
#[cfg_attr(not(test), allow(dead_code))]
pub fn drafts_rail_label(count: usize) -> String {
    format!("Entwürfe ({count})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{
        AccountId, ChatLine, ChatProvider, ContextFilter, ContextKind, ConversationKind,
        ConversationSummary, DraftProposal, DraftProposalKind, ProviderError, ProviderKind,
        SessionHealth,
    };
    use xbabel_store::{AccountConfig, DraftStore, HubConfig, SqliteHubStore};

    #[test]
    fn english_drafts_heading_is_drafts() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.drafts_heading(), "Drafts");
    }

    #[test]
    fn german_drafts_heading_is_entwuerfe() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.drafts_heading(), "Entwürfe");
    }

    #[test]
    fn english_drafts_accept_is_accept() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.drafts_accept(), "Accept");
    }

    #[test]
    fn german_drafts_accept_is_annehmen() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.drafts_accept(), "Annehmen");
    }

    #[test]
    fn english_drafts_discard_is_discard() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.drafts_discard(), "Discard");
    }

    #[test]
    fn german_drafts_discard_is_verwerfen() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.drafts_discard(), "Verwerfen");
    }

    #[test]
    fn english_chat_reply_draft_is_a_chat_reply() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.draft_kind_label(DraftProposalKind::ChatReply),
            "Chat reply"
        );
    }

    #[test]
    fn german_chat_reply_draft_is_a_chat_antwort() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.draft_kind_label(DraftProposalKind::ChatReply),
            "Chat-Antwort"
        );
    }

    #[test]
    fn english_calendar_create_draft_is_create_event() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.draft_kind_label(DraftProposalKind::CalendarCreate),
            "Create event"
        );
    }

    #[test]
    fn english_calendar_update_draft_is_update_event() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.draft_kind_label(DraftProposalKind::CalendarUpdate),
            "Update event"
        );
    }

    #[test]
    fn english_drafts_are_filtered_by_the_active_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.drafts_context_filter(),
            "Filtered by the active Context"
        );
    }

    #[test]
    fn german_drafts_are_filtered_by_the_active_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.drafts_context_filter(),
            "Gefiltert nach aktivem Kontext"
        );
    }

    #[test]
    fn english_draft_preview_asks_for_a_draft() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.drafts_preview_prompt(), "Choose a draft to preview.");
    }

    #[test]
    fn german_draft_preview_asks_for_a_draft() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.drafts_preview_prompt(),
            "Wähle einen Entwurf für die Vorschau."
        );
    }

    #[test]
    fn german_draft_preview_title_is_vorschau() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.drafts_preview_title(), "Vorschau");
    }

    #[test]
    fn english_draft_preview_title_is_preview() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.drafts_preview_title(), "Preview");
    }

    fn sample_draft(id: &str, context_id: ContextKind, body: &str) -> DraftProposal {
        DraftProposal {
            id: id.into(),
            kind: DraftProposalKind::ChatReply,
            context_id,
            account_id: AccountId("acc-1".into()),
            conversation_id: Some("conv-1".into()),
            body: body.into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        }
    }

    fn boot_with_drafts(drafts: &[DraftProposal]) -> HubController {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        for draft in drafts {
            store.create_draft(draft).expect("seed draft");
        }
        HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
    }

    #[test]
    fn lists_drafts_for_active_context_only() {
        let mut hub = boot_with_drafts(&[
            sample_draft("draft-work", ContextKind::Work, "Work body"),
            sample_draft("draft-personal", ContextKind::Personal, "Personal body"),
        ]);
        hub.set_context_filter(ContextFilter::Work);

        let listed = hub.list_drafts_for_active_context().expect("list drafts");

        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "draft-work");
        assert_eq!(listed[0].body, "Work body");
    }

    #[test]
    fn drafts_badge_count_matches_active_context_list() {
        let mut hub = boot_with_drafts(&[
            sample_draft("draft-work-a", ContextKind::Work, "A"),
            sample_draft("draft-work-b", ContextKind::Work, "B"),
            sample_draft("draft-personal", ContextKind::Personal, "P"),
        ]);
        hub.set_context_filter(ContextFilter::Work);

        assert_eq!(hub.drafts_badge_count().expect("badge"), 2);
    }

    #[test]
    fn drafts_rail_badge_counts_pending_drafts_of_the_active_context() {
        let mut hub = boot_with_drafts(&[
            sample_draft("draft-work-a", ContextKind::Work, "A"),
            sample_draft("draft-work-b", ContextKind::Work, "B"),
            sample_draft("draft-personal", ContextKind::Personal, "P"),
        ]);
        hub.set_context_filter(ContextFilter::Work);

        let drafts = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Drafts)
            .expect("drafts rail");
        assert_eq!(drafts.unread_count, Some(2));
    }

    #[test]
    fn discard_draft_removes_it_from_active_context_list() {
        let mut hub = boot_with_drafts(&[
            sample_draft("draft-keep", ContextKind::Work, "keep"),
            sample_draft("draft-gone", ContextKind::Work, "gone"),
        ]);
        hub.set_context_filter(ContextFilter::Work);

        hub.discard_draft("draft-gone").expect("discard");

        let listed = hub
            .list_drafts_for_active_context()
            .expect("list after discard");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "draft-keep");
        assert_eq!(hub.drafts_badge_count().expect("badge"), 1);
    }

    #[test]
    fn drafts_rail_hidden_when_babelfish_disabled() {
        let hub = boot_with_drafts(&[]);
        assert!(!hub.drafts_rail_visible());
    }

    #[test]
    fn drafts_rail_visible_when_babelfish_enabled() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            babelfish: xbabel_store::BabelfishConfig {
                enabled: true,
                ..xbabel_store::BabelfishConfig::default()
            },
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!(hub.drafts_rail_visible());
    }

    #[test]
    fn select_draft_exposes_preview_body() {
        let mut hub = boot_with_drafts(&[sample_draft(
            "draft-preview",
            ContextKind::Work,
            "Preview me",
        )]);
        hub.set_context_filter(ContextFilter::Work);

        hub.select_draft(Some("draft-preview"));

        let preview = hub.selected_draft_preview().expect("preview");
        assert_eq!(preview.as_deref(), Some("Preview me"));
    }

    #[test]
    fn drafts_rail_label_includes_badge_when_count_nonzero() {
        assert_eq!(super::drafts_rail_label(3), "Entwürfe (3)");
    }

    struct FakeChat {
        account_id: AccountId,
        conversations: Vec<ConversationSummary>,
        messages: Vec<ChatLine>,
    }

    impl ChatProvider for FakeChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }
        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(self.conversations.clone())
        }
        fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(self.messages.clone())
        }
        fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    fn babelfish_enabled_config() -> HubConfig {
        HubConfig {
            babelfish: xbabel_store::BabelfishConfig {
                enabled: true,
                ..xbabel_store::BabelfishConfig::default()
            },
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        }
    }

    fn hub_with_open_thread(body: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub =
            HubController::boot(babelfish_enabled_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(
            crate::controller::tests::instant_pair::InstantPair::new(FakeChat {
                account_id: AccountId("teams:org:1".into()),
                conversations: vec![ConversationSummary {
                    id: "ada".into(),
                    account_id: AccountId("teams:org:1".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: body.into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
                messages: vec![ChatLine {
                    links: Vec::new(),
                    id: "m1".into(),
                    body: body.into(),
                    parts: Vec::new(),
                    edited: false,
                    edit_locked: false,
                    own_text: None,
                    delete_locked: false,
                    deleted: false,
                    from_self: false,
                    sender_id: None,
                    sender_name: None,
                    sent_epoch_secs: None,
                }],
            }),
        ));
        hub.refresh_live_inbox();
        hub.open_conversation("ada").expect("open");
        hub.settle_open_history();
        hub.set_context_filter(ContextFilter::Work);
        hub
    }

    #[test]
    fn summarize_open_thread_writes_draft_visible_in_entwuerfe() {
        let mut hub = hub_with_open_thread("Alice: ship Friday");

        let draft = hub.summarize_open_thread().expect("summarize");

        assert_eq!(draft.body, "[fake-summary] Alice: ship Friday");
        assert_eq!(draft.context_id, ContextKind::Work);
        assert_eq!(draft.conversation_id.as_deref(), Some("ada"));
        let listed = hub.list_drafts_for_active_context().expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].body, "[fake-summary] Alice: ship Friday");
    }

    #[test]
    fn summarise_open_channel_writes_a_draft() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub =
            HubController::boot(babelfish_enabled_config(), Box::new(store)).expect("boot");
        hub.cached_channels.push(xbabel_core::ChannelSummary {
            id: "ops".into(),
            account_id: AccountId("teams:org:1".into()),
            title: "Ops".into(),
            unread_count: 0,
            latest_line: "Deploy landed".into(),
            team_id: None,
            image: None,
        });
        hub.open_thread = Some(super::super::chats::OpenThread {
            conversation_id: "ops".into(),
            lines: vec![ChatLine::plain("m1", "Deploy landed")],
        });
        hub.set_section(HubSection::Channels);
        hub.set_context_filter(ContextFilter::Work);

        let draft = hub.summarize_open_thread().expect("summarise");

        assert_eq!(draft.body, "[fake-summary] Deploy landed");
        assert_eq!(draft.conversation_id.as_deref(), Some("ops"));
        assert_eq!(draft.context_id, ContextKind::Work);
    }

    #[test]
    fn translate_open_channel_writes_a_draft() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub =
            HubController::boot(babelfish_enabled_config(), Box::new(store)).expect("boot");
        hub.cached_channels.push(xbabel_core::ChannelSummary {
            id: "ops".into(),
            account_id: AccountId("teams:org:1".into()),
            title: "Ops".into(),
            unread_count: 0,
            latest_line: "Deploy landed".into(),
            team_id: None,
            image: None,
        });
        hub.open_thread = Some(super::super::chats::OpenThread {
            conversation_id: "ops".into(),
            lines: vec![ChatLine::plain("m1", "Deploy landed")],
        });
        hub.set_section(HubSection::Channels);
        hub.set_context_filter(ContextFilter::Work);

        let draft = hub.translate_open_thread(None).expect("translate");

        assert_eq!(draft.body, "[fake-translate:de-CH] Deploy landed");
        assert_eq!(draft.conversation_id.as_deref(), Some("ops"));
    }

    #[test]
    fn translate_open_thread_writes_draft_using_translate_default() {
        let mut hub = hub_with_open_thread("Ship on Friday");

        let draft = hub.translate_open_thread(None).expect("translate");

        assert_eq!(draft.body, "[fake-translate:de-CH] Ship on Friday");
        let listed = hub.list_drafts_for_active_context().expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].body, "[fake-translate:de-CH] Ship on Friday");
    }

    #[test]
    fn summarize_open_thread_rejects_when_babelfish_disabled() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: AccountId("teams:org:1".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            messages: vec![ChatLine {
                links: Vec::new(),
                id: "m1".into(),
                body: "hi".into(),
                parts: Vec::new(),
                edited: false,
                edit_locked: false,
                own_text: None,
                delete_locked: false,
                deleted: false,
                from_self: false,
                sender_id: None,
                sender_name: None,
                sent_epoch_secs: None,
            }],
        }));
        hub.refresh_live_inbox();
        hub.open_conversation("ada").expect("open");

        let err = hub.summarize_open_thread().expect_err("must reject");
        assert_eq!(err.message, "Babelfish ist deaktiviert");
        assert!(
            hub.list_drafts_for_active_context()
                .expect("list")
                .is_empty()
        );
    }

    #[test]
    fn summarize_selected_event_writes_draft_visible_in_entwuerfe() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub =
            HubController::boot(babelfish_enabled_config(), Box::new(store)).expect("boot");
        hub.cached_events.push(UnifiedEvent {
            id: "ev-1".into(),
            title: "Sprint Review".into(),
            description: Some("Demo the Babelfish rail".into()),
            source_accounts: vec![AccountId("teams:org:1".into())],
            ..UnifiedEvent::default()
        });
        hub.select_event("ev-1");
        hub.set_context_filter(ContextFilter::Work);

        let draft = hub.summarize_selected_event().expect("summarize event");

        assert_eq!(
            draft.body,
            "[fake-summary] Sprint Review\nDemo the Babelfish rail"
        );
        assert_eq!(draft.context_id, ContextKind::Work);
        assert_eq!(draft.account_id, AccountId("teams:org:1".into()));
        let listed = hub.list_drafts_for_active_context().expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(
            listed[0].body,
            "[fake-summary] Sprint Review\nDemo the Babelfish rail"
        );
    }

    #[test]
    fn translate_selected_event_writes_draft_using_translate_default() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub =
            HubController::boot(babelfish_enabled_config(), Box::new(store)).expect("boot");
        hub.cached_events.push(UnifiedEvent {
            id: "ev-2".into(),
            title: "Kickoff".into(),
            description: Some("Welcome aboard".into()),
            source_accounts: vec![AccountId("teams:org:1".into())],
            ..UnifiedEvent::default()
        });
        hub.select_event("ev-2");
        hub.set_context_filter(ContextFilter::Work);

        let draft = hub.translate_selected_event(None).expect("translate event");

        assert_eq!(draft.body, "[fake-translate:de-CH] Kickoff\nWelcome aboard");
        let listed = hub.list_drafts_for_active_context().expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(
            listed[0].body,
            "[fake-translate:de-CH] Kickoff\nWelcome aboard"
        );
    }

    #[test]
    fn accept_calendar_create_draft_prefills_event_editor_only() {
        let draft = DraftProposal {
            id: "draft-cal".into(),
            kind: DraftProposalKind::CalendarCreate,
            context_id: ContextKind::Work,
            account_id: AccountId("acc-1".into()),
            conversation_id: None,
            body: "Propose dentist".into(),
            event_id: None,
            title: Some("Dentist".into()),
            start_epoch_secs: Some(1_700_001_000),
            end_epoch_secs: Some(1_700_004_600),
            description: Some("Bring x-rays".into()),
            location: Some("Zurich".into()),
        };
        let mut hub = boot_with_drafts(&[draft]);
        hub.set_context_filter(ContextFilter::Work);
        let events_before = hub.visible_events().len();

        hub.accept_draft("draft-cal").expect("accept");

        let prefill = hub
            .take_event_editor_prefill()
            .expect("event editor prefill");
        assert_eq!(prefill.title, "Dentist");
        assert_eq!(prefill.start_epoch_secs, 1_700_001_000);
        assert_eq!(prefill.end_epoch_secs, 1_700_004_600);
        assert_eq!(prefill.description.as_deref(), Some("Bring x-rays"));
        assert_eq!(prefill.location.as_deref(), Some("Zurich"));
        assert!(prefill.event_id.is_none());
        assert!(hub.take_composer_prefill().is_none());
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(hub.visible_events().len(), events_before);
        assert!(
            hub.list_drafts_for_active_context()
                .expect("list after accept")
                .is_empty()
        );
    }

    #[test]
    fn accepting_a_calendar_draft_leaves_today_with_nothing_selected() {
        let draft = DraftProposal {
            id: "draft-cal".into(),
            kind: DraftProposalKind::CalendarCreate,
            context_id: ContextKind::Work,
            account_id: AccountId("acc-1".into()),
            conversation_id: None,
            body: "Propose dentist".into(),
            event_id: None,
            title: Some("Dentist".into()),
            start_epoch_secs: Some(1_700_001_000),
            end_epoch_secs: Some(1_700_004_600),
            description: None,
            location: None,
        };
        let mut hub = boot_with_drafts(&[draft]);
        hub.cached_events.push(UnifiedEvent {
            id: "planung".into(),
            title: "Planung".into(),
            ..UnifiedEvent::default()
        });
        hub.select_event("planung");
        hub.set_context_filter(ContextFilter::Work);

        hub.accept_draft("draft-cal").expect("accept");

        assert_eq!(hub.section(), HubSection::Calendar);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn accept_calendar_update_draft_prefills_event_editor_with_event_id() {
        let draft = DraftProposal {
            id: "draft-cal-upd".into(),
            kind: DraftProposalKind::CalendarUpdate,
            context_id: ContextKind::Work,
            account_id: AccountId("acc-1".into()),
            conversation_id: None,
            body: "Move standup".into(),
            event_id: Some("ev-standup".into()),
            title: Some("Standup".into()),
            start_epoch_secs: Some(1_700_010_000),
            end_epoch_secs: Some(1_700_013_600),
            description: None,
            location: None,
        };
        let mut hub = boot_with_drafts(&[draft]);
        hub.set_context_filter(ContextFilter::Work);

        hub.accept_draft("draft-cal-upd").expect("accept");

        let prefill = hub
            .take_event_editor_prefill()
            .expect("event editor prefill");
        assert_eq!(prefill.event_id.as_deref(), Some("ev-standup"));
        assert_eq!(prefill.title, "Standup");
        assert!(hub.take_composer_prefill().is_none());
        assert_eq!(hub.section(), HubSection::Calendar);
    }

    #[test]
    fn accepting_a_group_chat_draft_opens_that_conversation_on_groups() {
        let draft = DraftProposal {
            id: "draft-group".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: AccountId("teams:org:1".into()),
            conversation_id: Some("group-1".into()),
            body: "See you there".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store.create_draft(&draft).expect("seed draft");
        let mut hub =
            HubController::boot(babelfish_enabled_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            conversations: vec![ConversationSummary {
                id: "group-1".into(),
                account_id: AccountId("teams:org:1".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Group,
                title: "Launch".into(),
                unread_count: 0,
                latest_line: "agenda".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            messages: vec![ChatLine {
                links: Vec::new(),
                id: "m1".into(),
                body: "agenda".into(),
                parts: Vec::new(),
                edited: false,
                edit_locked: false,
                own_text: None,
                delete_locked: false,
                deleted: false,
                from_self: false,
                sender_id: None,
                sender_name: None,
                sent_epoch_secs: None,
            }],
        }));
        hub.refresh_live_inbox();
        hub.set_context_filter(ContextFilter::Work);
        hub.set_section(HubSection::Drafts);

        hub.accept_draft("draft-group").expect("accept");

        assert_eq!(hub.section(), HubSection::Groups);
        assert_eq!(
            hub.open_thread().map(|open| open.conversation_id.as_str()),
            Some("group-1")
        );
        assert!(hub.take_event_editor_prefill().is_none());
    }

    #[test]
    fn accepting_a_direct_chat_draft_opens_that_conversation_on_chats() {
        let draft = DraftProposal {
            id: "draft-direct".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: AccountId("teams:org:1".into()),
            conversation_id: Some("ada".into()),
            body: "On my way".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        };
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store.create_draft(&draft).expect("seed draft");
        let mut hub =
            HubController::boot(babelfish_enabled_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: AccountId("teams:org:1".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            messages: vec![ChatLine {
                links: Vec::new(),
                id: "m1".into(),
                body: "hi".into(),
                parts: Vec::new(),
                edited: false,
                edit_locked: false,
                own_text: None,
                delete_locked: false,
                deleted: false,
                from_self: false,
                sender_id: None,
                sender_name: None,
                sent_epoch_secs: None,
            }],
        }));
        hub.refresh_live_inbox();
        hub.set_context_filter(ContextFilter::Work);
        hub.set_section(HubSection::Drafts);

        hub.accept_draft("draft-direct").expect("accept");

        assert_eq!(hub.section(), HubSection::Chats);
        assert_eq!(
            hub.open_thread().map(|open| open.conversation_id.as_str()),
            Some("ada")
        );
        let prefill = hub.take_composer_prefill().expect("composer prefill");
        assert_eq!(prefill.body, "On my way");
        assert!(hub.take_event_editor_prefill().is_none());
    }
}

#[cfg(test)]
#[path = "drafts_accept_tests.rs"]
mod accept_tests;
