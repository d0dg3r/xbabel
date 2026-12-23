use super::settings_transcript::{transcript_field_labels, transcript_settings_fields};
use super::*;
use crate::surface::{SettingsPageArrangement, SettingsSurfacePage, settings_page_arrangement};

/// One **Settings** area on the left of the Hub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsArea {
    Accounts,
    Devices,
    Notifications,
    Startup,
    Sync,
    NewsFeeds,
    Hub,
    Babelfish,
    Transcription,
    HubBackup,
}

impl SettingsArea {
    /// The Lucide icon that leads this area's row in the **Settings** navigation.
    pub fn icon(self) -> crate::surface::LucideIcon {
        use crate::surface::LucideIcon;
        match self {
            Self::Accounts => LucideIcon::Users,
            Self::Devices => LucideIcon::Mic,
            Self::Notifications => LucideIcon::Bell,
            Self::Startup => LucideIcon::Power,
            Self::Sync => LucideIcon::RefreshCw,
            Self::NewsFeeds => LucideIcon::Rss,
            Self::Hub => LucideIcon::Settings,
            Self::Babelfish => LucideIcon::Sparkles,
            Self::Transcription => LucideIcon::AudioLines,
            Self::HubBackup => LucideIcon::FileText,
        }
    }
}

/// How a **Settings** area lays out its page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPageShape {
    MasterDetail,
    Studio,
    Flat,
}

/// A field the shell draws inside one **Settings** area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsField {
    AccountConnect,
    AccountRemove,
    /// The connect form of one **Provider**; search finds it by its labels and hint.
    ConnectForm(OnboardingProviderKind),
    WorkDefaultCalendar,
    PersonalDefaultCalendar,
    WorkQuietHours,
    PersonalQuietHours,
    JitsiBaseUrl,
    InterfaceLanguage,
    HubTextSize,
    BabelfishOptIn,
    BabelfishOllamaUrl,
    BabelfishModel,
    BabelfishTranslateDefault,
    TranscriptionEnabled,
    TranscriptionModel,
    TranscriptionModelFolder,
    TranscriptionModelFile,
    TranscriptionCompute,
    TranscriptionCpuCores,
    TranscriptionLanguage,
    TranscriptionStartMode,
    TranscriptionFallback,
    TranscriptionRequestLanguage,
    TranscriptionWriteMode,
    TranscriptionRetention,
    TranscriptionAccounts,
    TranscriptionStorage,
    HubBackupName,
    HubBackupPassphrase,
    HubBackupPassphraseAgain,
    HubBackupCreate,
    HubBackupDelete,
    HubBackupSaveAside,
    HubBackupPath,
    HubBackupImport,
    HubBackupConfirm,
    HubBackupCancel,
    HubCallMicrophone,
    HubCallSpeaker,
    HubCallCamera,
    NoiseSuppression,
    MusicMode,
    MirrorSelfView,
    JitsiAlwaysMeetingStage,
    NotificationSound,
    StartAtLogin,
    LaunchSection,
    SyncInterval,
    TimeZone,
    NewsFeeds,
}

/// One search match: an area name, or a field inside an area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsSearchHit {
    pub area: SettingsArea,
    pub field: Option<SettingsField>,
    pub label: String,
}

/// A **Settings** area as the controller names it in the active **InterfaceLanguage**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAreaEntry {
    pub area: SettingsArea,
    pub name: String,
    pub subtitle: String,
    pub count_badge: Option<String>,
}

