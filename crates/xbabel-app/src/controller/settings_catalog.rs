use super::*;

/// One of the 14 supported onboarding **Provider** modes in the Settings Studio catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingProviderKind {
    TeamsOrg,
    TeamsPersonal,
    GoogleWorkspace,
    AppleIcloud,
    Nextcloud,
    CustomCaldav,
    Ics,
    Slack,
    Matrix,
    NextcloudTalk,
    SipVoip,
    Imap,
    CardDav,
    IpcPlugin,
}

/// Which adaptive onboarding inputs the selected **Provider** needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OnboardingFieldFlags {
    pub name: bool,
    pub url: bool,
    pub username: bool,
    pub secret: bool,
}

/// Read-model for one tile in the 14-**Provider** catalog grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingProviderCatalogEntry {
    pub kind: OnboardingProviderKind,
    pub badge_code: String,
    pub badge_accent_hex: String,
    pub title: String,
    pub capability_summary: String,
    pub security_hint: String,
    pub required_fields: OnboardingFieldFlags,
    pub primary_commit_label: String,
}

/// Right-pane mode for the **Account**s Settings Studio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsStudioPaneMode {
    AccountDetail(AccountId),
    AddProviderCatalog(OnboardingProviderKind),
}

impl HubController {
    /// Right studio pane mode for the **Account**s area (`AccountDetail` vs catalog).
    pub fn settings_studio_pane_mode(&self) -> SettingsStudioPaneMode {
        self.settings_studio_pane.clone()
    }

