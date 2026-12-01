use super::*;

pub use xbabel_core::InterfaceLanguage;

/// Visible copy for the **InterfaceLanguage** control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceLanguageControl {
    pub label: String,
    pub german_option: String,
    pub english_option: String,
}

impl HubController {
    /// Resolves the active **InterfaceLanguage**.
    ///
    /// A saved choice wins. Otherwise a system code that starts with `de` selects German, and every other code selects English.
    pub fn resolve_interface_language(&mut self, system_language: &str) {
        self.interface_language = if let Some(saved) = self.config.interface_language {
            saved
        } else if system_language.starts_with("de") {
            InterfaceLanguage::German
        } else {
            InterfaceLanguage::English
        };
    }

    pub fn interface_language(&self) -> InterfaceLanguage {
        self.interface_language
    }

    /// Copy for the language control in the active **InterfaceLanguage**.
    pub fn interface_language_control(&self) -> InterfaceLanguageControl {
        let (label, german_option, english_option) = match self.interface_language {
            InterfaceLanguage::German => ("Sprache", "Deutsch", "Englisch"),
            InterfaceLanguage::English => ("Language", "German", "English"),
        };
        InterfaceLanguageControl {
            label: label.into(),
            german_option: german_option.into(),
            english_option: english_option.into(),
        }
    }

    pub fn set_interface_language(
        &mut self,
        language: InterfaceLanguage,
    ) -> Result<(), StoreError> {
        self.interface_language = language;
        self.config.interface_language = Some(language);
        self.persist_config()
    }