impl HubController {
    /// The **Settings** areas, in left-column order, named for the active **InterfaceLanguage**.
    pub fn settings_areas(&self) -> Vec<SettingsAreaEntry> {
        let backup = match self.interface_language {
            InterfaceLanguage::German => "Sicherung",
            InterfaceLanguage::English => "Backup",
        };
        let account_count = self.settings_account_count();
        let accounts_subtitle = match self.interface_language {
            InterfaceLanguage::German => format!("{account_count} aktiv · 14 Provider"),
            InterfaceLanguage::English => format!("{account_count} active · 14 providers"),
        };
        let devices_name = match self.interface_language {
            InterfaceLanguage::German => "Geräte",
            InterfaceLanguage::English => "Devices",
        };
        let devices_subtitle = match self.interface_language {
            InterfaceLanguage::German => "Mikrofon, Lautsprecher, Kamera",
            InterfaceLanguage::English => "Microphone, speaker, camera",
        };
        let notifications_name = match self.interface_language {
            InterfaceLanguage::German => "Benachrichtigungen",
            InterfaceLanguage::English => "Notifications",
        };
        let notifications_subtitle = match self.interface_language {
            InterfaceLanguage::German => "Ton",
            InterfaceLanguage::English => "Sound",
        };
        let startup_name = match self.interface_language {
            InterfaceLanguage::German => "Start",
            InterfaceLanguage::English => "Startup",
        };
        let startup_subtitle = match self.interface_language {
            InterfaceLanguage::German => "Anmeldung und Bereich",
            InterfaceLanguage::English => "Login and section",
        };
        let sync_subtitle = match self.interface_language {
            InterfaceLanguage::German => "Kalender, Mail, Zeitzone",
            InterfaceLanguage::English => "Calendar, mail, time zone",
        };
        let news_feeds_name = match self.interface_language {
            InterfaceLanguage::German => "News-Feeds",
            InterfaceLanguage::English => "News Feeds",
        };
        let news_feeds_subtitle = match self.interface_language {
            InterfaceLanguage::German => "RSS- & Atom-Feeds",
            InterfaceLanguage::English => "RSS & Atom feeds",
        };
        let news_feeds_count = self.config.news_feeds.len();
        let hub_subtitle = match self.interface_language {
            InterfaceLanguage::German => "Sprache, Standardkalender, Jitsi",
            InterfaceLanguage::English => "Language, default calendars, Jitsi",
        };
        let babelfish_subtitle = match self.interface_language {
            InterfaceLanguage::German => "Entwürfe, lokales Ollama",
            InterfaceLanguage::English => "Drafts, local Ollama",
        };
        let babelfish_badge = if self.babelfish_enabled() {
            Some(
                match self.interface_language {
                    InterfaceLanguage::German => "Ein",
                    InterfaceLanguage::English => "On",
                }
                .into(),
            )
        } else {
            None
        };
        let backup_count = self.hub_backups().len();
        vec![
            SettingsAreaEntry {
                area: SettingsArea::Accounts,
                name: self.settings_accounts_area_name().into(),
                subtitle: accounts_subtitle,
                count_badge: Some(account_count.to_string()),
            },
            SettingsAreaEntry {
                area: SettingsArea::Devices,
                name: devices_name.into(),
                subtitle: devices_subtitle.into(),
                count_badge: None,
            },
            SettingsAreaEntry {
                area: SettingsArea::Notifications,
                name: notifications_name.into(),
                subtitle: notifications_subtitle.into(),
                count_badge: None,
            },
            SettingsAreaEntry {
                area: SettingsArea::Startup,
                name: startup_name.into(),
                subtitle: startup_subtitle.into(),
                count_badge: None,
            },
            SettingsAreaEntry {
                area: SettingsArea::Sync,
                name: "Sync".into(),
                subtitle: sync_subtitle.into(),
                count_badge: None,
            },
            SettingsAreaEntry {
                area: SettingsArea::NewsFeeds,
                name: news_feeds_name.into(),
                subtitle: news_feeds_subtitle.into(),
                count_badge: Some(news_feeds_count.to_string()),
            },
            SettingsAreaEntry {
                area: SettingsArea::Hub,
                name: "Hub".into(),
                subtitle: hub_subtitle.into(),
                count_badge: None,
            },
            SettingsAreaEntry {
                area: SettingsArea::Babelfish,
                name: "Babelfish".into(),
                subtitle: babelfish_subtitle.into(),
                count_badge: babelfish_badge,
            },
            self.transcript_settings_area_entry(),
            SettingsAreaEntry {
                area: SettingsArea::HubBackup,
                name: backup.into(),
                subtitle: "Argon2id + AES-256-GCM".into(),
                count_badge: Some(backup_count.to_string()),
            },
        ]
    }

