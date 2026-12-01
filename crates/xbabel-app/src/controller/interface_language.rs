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
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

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
