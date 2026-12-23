use super::settings_accounts::{AccountCapability, capability_labels};
use super::*;

/// Family of an onboarding **Provider** in the Settings catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingProviderGroup {
    Chat,
    Calendar,
    Mail,
    Contacts,
    Calls,
}

/// One of the 14 supported onboarding **Provider** modes in the Settings Studio catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

/// Stable id of one connect input on the selected **Provider** form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingConnectFieldId {
    Name,
    Url,
    Username,
    Secret,
    DeviceId,
}

/// One named connect input: label, optional placeholder, and whether it is secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingConnectField {
    pub id: OnboardingConnectFieldId,
    pub label: String,
    pub placeholder: Option<String>,
    pub secret: bool,
}

/// Read-model for one tile in the 14-**Provider** catalog grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingProviderCatalogEntry {
    pub kind: OnboardingProviderKind,
    pub group: OnboardingProviderGroup,
    pub badge_code: String,
    pub badge_accent_hex: String,
    pub title: String,
    pub capability_summary: String,
    pub security_hint: String,
    pub required_fields: OnboardingFieldFlags,
    pub fields: Vec<OnboardingConnectField>,
    pub primary_commit_label: String,
    pub show_connect_color: bool,
    pub connect_context: Option<ContextKind>,
}

/// Stored connect values for the selected **Provider** form. `Debug` redacts the secret.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct OnboardingConnectFieldValues {
    pub name: String,
    pub url: String,
    pub username: String,
    pub secret: String,
    pub device_id: String,
}

impl std::fmt::Debug for OnboardingConnectFieldValues {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OnboardingConnectFieldValues")
            .field("name", &self.name)
            .field("url", &self.url)
            .field("username", &self.username)
            .field("secret", &"<redacted>")
            .field("device_id", &self.device_id)
            .finish()
    }
}

