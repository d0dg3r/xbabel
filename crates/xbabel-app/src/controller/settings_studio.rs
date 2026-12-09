use super::*;

/// One spacious two-column studio card in Hub / Babelfish / HubBackup **Settings**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsStudioCard {
    pub title: String,
    pub subtitle: Option<String>,
    pub fields: Vec<SettingsField>,
}

impl HubController {
    /// Studio cards for the Hub area of **Settings** (language/Jitsi, then quiet hours/calendars).
    pub fn settings_hub_studio_cards(&self) -> Vec<SettingsStudioCard> {
        let (language_title, quiet_title) = match self.interface_language {
            InterfaceLanguage::German => (
                "Sprache & Darstellung",
                "Ruhezeiten & Standardkalender pro Kontext",
            ),
            InterfaceLanguage::English => (
                "Language & appearance",
                "Quiet hours & default calendars per Context",
            ),
        };
        vec![
            SettingsStudioCard {
                title: language_title.into(),
                subtitle: None,
                fields: vec![
                    SettingsField::InterfaceLanguage,
                    SettingsField::HubTextSize,
                    SettingsField::JitsiBaseUrl,
                ],
            },
            SettingsStudioCard {
                title: quiet_title.into(),
                subtitle: None,
                fields: vec![
                    SettingsField::WorkQuietHours,
                    SettingsField::PersonalQuietHours,
                    SettingsField::WorkDefaultCalendar,
                    SettingsField::PersonalDefaultCalendar,
                ],
            },
        ]
    }

    /// Studio card for the **Babelfish** area of **Settings**.
    pub fn settings_babelfish_studio_card(&self) -> SettingsStudioCard {
        let (title, subtitle) = match self.interface_language {
            InterfaceLanguage::German => (
                "Babelfish · Lokaler KI-Assistent & Draft-Only MCP",
                "Erstellt ausschliesslich Entwürfe (DraftProposals) – sendet niemals selbstständig Nachrichten oder startet Anrufe.",
            ),
            InterfaceLanguage::English => (
                "Babelfish · Local AI assistant & draft-only MCP",
                "Creates DraftProposals only – never sends messages or places calls on its own.",
            ),
        };
        SettingsStudioCard {
            title: title.into(),
            subtitle: Some(subtitle.into()),
            fields: vec![
                SettingsField::BabelfishOptIn,
                SettingsField::BabelfishOllamaUrl,
                SettingsField::BabelfishModel,
                SettingsField::BabelfishTranslateDefault,
            ],
        }
    }

    /// Studio cards for the **HubBackup** area: seal form, then structured list actions.
    pub fn settings_hub_backup_studio_cards(&self) -> Vec<SettingsStudioCard> {
        let (seal_title, seal_subtitle, list_title) = match self.interface_language {
            InterfaceLanguage::German => (
                "Neue versiegelte Sicherung erstellen (HubBackup)",
                "Pausiert laufende Teams-Sessions kurz, kopiert Konfiguration, OS-Keyring-Geheimnisse sowie Teams-Profile und versiegelt alles mit Argon2id + AES-256-GCM.",
                "Vorhandene Sicherungen",
            ),
            InterfaceLanguage::English => (
                "Create a sealed HubBackup",
                "Briefly pauses running Teams Sessions, copies configuration, OS-keyring secrets and Teams profiles, then seals everything with Argon2id + AES-256-GCM.",
                "Existing HubBackups",
            ),
        };
        vec![
            SettingsStudioCard {
                title: seal_title.into(),
                subtitle: Some(seal_subtitle.into()),
                fields: vec![
                    SettingsField::HubBackupName,
                    SettingsField::HubBackupPassphrase,
                    SettingsField::HubBackupPassphraseAgain,
                    SettingsField::HubBackupCreate,
                ],
            },
            SettingsStudioCard {
                title: list_title.into(),
                subtitle: None,
                fields: vec![
                    SettingsField::HubBackupPath,
                    SettingsField::HubBackupImport,
                    SettingsField::HubBackupSaveAside,
                    SettingsField::HubBackupDelete,
                ],
            },
        ]
    }

