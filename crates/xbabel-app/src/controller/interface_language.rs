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

    /// Work or personal context choice in the active **InterfaceLanguage**.
    pub fn context_choice_label(&self, context: ContextKind) -> &'static str {
        match (self.interface_language, context) {
            (InterfaceLanguage::English, ContextKind::Work) => "Context: Work",
            (InterfaceLanguage::English, ContextKind::Personal) => "Context: Personal",
            (InterfaceLanguage::German, ContextKind::Work) => "Kontext: Arbeit",
            (InterfaceLanguage::German, ContextKind::Personal) => "Kontext: Privat",
        }
    }

    /// Babelfish card heading in the active **InterfaceLanguage**.
    pub fn settings_babelfish_card(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish (lokal, opt-in)",
            InterfaceLanguage::English => "Babelfish (local, opt-in)",
        }
    }

    /// Hub preferences card heading in the active **InterfaceLanguage**.
    pub fn settings_hub_card(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Einstellungen (Standard-Kalender, Quiet Hours & Jitsi)",
            InterfaceLanguage::English => "Settings (default calendars, quiet hours & Jitsi)",
        }
    }

    /// Calendar source access badge in the active **InterfaceLanguage**.
    pub fn settings_access_label(&self, writable: bool) -> &'static str {
        match (self.interface_language, writable) {
            (InterfaceLanguage::English, true) => "Writable",
            (InterfaceLanguage::English, false) => "Read only",
            (InterfaceLanguage::German, true) => "Schreibbar",
            (InterfaceLanguage::German, false) => "Nur Lesen",
        }
    }

    /// Teams sign-in button in the active **InterfaceLanguage**.
    pub fn settings_open_teams_sign_in(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams-Anmeldung öffnen",
            InterfaceLanguage::English => "Open Teams sign-in",
        }
    }

    /// Google connect button in the active **InterfaceLanguage**.
    pub fn settings_start_google_oauth(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Google OAuth starten",
            InterfaceLanguage::English => "Start Google OAuth",
        }
    }

    /// ICS submit button in the active **InterfaceLanguage**.
    pub fn settings_add_ics(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "ICS-Abo hinzufügen",
            InterfaceLanguage::English => "Add ICS subscription",
        }
    }

    /// CalDAV connect button in the active **InterfaceLanguage**.
    pub fn settings_discover_calendars(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verbinden & Kalender entdecken",
            InterfaceLanguage::English => "Connect & discover calendars",
        }
    }

    /// Chat plugin preset in the active **InterfaceLanguage**.
    pub fn settings_chat_plugin_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chat-Plugin",
            InterfaceLanguage::English => "Chat plugin",
        }
    }

    /// ICS feed preset in the active **InterfaceLanguage**.
    pub fn settings_ics_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "ICS-Abo",
            InterfaceLanguage::English => "ICS subscription",
        }
    }

    /// Default Teams account name in the active **InterfaceLanguage**.
    pub fn teams_account_preset(&self, kind: TeamsAccountKind) -> &'static str {
        match (self.interface_language, kind) {
            (InterfaceLanguage::English, TeamsAccountKind::Personal) => "Teams Personal",
            (InterfaceLanguage::German, TeamsAccountKind::Personal) => "Teams Privat",
            (_, TeamsAccountKind::Org) => "Teams Org",
        }
    }

    /// Account delete failure in the active **InterfaceLanguage**.
    ///
    /// The provider error stays as returned.
    pub fn settings_delete_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Löschen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Delete failed: {error}"),
        }
    }

    /// Chat account removed notice in the active **InterfaceLanguage**.
    pub fn settings_chat_account_deleted(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chat-Konto gelöscht.",
            InterfaceLanguage::English => "Chat account deleted.",
        }
    }

    /// Account removed notice in the active **InterfaceLanguage**.
    pub fn settings_account_deleted(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Konto gelöscht.",
            InterfaceLanguage::English => "Account deleted.",
        }
    }

    /// Connected chat accounts heading in the active **InterfaceLanguage**.
    pub fn settings_connected_chats(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verbundene Chat-Accounts",
            InterfaceLanguage::English => "Connected chat accounts",
        }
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
        let message = self.known_hub_backup_failure(message);
        match self.interface_language {
            InterfaceLanguage::German => format!("Fehler: {message}"),
            InterfaceLanguage::English => format!("Error: {message}"),
        }
    }

    /// Known **HubBackup** failures, mapped when English is active.
    fn known_hub_backup_failure(&self, message: &str) -> String {
        if self.interface_language != InterfaceLanguage::English {
            return message.to_string();
        }
        if let Some(name) = hub_backup_quoted_name(message, "' gibt es schon") {
            return format!("HubBackup '{name}' already exists");
        }
        if let Some(name) = hub_backup_quoted_name(message, "' fehlt") {
            return format!("HubBackup '{name}' is missing");
        }
        match message {
            "HubBackup-Name ist leer" => "HubBackup name is empty",
            "HubBackup-Passphrase ist leer" => "HubBackup passphrase is empty",
            "HubBackup-Passphrasen stimmen nicht überein" => "HubBackup passphrases do not match",
            "HubBackup-Passphrase stimmt nicht" => "HubBackup passphrase is wrong",
            "Datei ist kein HubBackup" => "File is not a HubBackup",
            "Kein HubBackup-Import wartet auf Bestätigung" => {
                "No HubBackup import is waiting for confirmation"
            }
            "Kein Hub-Verzeichnis für HubBackup" => "No Hub directory for a HubBackup",
            other => other,
        }
        .to_string()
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

fn hub_backup_quoted_name<'a>(message: &'a str, suffix: &str) -> Option<&'a str> {
    message
        .strip_prefix("HubBackup '")
        .and_then(|rest| rest.strip_suffix(suffix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn english_teams_submit_says_open_teams_sign_in() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_open_teams_sign_in(), "Open Teams sign-in");
    }

    #[test]
    fn english_google_submit_says_start_google_oauth() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_start_google_oauth(), "Start Google OAuth");
    }

    #[test]
    fn english_ics_submit_says_add_ics_subscription() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_add_ics(), "Add ICS subscription");
    }

    #[test]
    fn english_caldav_discover_button_says_connect_and_discover() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.settings_discover_calendars(),
            "Connect & discover calendars"
        );
    }

    #[test]
    fn english_chat_plugin_preset_says_chat_plugin() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_chat_plugin_preset(), "Chat plugin");
    }

    #[test]
    fn english_ics_preset_says_ics_subscription() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_ics_preset(), "ICS subscription");
    }

    #[test]
    fn english_teams_personal_preset_says_teams_personal() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.teams_account_preset(TeamsAccountKind::Personal),
            "Teams Personal"
        );
    }

    #[test]
    fn english_settings_delete_failed_says_delete_failed() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_delete_failed("busy"), "Delete failed: busy");
    }

    #[test]
    fn english_settings_says_chat_account_deleted() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_chat_account_deleted(), "Chat account deleted.");
    }

    #[test]
    fn english_settings_says_account_deleted() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_account_deleted(), "Account deleted.");
    }

    #[test]
    fn english_onboarding_context_personal_says_context_personal() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.context_choice_label(ContextKind::Personal),
            "Context: Personal"
        );
    }

    #[test]
    fn english_onboarding_context_work_says_context_work() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.context_choice_label(ContextKind::Work), "Context: Work");
    }

    #[test]
    fn english_babelfish_card_says_local_opt_in() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_babelfish_card(), "Babelfish (local, opt-in)");
    }

    #[test]
    fn english_hub_settings_card_names_calendars_quiet_hours_and_jitsi() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.settings_hub_card(),
            "Settings (default calendars, quiet hours & Jitsi)"
        );
    }

    #[test]
    fn english_read_only_source_says_read_only() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_access_label(false), "Read only");
    }

    #[test]
    fn english_writable_source_says_writable() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_access_label(true), "Writable");
    }

    #[test]
    fn english_settings_names_connected_chat_accounts() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_connected_chats(), "Connected chat accounts");
    }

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
    fn english_hub_backup_empty_name_failure_is_not_left_in_german() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.visible_failure("HubBackup-Name ist leer"),
            "Error: HubBackup name is empty"
        );
    }

    #[test]
    fn english_hub_backup_failures_the_user_can_see_follow_the_active_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.visible_failure("HubBackup-Passphrase ist leer"),
            "Error: HubBackup passphrase is empty"
        );
        assert_eq!(
            hub.visible_failure("HubBackup-Passphrasen stimmen nicht überein"),
            "Error: HubBackup passphrases do not match"
        );
        assert_eq!(
            hub.visible_failure("HubBackup 'Reise' gibt es schon"),
            "Error: HubBackup 'Reise' already exists"
        );
        assert_eq!(
            hub.visible_failure("HubBackup 'Reise' fehlt"),
            "Error: HubBackup 'Reise' is missing"
        );
        assert_eq!(
            hub.visible_failure("HubBackup-Passphrase stimmt nicht"),
            "Error: HubBackup passphrase is wrong"
        );
        assert_eq!(
            hub.visible_failure("Datei ist kein HubBackup"),
            "Error: File is not a HubBackup"
        );
        assert_eq!(
            hub.visible_failure("Kein HubBackup-Import wartet auf Bestätigung"),
            "Error: No HubBackup import is waiting for confirmation"
        );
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