    /// Flat page, account master-detail, or a studio card page.
    pub fn settings_page_shape(&self, area: SettingsArea) -> SettingsPageShape {
        let page = match area {
            SettingsArea::Accounts => SettingsSurfacePage::AccountStudio,
            SettingsArea::Devices => SettingsSurfacePage::Devices,
            SettingsArea::Notifications
            | SettingsArea::Startup
            | SettingsArea::Sync
            | SettingsArea::NewsFeeds
            | SettingsArea::Transcription => {
                return SettingsPageShape::Flat;
            }
            SettingsArea::Hub | SettingsArea::Babelfish | SettingsArea::HubBackup => {
                SettingsSurfacePage::Studio
            }
        };
        match settings_page_arrangement(page) {
            SettingsPageArrangement::MasterDetail => SettingsPageShape::MasterDetail,
            SettingsPageArrangement::Flat => SettingsPageShape::Flat,
            SettingsPageArrangement::Studio => SettingsPageShape::Studio,
        }
    }

    /// The **Settings** area shown on the right.
    pub fn selected_settings_area(&self) -> SettingsArea {
        self.selected_settings_area
    }

    /// Puts `area` on the right of **Settings**. Leaving Geräte ends a **DeviceCheck**.
    pub fn select_settings_area(&mut self, area: SettingsArea) {
        if area != SettingsArea::Devices {
            self.stop_device_check();
        }
        if self.selected_settings_area != area {
            self.selected_settings_area = area;
            self.renew_settings_form();
        }
    }

    /// Fields that belong to `area`. The shell draws only these on the right.
    pub fn settings_fields(&self, area: SettingsArea) -> Vec<SettingsField> {
        match area {
            SettingsArea::Accounts => {
                vec![SettingsField::AccountConnect, SettingsField::AccountRemove]
            }
            SettingsArea::Devices => vec![
                SettingsField::HubCallMicrophone,
                SettingsField::HubCallSpeaker,
                SettingsField::HubCallCamera,
                SettingsField::NoiseSuppression,
                SettingsField::MusicMode,
                SettingsField::MirrorSelfView,
                SettingsField::JitsiAlwaysMeetingStage,
            ],
            SettingsArea::Notifications => vec![SettingsField::NotificationSound],
            SettingsArea::Startup => {
                vec![SettingsField::StartAtLogin, SettingsField::LaunchSection]
            }
            SettingsArea::Sync => {
                vec![SettingsField::SyncInterval, SettingsField::TimeZone]
            }
            SettingsArea::NewsFeeds => vec![SettingsField::NewsFeeds],
            SettingsArea::Hub => vec![
                SettingsField::WorkDefaultCalendar,
                SettingsField::PersonalDefaultCalendar,
                SettingsField::WorkQuietHours,
                SettingsField::PersonalQuietHours,
                SettingsField::JitsiBaseUrl,
                SettingsField::InterfaceLanguage,
                SettingsField::HubTextSize,
            ],
            SettingsArea::Babelfish => vec![
                SettingsField::BabelfishOptIn,
                SettingsField::BabelfishOllamaUrl,
                SettingsField::BabelfishModel,
                SettingsField::BabelfishTranslateDefault,
            ],
            SettingsArea::Transcription => transcript_settings_fields(),
            SettingsArea::HubBackup => vec![
                SettingsField::HubBackupName,
                SettingsField::HubBackupPassphrase,
                SettingsField::HubBackupPassphraseAgain,
                SettingsField::HubBackupCreate,
                SettingsField::HubBackupDelete,
                SettingsField::HubBackupSaveAside,
                SettingsField::HubBackupPath,
                SettingsField::HubBackupImport,
                SettingsField::HubBackupConfirm,
                SettingsField::HubBackupCancel,
            ],
        }
    }

