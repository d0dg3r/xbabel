use super::*;

/// One **Settings** area on the left of the Hub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsArea {
    Accounts,
    Hub,
    Babelfish,
    HubBackup,
}

/// A field the shell draws inside one **Settings** area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsField {
    AccountConnect,
    AccountRemove,
    WorkDefaultCalendar,
    PersonalDefaultCalendar,
    WorkQuietHours,
    PersonalQuietHours,
    JitsiBaseUrl,
    InterfaceLanguage,
    BabelfishOptIn,
    BabelfishOllamaUrl,
    BabelfishModel,
    BabelfishTranslateDefault,
}

/// A **Settings** area as the controller names it in the active **InterfaceLanguage**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAreaEntry {
    pub area: SettingsArea,
    pub name: String,
}

impl HubController {
    /// The four **Settings** areas, in left-column order, named for the active **InterfaceLanguage**.
    pub fn settings_areas(&self) -> Vec<SettingsAreaEntry> {
        let backup = match self.interface_language {
            InterfaceLanguage::German => "Sicherung",
            InterfaceLanguage::English => "Backup",
        };
        vec![
            SettingsAreaEntry {
                area: SettingsArea::Accounts,
                name: "Accounts".into(),
            },
            SettingsAreaEntry {
                area: SettingsArea::Hub,
                name: "Hub".into(),
            },
            SettingsAreaEntry {
                area: SettingsArea::Babelfish,
                name: "Babelfish".into(),
            },
            SettingsAreaEntry {
                area: SettingsArea::HubBackup,
                name: backup.into(),
            },
        ]
    }

    /// The **Settings** area shown on the right.
    pub fn selected_settings_area(&self) -> SettingsArea {
        self.selected_settings_area
    }

    /// Puts `area` on the right of **Settings**.
    pub fn select_settings_area(&mut self, area: SettingsArea) {
        self.selected_settings_area = area;
    }

    /// Fields that belong to `area`. The shell draws only these on the right.
    pub fn settings_fields(&self, area: SettingsArea) -> Vec<SettingsField> {
        match area {
            SettingsArea::Accounts => {
                vec![SettingsField::AccountConnect, SettingsField::AccountRemove]
            }
            SettingsArea::Hub => vec![
                SettingsField::WorkDefaultCalendar,
                SettingsField::PersonalDefaultCalendar,
                SettingsField::WorkQuietHours,
                SettingsField::PersonalQuietHours,
                SettingsField::JitsiBaseUrl,
                SettingsField::InterfaceLanguage,
            ],
            SettingsArea::Babelfish => vec![
                SettingsField::BabelfishOptIn,
                SettingsField::BabelfishOllamaUrl,
                SettingsField::BabelfishModel,
                SettingsField::BabelfishTranslateDefault,
            ],
            SettingsArea::HubBackup => Vec::new(),
        }
    }

    /// Named **HubBackup**s. None exist until create is available.
    pub fn hub_backups(&self) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn german_settings_lists_accounts_hub_babelfish_and_sicherung() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let names: Vec<String> = hub
            .settings_areas()
            .into_iter()
            .map(|area| area.name)
            .collect();
        assert_eq!(
            names,
            vec![
                "Accounts".to_string(),
                "Hub".to_string(),
                "Babelfish".to_string(),
                "Sicherung".to_string(),
            ]
        );
    }

    #[test]
    fn english_settings_lists_accounts_hub_babelfish_and_backup() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let names: Vec<String> = hub
            .settings_areas()
            .into_iter()
            .map(|area| area.name)
            .collect();
        assert_eq!(
            names,
            vec![
                "Accounts".to_string(),
                "Hub".to_string(),
                "Babelfish".to_string(),
                "Backup".to_string(),
            ]
        );
    }

    #[test]
    fn changing_interface_language_renames_sicherung_to_backup() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        let backup = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::HubBackup)
            .expect("hub backup area");
        assert_eq!(backup.name, "Backup");
    }

    #[test]
    fn settings_opens_with_the_accounts_area_selected() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.selected_settings_area(), SettingsArea::Accounts);
    }

    #[test]
    fn selecting_hub_backup_shows_that_area_on_the_right() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.select_settings_area(SettingsArea::HubBackup);
        assert_eq!(hub.selected_settings_area(), SettingsArea::HubBackup);
    }

    #[test]
    fn accounts_area_holds_connect_and_remove() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.settings_fields(SettingsArea::Accounts),
            vec![SettingsField::AccountConnect, SettingsField::AccountRemove]
        );
    }

    #[test]
    fn hub_area_holds_calendars_quiet_hours_jitsi_and_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.settings_fields(SettingsArea::Hub),
            vec![
                SettingsField::WorkDefaultCalendar,
                SettingsField::PersonalDefaultCalendar,
                SettingsField::WorkQuietHours,
                SettingsField::PersonalQuietHours,
                SettingsField::JitsiBaseUrl,
                SettingsField::InterfaceLanguage,
            ]
        );
    }

    #[test]
    fn babelfish_area_holds_opt_in_url_model_and_translate_default() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.settings_fields(SettingsArea::Babelfish),
            vec![
                SettingsField::BabelfishOptIn,
                SettingsField::BabelfishOllamaUrl,
                SettingsField::BabelfishModel,
                SettingsField::BabelfishTranslateDefault,
            ]
        );
    }

    #[test]
    fn hub_backup_area_lists_nothing() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.select_settings_area(SettingsArea::HubBackup);
        assert!(hub.hub_backups().is_empty());
    }
}