/// One catalog group heading for the connect form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingCatalogGroup {
    pub group: OnboardingProviderGroup,
    pub label: String,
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
        if let Some(first) = self.collect_settings_account_summaries().into_iter().next() {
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
        self.show_settings_pane(SettingsStudioPaneMode::AddProviderCatalog(kind));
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
        self.show_settings_pane(SettingsStudioPaneMode::AddProviderCatalog(kind));
    }

    /// Selects a catalog group and the first **Provider** in current catalog order.
    pub fn select_onboarding_group(&mut self, group: OnboardingProviderGroup) {
        let kind = OnboardingProviderKind::ALL
            .into_iter()
            .find(|kind| kind.group() == group)
            .unwrap_or(OnboardingProviderKind::TeamsOrg);
        self.select_onboarding_provider(kind);
    }

    /// Catalog tiles of the currently selected group, in current catalog order.
    pub fn settings_onboarding_catalog_tiles(&self) -> Vec<OnboardingProviderCatalogEntry> {
        let group = self.settings_onboarding_form().group;
        self.settings_onboarding_catalog()
            .into_iter()
            .filter(|entry| entry.group == group)
            .collect()
    }

    /// Stores one visible connect field for the selected **Provider**.
    pub fn set_onboarding_connect_field(
        &mut self,
        id: OnboardingConnectFieldId,
        value: impl Into<String>,
    ) {
        let value = value.into();
        match id {
            OnboardingConnectFieldId::Name => self.onboarding_connect_values.name = value,
            OnboardingConnectFieldId::Url => self.onboarding_connect_values.url = value,
            OnboardingConnectFieldId::Username => self.onboarding_connect_values.username = value,
            OnboardingConnectFieldId::Secret => self.onboarding_connect_values.secret = value,
            OnboardingConnectFieldId::DeviceId => self.onboarding_connect_values.device_id = value,
        }
    }

    /// Visible submit value: a placeholder-only field counts as empty.
    pub fn settings_onboarding_submitted_field_value(
        &self,
        id: OnboardingConnectFieldId,
        visible: &str,
    ) -> String {
        let visible = visible.trim();
        if visible.is_empty() {
            return String::new();
        }
        let placeholder = self
            .settings_onboarding_form()
            .fields
            .into_iter()
            .find(|field| field.id == id)
            .and_then(|field| field.placeholder);
        if placeholder.as_deref() == Some(visible) {
            let apple_default = self.settings_onboarding_form().kind
                == OnboardingProviderKind::AppleIcloud
                && id == OnboardingConnectFieldId::Url
                && visible == "https://caldav.icloud.com";
            if !apple_default {
                return String::new();
            }
        }
        visible.to_string()
    }

    /// Current stored value of one connect field.
    pub fn settings_onboarding_connect_field_value(&self, id: OnboardingConnectFieldId) -> &str {
        match id {
            OnboardingConnectFieldId::Name => &self.onboarding_connect_values.name,
            OnboardingConnectFieldId::Url => &self.onboarding_connect_values.url,
            OnboardingConnectFieldId::Username => &self.onboarding_connect_values.username,
            OnboardingConnectFieldId::Secret => &self.onboarding_connect_values.secret,
            OnboardingConnectFieldId::DeviceId => &self.onboarding_connect_values.device_id,
        }
    }

    pub(super) fn clear_onboarding_connect_fields(&mut self, kind: OnboardingProviderKind) {
        self.onboarding_connect_values = OnboardingConnectFieldValues::default();
        if kind == OnboardingProviderKind::AppleIcloud {
            self.onboarding_connect_values.url = "https://caldav.icloud.com".into();
        }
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

    /// The five connect-catalog groups in Chat, Calendar, Mail, Contacts, Calls order.
    pub fn settings_onboarding_catalog_groups(&self) -> Vec<OnboardingCatalogGroup> {
        [
            OnboardingProviderGroup::Chat,
            OnboardingProviderGroup::Calendar,
            OnboardingProviderGroup::Mail,
            OnboardingProviderGroup::Contacts,
            OnboardingProviderGroup::Calls,
        ]
        .into_iter()
        .map(|group| OnboardingCatalogGroup {
            group,
            label: self.onboarding_group_label(group).into(),
        })
        .collect()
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
            group: kind.group(),
            badge_code: badge_code.into(),
            badge_accent_hex: badge_accent_hex.into(),
            title,
            capability_summary: capability_labels(kind.capabilities(), self.interface_language)
                .join(" · "),
            security_hint: self.onboarding_security_hint(kind).into(),
            required_fields: kind.required_fields(),
            fields: self.onboarding_connect_fields(kind),
            primary_commit_label: self.onboarding_commit_label(kind).into(),
            show_connect_color: kind == OnboardingProviderKind::Ics,
            connect_context: match kind {
                OnboardingProviderKind::TeamsOrg => Some(ContextKind::Work),
                OnboardingProviderKind::TeamsPersonal => Some(ContextKind::Personal),
                _ => None,
            },
        }
    }

    fn onboarding_connect_fields(
        &self,
        kind: OnboardingProviderKind,
    ) -> Vec<OnboardingConnectField> {
        if kind == OnboardingProviderKind::Matrix {
            return vec![
                OnboardingConnectField {
                    id: OnboardingConnectFieldId::Name,
                    label: self.settings_display_name_label().into(),
                    placeholder: None,
                    secret: false,
                },
                OnboardingConnectField {
                    id: OnboardingConnectFieldId::Url,
                    label: self.settings_matrix_url_label().into(),
                    placeholder: Some("https://matrix.example.com".into()),
                    secret: false,
                },
                OnboardingConnectField {
                    id: OnboardingConnectFieldId::Username,
                    label: self.settings_matrix_user_label().into(),
                    placeholder: Some("@user:example.org".into()),
                    secret: false,
                },
                OnboardingConnectField {
                    id: OnboardingConnectFieldId::Secret,
                    label: self.settings_matrix_token_label().into(),
                    placeholder: None,
                    secret: true,
                },
                OnboardingConnectField {
                    id: OnboardingConnectFieldId::DeviceId,
                    label: self.settings_matrix_device_label().into(),
                    placeholder: Some("XBABEL".into()),
                    secret: false,
                },
            ];
        }
        let flags = kind.required_fields();
        // Only the Apple form has examples for name, username and password.
        let apple = kind == OnboardingProviderKind::AppleIcloud;
        let example = |text: &str| apple.then(|| text.to_string());
        let mut fields = Vec::new();
        if flags.name {
            fields.push(OnboardingConnectField {
                id: OnboardingConnectFieldId::Name,
                label: self.onboarding_name_field_label(kind).into(),
                placeholder: example(self.settings_name_placeholder()),
                secret: false,
            });
        }
        if flags.url {
            fields.push(OnboardingConnectField {
                id: OnboardingConnectFieldId::Url,
                label: self.onboarding_url_field_label(kind).into(),
                placeholder: self.onboarding_url_placeholder(kind).map(str::to_string),
                secret: false,
            });
        }
        if flags.username {
            fields.push(OnboardingConnectField {
                id: OnboardingConnectFieldId::Username,
                label: self.onboarding_username_field_label(kind).into(),
                placeholder: example(self.settings_username_placeholder()),
                secret: false,
            });
        }
        if flags.secret {
            fields.push(OnboardingConnectField {
                id: OnboardingConnectFieldId::Secret,
                label: self.onboarding_secret_field_label(kind).into(),
                placeholder: example(self.settings_password_placeholder()),
                secret: true,
            });
        }
        fields
    }

    fn onboarding_name_field_label(&self, kind: OnboardingProviderKind) -> &'static str {
        match kind {
            OnboardingProviderKind::Slack
            | OnboardingProviderKind::NextcloudTalk
            | OnboardingProviderKind::IpcPlugin
            | OnboardingProviderKind::SipVoip => self.settings_display_name_label(),
            _ => self.settings_name_label(),
        }
    }

    fn onboarding_url_field_label(&self, kind: OnboardingProviderKind) -> &'static str {
        match kind {
            OnboardingProviderKind::Imap => self.settings_imap_host_label(),
            OnboardingProviderKind::CardDav => self.settings_carddav_url_label(),
            OnboardingProviderKind::NextcloudTalk => self.settings_talk_url_label(),
            OnboardingProviderKind::IpcPlugin => self.settings_plugin_command_label(),
            OnboardingProviderKind::SipVoip => self.settings_sip_registrar_label(),
            OnboardingProviderKind::AppleIcloud | OnboardingProviderKind::CustomCaldav => {
                self.settings_caldav_url_label()
            }
            OnboardingProviderKind::Nextcloud => self.settings_nextcloud_url_label(),
            OnboardingProviderKind::Ics => self.settings_ics_url_label(),
            _ => self.settings_server_url_label(),
        }
    }

    fn onboarding_username_field_label(&self, kind: OnboardingProviderKind) -> &'static str {
        match kind {
            OnboardingProviderKind::GoogleWorkspace => self.settings_google_client_label(),
            OnboardingProviderKind::Imap => self.settings_imap_user_label(),
            OnboardingProviderKind::CardDav => self.settings_carddav_user_label(),
            OnboardingProviderKind::NextcloudTalk => self.settings_talk_user_label(),
            OnboardingProviderKind::IpcPlugin => self.settings_plugin_args_label(),
            OnboardingProviderKind::SipVoip => self.settings_sip_user_label(),
            OnboardingProviderKind::AppleIcloud => self.settings_apple_id_label(),
            _ => self.settings_plain_username_label(),
        }
    }

    fn onboarding_secret_field_label(&self, kind: OnboardingProviderKind) -> &'static str {
        match kind {
            OnboardingProviderKind::GoogleWorkspace => self.settings_google_secret_label(),
            OnboardingProviderKind::Imap => self.settings_imap_secret_label(),
            OnboardingProviderKind::CardDav => self.settings_carddav_secret_label(),
            OnboardingProviderKind::Slack => self.settings_slack_secret_label(),
            OnboardingProviderKind::NextcloudTalk => self.settings_talk_secret_label(),
            OnboardingProviderKind::SipVoip => self.settings_sip_secret_label(),
            OnboardingProviderKind::AppleIcloud => self.settings_apple_secret_label(),
            OnboardingProviderKind::Nextcloud => self.settings_app_password_label(),
            _ => self.settings_password_label(),
        }
    }

    fn onboarding_url_placeholder(&self, kind: OnboardingProviderKind) -> Option<&'static str> {
        match kind {
            OnboardingProviderKind::AppleIcloud => Some("https://caldav.icloud.com"),
            OnboardingProviderKind::Imap => Some("imap.example.com"),
            OnboardingProviderKind::CardDav => {
                Some("https://example.com/addressbooks/user/default/")
            }
            OnboardingProviderKind::NextcloudTalk => Some("https://cloud.example.lan"),
            OnboardingProviderKind::IpcPlugin => Some("/usr/local/bin/xbabel-chat-plugin"),
            OnboardingProviderKind::SipVoip => Some("sip:pbx.example.com"),
            OnboardingProviderKind::Ics => Some("https://example.com/calendar.ics"),
            OnboardingProviderKind::Nextcloud => Some("https://cloud.example.com"),
            OnboardingProviderKind::CustomCaldav => Some("https://caldav.example.com"),
            // No URL field, or (Matrix) its own field list above.
            OnboardingProviderKind::Slack
            | OnboardingProviderKind::Matrix
            | OnboardingProviderKind::TeamsOrg
            | OnboardingProviderKind::TeamsPersonal
            | OnboardingProviderKind::GoogleWorkspace => None,
        }
    }

    fn onboarding_group_label(&self, group: OnboardingProviderGroup) -> &'static str {
        match group {
            OnboardingProviderGroup::Chat => self.settings_onboarding_group_chat(),
            OnboardingProviderGroup::Calendar => self.settings_onboarding_group_calendar(),
            OnboardingProviderGroup::Mail => self.settings_onboarding_group_mail(),
            OnboardingProviderGroup::Contacts => self.settings_onboarding_group_contacts(),
            OnboardingProviderGroup::Calls => self.settings_onboarding_group_calls(),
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
            OnboardingProviderKind::Slack
            | OnboardingProviderKind::Matrix
            | OnboardingProviderKind::NextcloudTalk
            | OnboardingProviderKind::IpcPlugin
            | OnboardingProviderKind::SipVoip
            | OnboardingProviderKind::Imap
            | OnboardingProviderKind::CardDav => self.settings_connect_account(),
            OnboardingProviderKind::AppleIcloud
            | OnboardingProviderKind::Nextcloud
            | OnboardingProviderKind::CustomCaldav => self.settings_discover_calendars(),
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

    fn group(self) -> OnboardingProviderGroup {
        match self {
            Self::Slack
            | Self::Matrix
            | Self::NextcloudTalk
            | Self::TeamsOrg
            | Self::TeamsPersonal
            | Self::IpcPlugin => OnboardingProviderGroup::Chat,
            Self::AppleIcloud
            | Self::GoogleWorkspace
            | Self::Nextcloud
            | Self::CustomCaldav
            | Self::Ics => OnboardingProviderGroup::Calendar,
            Self::Imap => OnboardingProviderGroup::Mail,
            Self::CardDav => OnboardingProviderGroup::Contacts,
            Self::SipVoip => OnboardingProviderGroup::Calls,
        }
    }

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

    fn capabilities(self) -> &'static [AccountCapability] {
        use AccountCapability::*;
        match self {
            Self::TeamsOrg => &[Chat, Channel, Call, Presence, Calendar, Mail, Meeting],
            Self::TeamsPersonal => &[Chat, Meeting, Calendar],
            Self::GoogleWorkspace => &[Calendar, Meeting, AddressBook, Mail],
            Self::AppleIcloud | Self::Nextcloud | Self::CustomCaldav | Self::Ics => &[Calendar],
            Self::Slack => &[Chat, Channel],
            Self::Matrix | Self::IpcPlugin => &[Chat],
            Self::NextcloudTalk => &[Chat, Meeting],
            Self::SipVoip => &[Call],
            Self::Imap => &[Mail],
            Self::CardDav => &[AddressBook],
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
            Self::Slack => OnboardingFieldFlags {
                name: true,
                url: false,
                username: false,
                secret: true,
            },
            Self::AppleIcloud
            | Self::Nextcloud
            | Self::CustomCaldav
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
#[path = "settings_catalog_tests.rs"]
mod tests;