    /// Boot default: catalog when no **Account**s, otherwise detail for the first **Account**.
    pub(crate) fn initial_settings_studio_pane(&self) -> SettingsStudioPaneMode {
        if let Some(first) = self
            .collect_settings_account_summaries()
            .into_iter()
            .next()
        {
            SettingsStudioPaneMode::AccountDetail(first.account_id)
        } else {
            SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::TeamsOrg)
        }
    }

    /// Opens the 14-**Provider** catalog (e.g. `+ Connect account or service`).
    pub fn open_settings_provider_catalog(&mut self) {
        let kind = match &self.settings_studio_pane {
            SettingsStudioPaneMode::AddProviderCatalog(kind) => *kind,
            SettingsStudioPaneMode::AccountDetail(_) => OnboardingProviderKind::TeamsOrg,
        };
        self.settings_studio_pane = SettingsStudioPaneMode::AddProviderCatalog(kind);
    }

    /// Leaves catalog mode and shows the selected / first **Account** detail when any exist.
    pub fn back_to_settings_account(&mut self) {
        if let Some(account_id) = self.preferred_settings_account_id() {
            self.select_settings_account(account_id);
        }
    }

    /// `Back to account` when **Account**s exist and the catalog is open; otherwise hidden.
    pub fn settings_back_to_account_label(&self) -> Option<&'static str> {
        if self.settings_account_count() == 0 {
            return None;
        }
        if !matches!(
            self.settings_studio_pane,
            SettingsStudioPaneMode::AddProviderCatalog(_)
        ) {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "Zurück zum Account",
            InterfaceLanguage::English => "Back to account",
        })
    }

    fn preferred_settings_account_id(&self) -> Option<AccountId> {
        self.collect_settings_account_summaries()
            .into_iter()
            .next()
            .map(|summary| summary.account_id)
    }

    /// Selects a catalog tile and adapts the onboarding form to that **Provider**.
    pub fn select_onboarding_provider(&mut self, kind: OnboardingProviderKind) {
        self.settings_studio_pane = SettingsStudioPaneMode::AddProviderCatalog(kind);
    }

    /// Adaptive onboarding form read-model for the currently selected catalog **Provider**.
    pub fn settings_onboarding_form(&self) -> OnboardingProviderCatalogEntry {
        let kind = match &self.settings_studio_pane {
            SettingsStudioPaneMode::AddProviderCatalog(kind) => *kind,
            SettingsStudioPaneMode::AccountDetail(_) => OnboardingProviderKind::TeamsOrg,
        };
        self.onboarding_catalog_entry(kind)
    }

    /// Front-surface actions for the onboarding form: exactly one filled-gold commit.
    pub fn settings_onboarding_front_actions(&self) -> &'static [crate::surface::SettingsAction] {
        &[crate::surface::SettingsAction::CommitOrEnter]
    }

    /// The 14 onboarding **Provider** entries in deterministic catalog order.
    pub fn settings_onboarding_catalog(&self) -> Vec<OnboardingProviderCatalogEntry> {
        OnboardingProviderKind::ALL
            .iter()
            .copied()
            .map(|kind| self.onboarding_catalog_entry(kind))
            .collect()
    }

    fn onboarding_catalog_entry(
        &self,
        kind: OnboardingProviderKind,
    ) -> OnboardingProviderCatalogEntry {
        let (badge_code, badge_accent_hex) = kind.badge();
        let title = match kind {
            OnboardingProviderKind::Ics => self.settings_ics_preset().into(),
            OnboardingProviderKind::IpcPlugin => self.settings_chat_plugin_preset().into(),
            other => other.title(self.interface_language).into(),
        };
        OnboardingProviderCatalogEntry {
            kind,
            badge_code: badge_code.into(),
            badge_accent_hex: badge_accent_hex.into(),
            title,
            capability_summary: kind.capability_summary(self.interface_language).into(),
            security_hint: self.onboarding_security_hint(kind).into(),
            required_fields: kind.required_fields(),
            primary_commit_label: self.onboarding_commit_label(kind).into(),
        }
    }

    fn onboarding_security_hint(&self, kind: OnboardingProviderKind) -> &'static str {
        match kind {
            OnboardingProviderKind::TeamsOrg => self.settings_teams_org_hint(),
            OnboardingProviderKind::TeamsPersonal => self.settings_teams_personal_hint(),
            OnboardingProviderKind::GoogleWorkspace => self.settings_google_hint(),
            OnboardingProviderKind::AppleIcloud => self.settings_apple_hint(),
            OnboardingProviderKind::Nextcloud => self.settings_nextcloud_hint(),
            OnboardingProviderKind::CustomCaldav => self.settings_custom_caldav_hint(),
            OnboardingProviderKind::Ics => self.settings_ics_hint(),
            OnboardingProviderKind::Slack => self.settings_slack_hint(),
            OnboardingProviderKind::Matrix => self.settings_matrix_hint(),
            OnboardingProviderKind::NextcloudTalk => self.settings_talk_hint(),
            OnboardingProviderKind::SipVoip => self.settings_sip_hint(),
            OnboardingProviderKind::Imap => self.settings_imap_hint(),
            OnboardingProviderKind::CardDav => self.settings_carddav_hint(),
            OnboardingProviderKind::IpcPlugin => self.settings_plugin_hint(),
        }
    }

    fn onboarding_commit_label(&self, kind: OnboardingProviderKind) -> &'static str {
        match kind {
            OnboardingProviderKind::TeamsOrg | OnboardingProviderKind::TeamsPersonal => {
                self.settings_open_teams_sign_in()
            }
            OnboardingProviderKind::GoogleWorkspace => self.settings_start_google_oauth(),
            OnboardingProviderKind::Ics => self.settings_add_ics(),
            OnboardingProviderKind::AppleIcloud
            | OnboardingProviderKind::Nextcloud
            | OnboardingProviderKind::CustomCaldav
            | OnboardingProviderKind::Slack
            | OnboardingProviderKind::Matrix
            | OnboardingProviderKind::NextcloudTalk
            | OnboardingProviderKind::SipVoip
            | OnboardingProviderKind::Imap
            | OnboardingProviderKind::CardDav
            | OnboardingProviderKind::IpcPlugin => self.settings_discover_calendars(),
        }
    }
}

impl OnboardingProviderKind {
    pub const ALL: [Self; 14] = [
        Self::TeamsOrg,
        Self::TeamsPersonal,
        Self::GoogleWorkspace,
        Self::AppleIcloud,
        Self::Nextcloud,
        Self::CustomCaldav,
        Self::Ics,
        Self::Slack,
        Self::Matrix,
        Self::NextcloudTalk,
        Self::SipVoip,
        Self::Imap,
        Self::CardDav,
        Self::IpcPlugin,
    ];