    /// Placeholder for the **Settings** search field in the active **InterfaceLanguage**.
    pub fn settings_search_placeholder(&self) -> String {
        match self.interface_language {
            InterfaceLanguage::German => "Suchen",
            InterfaceLanguage::English => "Search",
        }
        .into()
    }

    /// Stores the **Settings** search query. Matching uses the active **InterfaceLanguage**.
    pub fn set_settings_search_query(&mut self, query: &str) {
        self.settings_search_query = query.to_string();
    }

    /// Area-name and field-label matches for the current query, in left-column order.
    pub fn settings_search_hits(&self) -> Vec<SettingsSearchHit> {
        let query = self.settings_search_query.to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for area in self.settings_areas() {
            if area.name.to_lowercase().contains(&query) {
                let field = match area.area {
                    SettingsArea::Notifications => Some(SettingsField::NotificationSound),
                    SettingsArea::Startup => Some(SettingsField::LaunchSection),
                    SettingsArea::Sync => Some(SettingsField::SyncInterval),
                    SettingsArea::NewsFeeds => Some(SettingsField::NewsFeeds),
                    _ => None,
                };
                hits.push(SettingsSearchHit {
                    area: area.area,
                    field,
                    label: area.name.clone(),
                });
            }
            for field in self.settings_fields(area.area) {
                let label = self.settings_field_label(field);
                let already = hits.iter().any(|hit| {
                    hit.area == area.area && hit.field == Some(field) && hit.label == label
                });
                if label.to_lowercase().contains(&query) && !already {
                    hits.push(SettingsSearchHit {
                        area: area.area,
                        field: Some(field),
                        label,
                    });
                }
            }
            if area.area == SettingsArea::Accounts {
                hits.extend(self.settings_connect_search_hits(&query));
            }
        }
        hits
    }

    /// Copy shown when a non-empty query matches nothing. Empty queries and hit lists hide it.
    pub fn settings_search_empty_result(&self) -> Option<String> {
        if self.settings_search_query.is_empty() || !self.settings_search_hits().is_empty() {
            return None;
        }
        Some(
            match self.interface_language {
                InterfaceLanguage::German => "Nichts gefunden",
                InterfaceLanguage::English => "Nothing found",
            }
            .into(),
        )
    }

    /// Selects the area of a current hit and identifies its field.
    pub fn choose_settings_search_hit(&mut self, area: SettingsArea, field: Option<SettingsField>) {
        let listed = self
            .settings_search_hits()
            .into_iter()
            .any(|hit| hit.area == area && hit.field == field);
        if listed {
            if area != SettingsArea::Devices {
                self.stop_device_check();
            }
            self.selected_settings_area = area;
            if let Some(SettingsField::ConnectForm(kind)) = field {
                self.selected_settings_field = Some(SettingsField::AccountConnect);
                self.select_onboarding_provider(kind);
                return;
            }
            self.selected_settings_field = field;
            // Hits that belong to existing **Account**s leave catalog-add mode.
            let exits_catalog = match (area, field) {
                (SettingsArea::Accounts, Some(SettingsField::AccountConnect)) => false,
                (SettingsArea::Accounts, _) => self.settings_account_count() > 0,
                _ => self.settings_account_count() > 0,
            };
            if exits_catalog {
                self.back_to_settings_account();
            }
        }
    }

    /// The field the last chosen search hit names, if that hit named a field.
    pub fn selected_settings_field(&self) -> Option<SettingsField> {
        self.selected_settings_field
    }