    pub fn areas_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "BEREICHE",
            InterfaceLanguage::English => "AREAS",
        }
    }

    pub fn settings_rail_label(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Accounts & Einstellungen",
            InterfaceLanguage::English => "Accounts & Settings",
        }
        .into()
    }

    /// Remove-account button in the active **InterfaceLanguage**.
    pub fn settings_delete_account(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Konto löschen",
            InterfaceLanguage::English => "Delete account",
        }
    }

    /// Empty calendar-source list in the active **InterfaceLanguage**.
    pub fn settings_empty_sources(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Noch keine Quellen konfiguriert.",
            InterfaceLanguage::English => "No sources configured yet.",
        }
    }

    /// Rail line that counts calendar sources.
    pub fn rail_source_count(&self, total: usize, active: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Quellen: {total} ({active} aktiv)"),
            InterfaceLanguage::English => format!("Sources: {total} ({active} active)"),
        }
    }

    /// Rail button that opens the command palette.
    pub fn palette_rail_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Suche / Befehle (Ctrl+K)",
            InterfaceLanguage::English => "Search / commands (Ctrl+K)",
        }
    }

    /// Rail heading above the context filters.
    pub fn context_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "KONTEXT",
            InterfaceLanguage::English => "CONTEXT",
        }
    }

    /// Context filter the rail shows, in the active **InterfaceLanguage**.
    pub fn context_filter_label(&self, filter: ContextFilter) -> &'static str {
        match filter {
            ContextFilter::All => match self.interface_language {
                InterfaceLanguage::German => "Alle",
                InterfaceLanguage::English => "All",
            },
            ContextFilter::Work => self.calendar_context_work(),
            ContextFilter::Personal => self.calendar_context_personal(),
        }
    }

    /// On/off switch in the active **InterfaceLanguage**.
    pub fn settings_switch_label(&self, enabled: bool) -> &'static str {
        match (self.interface_language, enabled) {
            (InterfaceLanguage::English, true) => "On",
            (InterfaceLanguage::English, false) => "Off",
            (InterfaceLanguage::German, true) => "An",
            (InterfaceLanguage::German, false) => "Aus",
        }
    }

    /// Save button in the active **InterfaceLanguage**.
    pub fn settings_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Speichern",
            InterfaceLanguage::English => "Save",
        }
    }

    /// Settings failure the user can see, in the active **InterfaceLanguage**.
    pub fn visible_failure(&self, message: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Fehler: {message}"),
            InterfaceLanguage::English => format!("Error: {message}"),
        }
    }

    /// Stage status the user can see, in the active **InterfaceLanguage**.
    pub fn visible_notice(&self, message: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Hinweis: {message}"),
            InterfaceLanguage::English => format!("Notice: {message}"),
        }
    }

    /// Title of the open Hub section in the active **InterfaceLanguage**.
    pub fn section_heading(&self) -> String {
        match self.section {
            HubSection::Today => self.today_heading().into(),
            HubSection::Calendar => self.calendar_heading().into(),
            HubSection::Chats => self.chats_heading().into(),
            HubSection::Calls => self.calls_heading().into(),
            HubSection::Drafts => self.drafts_heading().into(),
            HubSection::Settings => self.settings_rail_label(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn english_settings_delete_account_is_delete_account() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_delete_account(), "Delete account");
    }

    #[test]
    fn english_settings_empty_sources_says_none_are_configured() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_empty_sources(), "No sources configured yet.");
    }

    #[test]
    fn english_rail_counts_calendar_sources() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.rail_source_count(2, 1), "Sources: 2 (1 active)");
    }

    #[test]
    fn english_palette_rail_label_names_search_and_commands() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_rail_label(), "Search / commands (Ctrl+K)");
    }

    #[test]
    fn english_context_heading_is_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.context_heading(), "CONTEXT");
    }

    #[test]
    fn english_context_filter_all_is_all() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.context_filter_label(ContextFilter::All), "All");
    }

    #[test]
    fn english_settings_switch_says_off_when_disabled() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_switch_label(false), "Off");
    }

    #[test]
    fn english_settings_switch_says_on_when_enabled() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_switch_label(true), "On");
    }

    #[test]
    fn english_settings_save_label_is_save() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_save_label(), "Save");
    }

    #[test]
    fn english_settings_failure_says_error() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.visible_failure("empty name"), "Error: empty name");
    }

    #[test]
    fn english_stage_notice_says_notice() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.visible_notice("Teams failed to start"),
            "Notice: Teams failed to start"
        );
    }

    #[test]
    fn english_drafts_section_heading_is_drafts() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_section(HubSection::Drafts);
        assert_eq!(hub.section_heading(), "Drafts");
    }

    #[test]
    fn system_code_de_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn system_code_en_resolves_to_english_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn system_code_de_ch_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de-CH");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn system_code_de_de_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de-DE");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn system_code_de_at_resolves_to_german_when_nothing_is_saved() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de-AT");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    }

    #[test]
    fn saved_interface_language_overrides_system_code_on_next_resolve() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            interface_language: Some(InterfaceLanguage::English),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn hub_config_without_interface_language_still_loads() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            "default_jitsi_base_url = \"https://meet.jit.si\"\n\n[work_quiet_hours]\nenabled = true\nactive_start_hour = 8\nactive_end_hour = 18\n",
        )
        .expect("write old config");
        let config = xbabel_store::load_config(&path).expect("old hub config still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn german_language_control_is_labelled_sprache() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.interface_language_control().label, "Sprache");
    }

    #[test]
    fn english_language_control_is_labelled_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.interface_language_control().label, "Language");
    }

    #[test]
    fn german_language_control_names_deutsch_and_englisch() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let control = hub.interface_language_control();
        assert_eq!(
            (control.german_option, control.english_option),
            ("Deutsch".to_string(), "Englisch".to_string())
        );
    }

    #[test]
    fn english_language_control_names_german_and_english() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let control = hub.interface_language_control();
        assert_eq!(
            (control.german_option, control.english_option),
            ("German".to_string(), "English".to_string())
        );
    }

    #[test]
    fn english_rail_names_today_today() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let today = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Today)
            .expect("today rail");
        assert_eq!(today.label, "Today");
    }

    #[test]
    fn english_rail_names_calendar_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let calendar = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Calendar)
            .expect("calendar rail");
        assert_eq!(calendar.label, "Calendar");
    }

    #[test]
    fn english_rail_keeps_the_chats_product_name() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.label, "Chats (soon)");
    }

    #[test]
    fn english_rail_keeps_the_calls_product_name() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let calls = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Calls)
            .expect("calls rail");
        assert_eq!(calls.label, "Calls (soon)");
    }

    #[test]
    fn german_settings_rail_uses_swiss_spelling() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.settings_rail_label(), "Accounts & Einstellungen");
    }

    #[test]
    fn english_settings_rail_keeps_the_accounts_name() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_rail_label(), "Accounts & Settings");
    }

    #[test]
    fn english_drafts_rail_is_drafts() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            babelfish: xbabel_store::BabelfishConfig {
                enabled: true,
                ..xbabel_store::BabelfishConfig::default()
            },
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let drafts = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Drafts)
            .expect("drafts rail");
        assert_eq!(drafts.label, "Drafts (0)");
    }

    #[test]
    fn changing_interface_language_updates_the_rail_immediately() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        let today = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Today)
            .expect("today rail");
        assert_eq!(today.label, "Today");
    }

    #[test]
    fn set_interface_language_is_saved_for_the_next_resolve() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        let saved = xbabel_store::load_config(&path).expect("reload saved choice");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut again = HubController::boot(saved, Box::new(store)).expect("boot again");
        again.resolve_interface_language("de");
        assert_eq!(again.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn english_rail_heading_is_areas() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.areas_heading(), "AREAS");
    }
}