    /// Single filled-gold save label for Hub studio **Settings**.
    pub fn settings_hub_studio_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Hub-Einstellungen speichern",
            InterfaceLanguage::English => "Save Hub settings",
        }
    }

    /// Single filled-gold save label for the **Babelfish** studio card.
    pub fn settings_babelfish_studio_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Babelfish speichern",
            InterfaceLanguage::English => "Save Babelfish",
        }
    }

    /// **Babelfish**'s translation target: one choice per **InterfaceLanguage**, named in the
    /// active one.
    pub fn babelfish_translate_target_choices(&self) -> Vec<(InterfaceLanguage, String)> {
        let control = self.interface_language_control();
        vec![
            (InterfaceLanguage::German, control.german_option),
            (InterfaceLanguage::English, control.english_option),
        ]
    }

    /// The **InterfaceLanguage** the stored translation tag names («de-CH» → German, «en-GB» →
    /// English). A tag of another language (an older free-text value) names none.
    pub fn babelfish_translate_target(&self) -> Option<InterfaceLanguage> {
        let tag = self.config.babelfish.translate_default.trim();
        let primary = tag.split(['-', '_']).next().unwrap_or_default();
        match primary.to_ascii_lowercase().as_str() {
            "de" => Some(InterfaceLanguage::German),
            "en" => Some(InterfaceLanguage::English),
            _ => None,
        }
    }

    /// Stores the chosen target as the language tag the config has always held.
    pub fn set_babelfish_translate_target(
        &mut self,
        language: InterfaceLanguage,
    ) -> Result<(), StoreError> {
        self.set_babelfish_translate_default(match language {
            InterfaceLanguage::German => "de-CH",
            InterfaceLanguage::English => "en",
        })
    }

    /// The config and database path line. It belongs to the Backup page only; every other
    /// **Settings** page ends with its own content.
    pub fn settings_storage_line(
        &self,
        config_file: &std::path::Path,
        sqlite_db: &std::path::Path,
    ) -> Option<String> {
        (self.selected_settings_area() == SettingsArea::HubBackup).then(|| {
            format!(
                "Config: {} | SQLite: {} | Secrets: OS-Keyring",
                config_file.display(),
                sqlite_db.display()
            )
        })
    }

    /// Restore action on a listed **HubBackup** (distinct from external import).
    pub fn hub_backup_restore_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Wiederherstellen",
            InterfaceLanguage::English => "Restore",
        }
    }

    /// Seal / create commit label on the **HubBackup** studio front surface.
    pub fn hub_backup_seal_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "HubBackup jetzt versiegeln",
            InterfaceLanguage::English => "Seal HubBackup now",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    #[test]
    fn hub_settings_studio_cards_cover_language_jitsi_quiet_hours_and_calendars() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        let cards = hub.settings_hub_studio_cards();
        let fields: Vec<SettingsField> = cards
            .iter()
            .flat_map(|card| card.fields.iter().copied())
            .collect();

        assert!(fields.contains(&SettingsField::InterfaceLanguage));
        assert!(fields.contains(&SettingsField::JitsiBaseUrl));
        assert!(fields.contains(&SettingsField::WorkQuietHours));
        assert!(fields.contains(&SettingsField::PersonalQuietHours));
        assert!(fields.contains(&SettingsField::WorkDefaultCalendar));
        assert!(fields.contains(&SettingsField::PersonalDefaultCalendar));
        assert!(fields.contains(&SettingsField::HubTextSize));
        assert!(!fields.contains(&SettingsField::HubCallMicrophone));
        assert_eq!(cards.len(), 2);
    }

    #[test]
    fn german_hub_settings_studio_card_titles_use_swiss_spelling() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");

        let titles: Vec<String> = hub
            .settings_hub_studio_cards()
            .into_iter()
            .map(|card| card.title)
            .collect();

        assert_eq!(
            titles,
            vec![
                "Sprache & Darstellung".to_string(),
                "Ruhezeiten & Standardkalender pro Kontext".to_string(),
            ]
        );
        assert!(!titles.iter().any(|title| title.contains('ß')));
    }

    #[test]
    fn call_devices_live_on_the_devices_area_not_the_hub_card() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let titles: Vec<String> = hub
            .settings_hub_studio_cards()
            .into_iter()
            .map(|card| card.title)
            .collect();
        assert!(!titles.iter().any(|title| title == "Anrufgeräte"));
        let devices = hub.settings_fields(SettingsArea::Devices);
        assert!(devices.contains(&SettingsField::HubCallMicrophone));
        assert!(devices.contains(&SettingsField::HubCallSpeaker));
        assert!(devices.contains(&SettingsField::HubCallCamera));
        assert!(
            hub.settings_fields(SettingsArea::Hub)
                .contains(&SettingsField::HubTextSize)
        );
        assert!(
            !hub.settings_fields(SettingsArea::Hub)
                .contains(&SettingsField::HubCallMicrophone)
        );
    }

    #[test]
    fn babelfish_settings_studio_card_exposes_opt_in_endpoint_model_and_translate() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        let card = hub.settings_babelfish_studio_card();
        assert_eq!(
            card.fields,
            vec![
                SettingsField::BabelfishOptIn,
                SettingsField::BabelfishOllamaUrl,
                SettingsField::BabelfishModel,
                SettingsField::BabelfishTranslateDefault,
            ]
        );
        let subtitle = card.subtitle.expect("draft-only explanation");
        assert!(subtitle.contains("DraftProposal"));
        assert!(subtitle.contains("never"));
    }

    #[test]
    fn hub_backup_settings_studio_cards_expose_seal_form_and_list_actions() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        let cards = hub.settings_hub_backup_studio_cards();
        assert_eq!(cards.len(), 2);
        assert_eq!(
            cards[0].fields,
            vec![
                SettingsField::HubBackupName,
                SettingsField::HubBackupPassphrase,
                SettingsField::HubBackupPassphraseAgain,
                SettingsField::HubBackupCreate,
            ]
        );
        let list_fields = &cards[1].fields;
        assert!(list_fields.contains(&SettingsField::HubBackupPath));
        assert!(list_fields.contains(&SettingsField::HubBackupImport));
        assert!(list_fields.contains(&SettingsField::HubBackupSaveAside));
        assert!(list_fields.contains(&SettingsField::HubBackupDelete));
        let subtitle = cards[0].subtitle.as_deref().expect("crypto explanation");
        assert!(subtitle.contains("Argon2id"));
        assert!(subtitle.contains("AES-256-GCM"));
    }

    #[test]
    fn english_and_german_studio_save_and_restore_labels_are_bilingual() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        hub.resolve_interface_language("en");
        assert_eq!(hub.settings_hub_studio_save_label(), "Save Hub settings");
        assert_eq!(hub.settings_babelfish_studio_save_label(), "Save Babelfish");
        assert_eq!(hub.hub_backup_restore_label(), "Restore");
        assert_eq!(hub.hub_backup_seal_label(), "Seal HubBackup now");

        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_hub_studio_save_label(),
            "Hub-Einstellungen speichern"
        );
        assert_eq!(
            hub.settings_babelfish_studio_save_label(),
            "Babelfish speichern"
        );
        assert_eq!(hub.hub_backup_restore_label(), "Wiederherstellen");
        assert_eq!(hub.hub_backup_seal_label(), "HubBackup jetzt versiegeln");
        assert!(!hub.settings_babelfish_studio_card().title.contains('ß'));
        assert!(
            !hub.settings_babelfish_studio_card()
                .subtitle
                .as_deref()
                .unwrap_or("")
                .contains('ß')
        );
        assert!(
            hub.settings_babelfish_studio_card()
                .subtitle
                .as_deref()
                .unwrap_or("")
                .contains("ausschliesslich")
        );
    }
}