    /// Field label in the active **InterfaceLanguage**. Search matches this text.
    pub fn settings_field_label(&self, field: SettingsField) -> String {
        let (german, english) = match field {
            SettingsField::AccountConnect => ("Account verbinden", "Connect account"),
            SettingsField::AccountRemove => ("Alle Kalender", "All calendars"),
            SettingsField::ConnectForm(kind) => return self.settings_connect_form_title(kind),
            SettingsField::WorkDefaultCalendar => {
                ("Standardkalender Arbeit", "Work default calendar")
            }
            SettingsField::PersonalDefaultCalendar => {
                ("Standardkalender Privat", "Personal default calendar")
            }
            SettingsField::WorkQuietHours => ("Ruhezeiten Arbeit", "Work quiet hours"),
            SettingsField::PersonalQuietHours => ("Ruhezeiten Privat", "Personal quiet hours"),
            SettingsField::JitsiBaseUrl => ("Jitsi-Basis-URL", "Jitsi base URL"),
            SettingsField::InterfaceLanguage => ("Sprache", "Language"),
            SettingsField::HubTextSize => ("Schriftgrösse", "Text size"),
            SettingsField::BabelfishOptIn => ("Babelfish einschalten", "Turn Babelfish on"),
            SettingsField::BabelfishOllamaUrl => ("Ollama-URL", "Ollama URL"),
            SettingsField::BabelfishModel => ("Modell", "Model"),
            SettingsField::BabelfishTranslateDefault => ("Übersetzen nach", "Translate to"),
            SettingsField::HubBackupName => ("Name", "Name"),
            SettingsField::HubBackupPassphrase => ("Passphrase", "Passphrase"),
            SettingsField::HubBackupPassphraseAgain => {
                ("Passphrase wiederholen", "Repeat passphrase")
            }
            SettingsField::HubBackupCreate => ("Sicherung erstellen", "Create backup"),
            SettingsField::HubBackupDelete => ("Löschen", "Delete"),
            SettingsField::HubBackupSaveAside => ("Kopie speichern", "Save a copy"),
            SettingsField::HubBackupPath => ("Pfad", "Path"),
            SettingsField::HubBackupImport => ("Importieren", "Import"),
            SettingsField::HubBackupConfirm => ("Ersetzen", "Replace"),
            SettingsField::HubBackupCancel => ("Abbrechen", "Cancel"),
            SettingsField::HubCallMicrophone => ("Mikrofon", "Microphone"),
            SettingsField::HubCallSpeaker => ("Lautsprecher", "Speaker"),
            SettingsField::HubCallCamera => ("Kamera", "Camera"),
            SettingsField::NoiseSuppression => ("Rauschunterdrückung", "Noise suppression"),
            SettingsField::MusicMode => ("Musikmodus", "Music mode"),
            SettingsField::MirrorSelfView => ("Spiegel", "Mirror"),
            SettingsField::JitsiAlwaysMeetingStage => (
                "Jitsi immer im Meeting-Fenster öffnen",
                "Always open Jitsi in the meeting window",
            ),
            SettingsField::NotificationSound => ("Benachrichtigungen", "Notifications"),
            SettingsField::StartAtLogin => ("Beim Anmelden öffnen", "Open at login"),
            SettingsField::LaunchSection => ("Bereich", "Section"),
            SettingsField::SyncInterval => ("Intervall", "Interval"),
            SettingsField::TimeZone => ("Zeitzone", "Time zone"),
            SettingsField::NewsFeeds => ("News-Feeds", "News Feeds"),
            transcription => transcript_field_labels(transcription),
        };
        match self.interface_language {
            InterfaceLanguage::German => german,
            InterfaceLanguage::English => english,
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn every_settings_area_leads_with_its_own_icon() {
        use crate::surface::LucideIcon;

        let icons = [
            (SettingsArea::Accounts, LucideIcon::Users),
            (SettingsArea::Devices, LucideIcon::Mic),
            (SettingsArea::Notifications, LucideIcon::Bell),
            (SettingsArea::Startup, LucideIcon::Power),
            (SettingsArea::Sync, LucideIcon::RefreshCw),
            (SettingsArea::NewsFeeds, LucideIcon::Rss),
            (SettingsArea::Hub, LucideIcon::Settings),
            (SettingsArea::Babelfish, LucideIcon::Sparkles),
            (SettingsArea::Transcription, LucideIcon::AudioLines),
            (SettingsArea::HubBackup, LucideIcon::FileText),
        ];
        for (area, icon) in icons {
            assert_eq!(area.icon(), icon, "{area:?}");
        }
        for (index, (area, _)) in icons.iter().enumerate() {
            for (other, _) in &icons[index + 1..] {
                assert_ne!(area.icon(), other.icon(), "{area:?} and {other:?}");
            }
        }
    }

    #[test]
    fn english_settings_areas_carry_subtitles_and_count_badges() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            babelfish: xbabel_store::BabelfishConfig {
                enabled: true,
                ..xbabel_store::BabelfishConfig::default()
            },
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let areas = hub.settings_areas();
        let accounts = areas
            .iter()
            .find(|area| area.area == SettingsArea::Accounts)
            .expect("accounts");
        assert_eq!(accounts.subtitle, "2 active · 14 providers");
        assert_eq!(accounts.count_badge.as_deref(), Some("2"));
        let hub_area = areas
            .iter()
            .find(|area| area.area == SettingsArea::Hub)
            .expect("hub");
        assert_eq!(hub_area.subtitle, "Language, default calendars, Jitsi");
        assert_eq!(hub_area.count_badge, None);
        let babelfish = areas
            .iter()
            .find(|area| area.area == SettingsArea::Babelfish)
            .expect("babelfish");
        assert_eq!(babelfish.subtitle, "Drafts, local Ollama");
        assert_eq!(babelfish.count_badge.as_deref(), Some("On"));
        let backup = areas
            .iter()
            .find(|area| area.area == SettingsArea::HubBackup)
            .expect("backup");
        assert_eq!(backup.subtitle, "Argon2id + AES-256-GCM");
        assert_eq!(backup.count_badge.as_deref(), Some("0"));
    }

    #[test]
    fn german_settings_lists_konten_hub_babelfish_and_sicherung() {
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
                "Konten".to_string(),
                "Geräte".to_string(),
                "Benachrichtigungen".to_string(),
                "Start".to_string(),
                "Sync".to_string(),
                "News-Feeds".to_string(),
                "Hub".to_string(),
                "Babelfish".to_string(),
                "Transkription".to_string(),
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
                "Devices".to_string(),
                "Notifications".to_string(),
                "Startup".to_string(),
                "Sync".to_string(),
                "News Feeds".to_string(),
                "Hub".to_string(),
                "Babelfish".to_string(),
                "Transcription".to_string(),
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
                SettingsField::HubTextSize,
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
    fn german_search_for_sicherung_hits_the_backup_area_ignoring_case() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("sIcHeRuNg");
        assert_eq!(
            hub.settings_search_hits(),
            vec![
                SettingsSearchHit {
                    area: SettingsArea::HubBackup,
                    field: None,
                    label: "Sicherung".into(),
                },
                SettingsSearchHit {
                    area: SettingsArea::HubBackup,
                    field: Some(SettingsField::HubBackupCreate),
                    label: "Sicherung erstellen".into(),
                },
            ]
        );
    }

    #[test]
    fn german_search_for_sprache_hits_the_interface_and_transcript_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("sprache");
        let fields: Vec<_> = hub
            .settings_search_hits()
            .into_iter()
            .map(|hit| (hit.area, hit.field))
            .collect();
        assert_eq!(
            fields,
            vec![
                (SettingsArea::Hub, Some(SettingsField::InterfaceLanguage)),
                (
                    SettingsArea::Transcription,
                    Some(SettingsField::TranscriptionLanguage)
                ),
                (
                    SettingsArea::Transcription,
                    Some(SettingsField::TranscriptionRequestLanguage)
                ),
            ]
        );
    }