    pub(crate) fn badge(self) -> (&'static str, &'static str) {
        match self {
            Self::TeamsOrg => ("TO", "#3B49DF"),
            Self::TeamsPersonal => ("TP", "#4F46E5"),
            Self::GoogleWorkspace => ("G", "#1D4ED8"),
            Self::AppleIcloud => ("iC", "#0284C7"),
            Self::Nextcloud => ("NC", "#0369A1"),
            Self::CustomCaldav => ("CD", "#0F766E"),
            Self::Ics => ("ICS", "#475569"),
            Self::Slack => ("SL", "#6D28D9"),
            Self::Matrix => ("MX", "#047857"),
            Self::NextcloudTalk => ("TK", "#0E7490"),
            Self::SipVoip => ("SIP", "#B45309"),
            Self::Imap => ("IM", "#334155"),
            Self::CardDav => ("AB", "#4338CA"),
            Self::IpcPlugin => ("PL", "#52525B"),
        }
    }

    fn title(self, language: InterfaceLanguage) -> &'static str {
        match (self, language) {
            (Self::TeamsOrg, InterfaceLanguage::German) => "Teams Organisation",
            (Self::TeamsOrg, InterfaceLanguage::English) => "Teams Org",
            (Self::TeamsPersonal, InterfaceLanguage::German) => "Teams Privat",
            (Self::TeamsPersonal, InterfaceLanguage::English) => "Teams Personal",
            (Self::GoogleWorkspace, _) => "Google Workspace",
            (Self::AppleIcloud, _) => "Apple iCloud",
            (Self::Nextcloud, _) => "Nextcloud",
            (Self::CustomCaldav, InterfaceLanguage::German) => "Benutzerdefiniertes CalDAV",
            (Self::CustomCaldav, InterfaceLanguage::English) => "Custom CalDAV",
            (Self::Ics, _) => "ICS",
            (Self::Slack, _) => "Slack",
            (Self::Matrix, _) => "Matrix",
            (Self::NextcloudTalk, _) => "Nextcloud Talk / BBB",
            (Self::SipVoip, _) => "SIP / VoIP",
            (Self::Imap, _) => "IMAP",
            (Self::CardDav, _) => "CardDAV",
            (Self::IpcPlugin, InterfaceLanguage::German) => "IPC-Plugin",
            (Self::IpcPlugin, InterfaceLanguage::English) => "IPC Plugin",
        }
    }

    fn capability_summary(self, language: InterfaceLanguage) -> &'static str {
        match (self, language) {
            (Self::TeamsOrg, InterfaceLanguage::German) => {
                "Chat · Kanal · Anruf · Präsenz · Kalenderquelle · Mailquelle · MeetingStage"
            }
            (Self::TeamsOrg, InterfaceLanguage::English) => {
                "Chat · Channel · Call · Presence · CalendarSource · MailSource · MeetingStage"
            }
            (Self::TeamsPersonal, InterfaceLanguage::German) => {
                "Chat · MeetingStage · Kalenderquelle"
            }
            (Self::TeamsPersonal, InterfaceLanguage::English) => {
                "Chat · MeetingStage · CalendarSource"
            }
            (Self::GoogleWorkspace, InterfaceLanguage::German) => {
                "Kalenderquelle · MeetingStage · Adressbuchquelle · Mailquelle"
            }
            (Self::GoogleWorkspace, InterfaceLanguage::English) => {
                "CalendarSource · MeetingStage · AddressBookSource · MailSource"
            }
            (
                Self::AppleIcloud | Self::Nextcloud | Self::CustomCaldav | Self::Ics,
                InterfaceLanguage::German,
            ) => "Kalenderquelle",
            (
                Self::AppleIcloud | Self::Nextcloud | Self::CustomCaldav | Self::Ics,
                InterfaceLanguage::English,
            ) => "CalendarSource",
            (Self::Slack, InterfaceLanguage::German) => "Chat · Kanal",
            (Self::Slack, InterfaceLanguage::English) => "Chat · Channel",
            (Self::Matrix, _) => "Chat",
            (Self::NextcloudTalk, _) => "Chat · MeetingStage",
            (Self::SipVoip, InterfaceLanguage::German) => "Anruf",
            (Self::SipVoip, InterfaceLanguage::English) => "Call",
            (Self::Imap, InterfaceLanguage::German) => "Mailquelle",
            (Self::Imap, InterfaceLanguage::English) => "MailSource",
            (Self::CardDav, InterfaceLanguage::German) => "Adressbuchquelle",
            (Self::CardDav, InterfaceLanguage::English) => "AddressBookSource",
            (Self::IpcPlugin, _) => "Chat",
        }
    }

    fn required_fields(self) -> OnboardingFieldFlags {
        match self {
            Self::TeamsOrg | Self::TeamsPersonal => OnboardingFieldFlags {
                name: true,
                url: false,
                username: false,
                secret: false,
            },
            Self::GoogleWorkspace => OnboardingFieldFlags {
                name: true,
                url: false,
                username: true,
                secret: true,
            },
            Self::Ics => OnboardingFieldFlags {
                name: true,
                url: true,
                username: false,
                secret: false,
            },
            Self::IpcPlugin => OnboardingFieldFlags {
                name: true,
                url: true,
                username: true,
                secret: false,
            },
            Self::AppleIcloud
            | Self::Nextcloud
            | Self::CustomCaldav
            | Self::Slack
            | Self::Matrix
            | Self::NextcloudTalk
            | Self::SipVoip
            | Self::Imap
            | Self::CardDav => OnboardingFieldFlags {
                name: true,
                url: true,
                username: true,
                secret: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    #[test]
    fn settings_onboarding_catalog_lists_fourteen_providers_in_deterministic_order() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        let kinds: Vec<OnboardingProviderKind> = hub
            .settings_onboarding_catalog()
            .into_iter()
            .map(|entry| entry.kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                OnboardingProviderKind::TeamsOrg,
                OnboardingProviderKind::TeamsPersonal,
                OnboardingProviderKind::GoogleWorkspace,
                OnboardingProviderKind::AppleIcloud,
                OnboardingProviderKind::Nextcloud,
                OnboardingProviderKind::CustomCaldav,
                OnboardingProviderKind::Ics,
                OnboardingProviderKind::Slack,
                OnboardingProviderKind::Matrix,
                OnboardingProviderKind::NextcloudTalk,
                OnboardingProviderKind::SipVoip,
                OnboardingProviderKind::Imap,
                OnboardingProviderKind::CardDav,
                OnboardingProviderKind::IpcPlugin,
            ]
        );
    }

    #[test]
    fn settings_onboarding_catalog_entries_carry_badge_summary_hint_fields_and_commit_label() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        let catalog = hub.settings_onboarding_catalog();
        let teams = catalog
            .iter()
            .find(|entry| entry.kind == OnboardingProviderKind::TeamsOrg)
            .expect("Teams Org");
        assert_eq!(teams.badge_code, "TO");
        assert_eq!(teams.badge_accent_hex, "#3B49DF");
        assert_eq!(teams.title, "Teams Org");
        assert!(teams.capability_summary.contains("Chat"));
        assert!(teams.capability_summary.contains("MeetingStage"));
        assert!(teams.security_hint.contains("OS keyring"));
        assert_eq!(
            teams.required_fields,
            OnboardingFieldFlags {
                name: true,
                url: false,
                username: false,
                secret: false,
            }
        );
        assert_eq!(teams.primary_commit_label, hub.settings_open_teams_sign_in());

        let google = catalog
            .iter()
            .find(|entry| entry.kind == OnboardingProviderKind::GoogleWorkspace)
            .expect("Google");
        assert_eq!(google.badge_code, "G");
        assert_eq!(google.title, "Google Workspace");
        assert_eq!(
            google.required_fields,
            OnboardingFieldFlags {
                name: true,
                url: false,
                username: true,
                secret: true,
            }
        );
        assert_eq!(
            google.primary_commit_label,
            hub.settings_start_google_oauth()
        );

        let ics = catalog
            .iter()
            .find(|entry| entry.kind == OnboardingProviderKind::Ics)
            .expect("ICS");
        assert_eq!(ics.primary_commit_label, hub.settings_add_ics());
        assert_eq!(
            ics.required_fields,
            OnboardingFieldFlags {
                name: true,
                url: true,
                username: false,
                secret: false,
            }
        );

        let icloud = catalog
            .iter()
            .find(|entry| entry.kind == OnboardingProviderKind::AppleIcloud)
            .expect("iCloud");
        assert!(icloud.security_hint.contains("app-specific password"));
        assert_eq!(
            icloud.required_fields,
            OnboardingFieldFlags {
                name: true,
                url: true,
                username: true,
                secret: true,
            }
        );
        assert_eq!(
            icloud.primary_commit_label,
            hub.settings_discover_calendars()
        );
    }

    #[test]
    fn empty_hub_defaults_settings_studio_pane_to_provider_catalog() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::TeamsOrg)
        );
    }

    #[test]
    fn configured_accounts_boot_settings_studio_pane_to_account_detail() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");

        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AccountDetail(AccountId("work".into()))
        );
    }

    #[test]
    fn open_provider_catalog_then_back_to_account_returns_to_detail() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        hub.open_settings_provider_catalog();
        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::TeamsOrg)
        );
        assert_eq!(hub.settings_back_to_account_label(), Some("Back to account"));

        hub.back_to_settings_account();
        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AccountDetail(AccountId("work".into()))
        );
        assert_eq!(hub.settings_back_to_account_label(), None);
    }

    #[test]
    fn choosing_catalog_tile_adapts_onboarding_form_for_that_provider() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");

        hub.select_onboarding_provider(OnboardingProviderKind::Ics);
        let form = hub.settings_onboarding_form();
        assert_eq!(form.kind, OnboardingProviderKind::Ics);
        assert_eq!(
            form.required_fields,
            OnboardingFieldFlags {
                name: true,
                url: true,
                username: false,
                secret: false,
            }
        );
        assert_eq!(form.primary_commit_label, hub.settings_add_ics());
        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::Ics)
        );

        hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
        let form = hub.settings_onboarding_form();
        assert_eq!(form.kind, OnboardingProviderKind::Matrix);
        assert!(form.required_fields.secret);
        assert_eq!(
            form.primary_commit_label,
            hub.settings_discover_calendars()
        );
    }

    #[test]
    fn onboarding_front_surface_keeps_one_filled_gold_commit_button() {
        use crate::surface::{settings_front_actions, SurfaceColor};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.select_onboarding_provider(OnboardingProviderKind::AppleIcloud);

        let paints = settings_front_actions(hub.settings_onboarding_front_actions());
        let filled = paints
            .iter()
            .filter(|paint| paint.background == Some(SurfaceColor::Opaque(0xF5_C5_42)))
            .count();
        assert_eq!(filled, 1);
        assert_eq!(paints.len(), 1);
        assert_eq!(
            hub.settings_onboarding_form().primary_commit_label,
            hub.settings_discover_calendars()
        );
    }

    #[test]
    fn settings_search_hit_on_existing_account_field_exits_catalog_mode() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.open_settings_provider_catalog();
        assert!(matches!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(_)
        ));

        hub.set_settings_search_query("Remove account");
        hub.choose_settings_search_hit(
            SettingsArea::Accounts,
            Some(SettingsField::AccountRemove),
        );

        assert_eq!(hub.selected_settings_area(), SettingsArea::Accounts);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::AccountRemove)
        );
        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AccountDetail(AccountId("work".into()))
        );
    }

    #[test]
    fn back_to_settings_account_returns_to_account_detail_after_connect() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(matches!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(_)
        ));

        hub.config.accounts.push(AccountConfig {
            id: AccountId("new".into()),
            display_name: "New Account".into(),
            provider: ProviderKind::Matrix,
            context: ContextKind::Personal,
        });
        hub.back_to_settings_account();

        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AccountDetail(AccountId("new".into()))
        );
        hub.select_settings_account(AccountId("new".into()));
        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AccountDetail(AccountId("new".into()))
        );
    }
}