    #[test]
    fn empty_settings_search_keeps_the_selected_area_and_lists_no_hits() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::HubBackup);
        hub.set_settings_search_query("sicherung");
        hub.set_settings_search_query("");
        assert_eq!(hub.selected_settings_area(), SettingsArea::HubBackup);
        assert!(hub.settings_search_hits().is_empty());
    }

    #[test]
    fn german_search_lists_both_quiet_hour_fields_and_opens_none() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("ruhezeiten");
        assert_eq!(hub.selected_settings_area(), SettingsArea::Accounts);
        assert_eq!(
            hub.settings_search_hits(),
            vec![
                SettingsSearchHit {
                    area: SettingsArea::Hub,
                    field: Some(SettingsField::WorkQuietHours),
                    label: "Ruhezeiten Arbeit".into(),
                },
                SettingsSearchHit {
                    area: SettingsArea::Hub,
                    field: Some(SettingsField::PersonalQuietHours),
                    label: "Ruhezeiten Privat".into(),
                },
            ]
        );
    }

    #[test]
    fn choosing_a_search_hit_selects_its_area_and_field_when_that_area_was_closed() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("sprache");
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::InterfaceLanguage));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::InterfaceLanguage)
        );
    }

    #[test]
    fn settings_search_with_no_match_stays_visible_as_an_empty_result() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::HubBackup);
        hub.set_settings_search_query("zzzz");
        assert!(hub.settings_search_hits().is_empty());
        assert_eq!(hub.selected_settings_area(), SettingsArea::HubBackup);
        assert_eq!(
            hub.settings_search_empty_result(),
            Some("Nichts gefunden".to_string())
        );
    }

    #[test]
    fn settings_search_matches_the_new_language_labels_after_a_language_change() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("quiet");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(
            hub.settings_search_hits(),
            vec![
                SettingsSearchHit {
                    area: SettingsArea::Hub,
                    field: Some(SettingsField::WorkQuietHours),
                    label: "Work quiet hours".into(),
                },
                SettingsSearchHit {
                    area: SettingsArea::Hub,
                    field: Some(SettingsField::PersonalQuietHours),
                    label: "Personal quiet hours".into(),
                },
            ]
        );
    }

    #[test]
    fn english_search_for_create_backup_hits_the_hub_backup_create_label() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("create backup");
        assert_eq!(
            hub.settings_search_hits(),
            vec![SettingsSearchHit {
                area: SettingsArea::HubBackup,
                field: Some(SettingsField::HubBackupCreate),
                label: "Create backup".into(),
            }]
        );
    }

    #[test]
    fn german_search_for_importieren_hits_the_hub_backup_import_label() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("importieren");
        assert_eq!(
            hub.settings_search_hits(),
            vec![SettingsSearchHit {
                area: SettingsArea::HubBackup,
                field: Some(SettingsField::HubBackupImport),
                label: "Importieren".into(),
            }]
        );
    }

    #[test]
    fn english_search_for_repeat_passphrase_hits_the_second_hub_backup_passphrase() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("repeat passphrase");
        assert_eq!(
            hub.settings_search_hits(),
            vec![SettingsSearchHit {
                area: SettingsArea::HubBackup,
                field: Some(SettingsField::HubBackupPassphraseAgain),
                label: "Repeat passphrase".into(),
            }]
        );
    }

    #[test]
    fn english_search_for_jitsi_hits_both_jitsi_fields() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("jitsi");
        assert_eq!(
            hub.settings_search_hits(),
            vec![
                SettingsSearchHit {
                    area: SettingsArea::Devices,
                    field: Some(SettingsField::JitsiAlwaysMeetingStage),
                    label: "Always open Jitsi in the meeting window".into(),
                },
                SettingsSearchHit {
                    area: SettingsArea::Hub,
                    field: Some(SettingsField::JitsiBaseUrl),
                    label: "Jitsi base URL".into(),
                },
            ]
        );
    }

    #[test]
    fn german_settings_search_field_is_labelled_suchen() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.settings_search_placeholder(), "Suchen");
    }

    #[test]
    fn hub_backup_area_lists_nothing() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.select_settings_area(SettingsArea::HubBackup);
        assert!(hub.hub_backups().is_empty());
    }

    #[test]
    fn german_notifications_page_is_titled_benachrichtigungen() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let page = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Notifications)
            .expect("Benachrichtigungen");
        assert_eq!(page.name, "Benachrichtigungen");
    }

    #[test]
    fn english_notifications_page_is_titled_notifications() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let page = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Notifications)
            .expect("Notifications");
        assert_eq!(page.name, "Notifications");
    }

    #[test]
    fn german_search_for_benachrichtigungen_opens_the_page_and_marks_the_switch() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Benachrichtigungen");
        let hits = hub.settings_search_hits();
        assert_eq!(
            hits,
            vec![SettingsSearchHit {
                area: SettingsArea::Notifications,
                field: Some(SettingsField::NotificationSound),
                label: "Benachrichtigungen".into(),
            }]
        );
        let hit = &hits[0];
        hub.choose_settings_search_hit(hit.area, hit.field);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Notifications);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::NotificationSound)
        );
    }

    #[test]
    fn english_search_for_notifications_opens_the_page_and_marks_the_switch() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Notifications");
        let hits = hub.settings_search_hits();
        assert_eq!(
            hits,
            vec![SettingsSearchHit {
                area: SettingsArea::Notifications,
                field: Some(SettingsField::NotificationSound),
                label: "Notifications".into(),
            }]
        );
        let hit = &hits[0];
        hub.choose_settings_search_hit(hit.area, hit.field);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Notifications);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::NotificationSound)
        );
    }

    #[test]
    fn german_geraete_area_is_a_flat_page_not_master_detail() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let devices = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.name == "Geräte")
            .expect("Geräte");
        assert_eq!(
            hub.settings_page_shape(devices.area),
            SettingsPageShape::Flat
        );
        assert_eq!(
            hub.settings_page_shape(SettingsArea::Accounts),
            SettingsPageShape::MasterDetail
        );
    }

    #[test]
    fn devices_page_exposes_noise_suppression_music_mode_and_mirror() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let fields = hub.settings_fields(SettingsArea::Devices);
        assert!(fields.contains(&SettingsField::NoiseSuppression));
        assert!(fields.contains(&SettingsField::MusicMode));
        assert!(fields.contains(&SettingsField::MirrorSelfView));
    }

    #[test]
    fn german_devices_page_uses_the_catalog_labels() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let devices = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Devices)
            .expect("Geräte");
        assert_eq!(devices.name, "Geräte");
        assert_eq!(
            hub.settings_field_label(SettingsField::HubCallMicrophone),
            "Mikrofon"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::HubCallSpeaker),
            "Lautsprecher"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::HubCallCamera),
            "Kamera"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::NoiseSuppression),
            "Rauschunterdrückung"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::MusicMode),
            "Musikmodus"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::MirrorSelfView),
            "Spiegel"
        );
    }

    #[test]
    fn english_devices_page_uses_the_catalog_labels() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let devices = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Devices)
            .expect("Devices");
        assert_eq!(devices.name, "Devices");
        assert_eq!(
            hub.settings_field_label(SettingsField::HubCallMicrophone),
            "Microphone"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::HubCallSpeaker),
            "Speaker"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::HubCallCamera),
            "Camera"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::NoiseSuppression),
            "Noise suppression"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::MusicMode),
            "Music mode"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::MirrorSelfView),
            "Mirror"
        );
    }

    #[test]
    fn german_search_for_the_page_title_opens_geraete() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Geräte");
        assert_eq!(
            hub.settings_search_hits(),
            vec![SettingsSearchHit {
                area: SettingsArea::Devices,
                field: None,
                label: "Geräte".into(),
            }]
        );
        hub.choose_settings_search_hit(SettingsArea::Devices, None);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
        assert_eq!(hub.selected_settings_field(), None);
    }

    #[test]
    fn german_search_for_the_english_page_title_does_not_hit() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("Devices");
        assert!(hub.settings_search_hits().is_empty());
    }

    #[test]
    fn english_search_for_the_page_title_opens_devices() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_area(SettingsArea::Hub);
        hub.set_settings_search_query("Devices");
        assert_eq!(
            hub.settings_search_hits(),
            vec![SettingsSearchHit {
                area: SettingsArea::Devices,
                field: None,
                label: "Devices".into(),
            }]
        );
        hub.choose_settings_search_hit(SettingsArea::Devices, None);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
    }
}
