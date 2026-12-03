use super::*;

/// One **Settings** **Account** row in the Master list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountSummary {
    pub account_id: AccountId,
    pub title: String,
    pub context: ContextKind,
    pub provider_badge_code: String,
    pub provider_badge_accent_hex: String,
    pub provider_kind_label: String,
    pub identity: String,
    pub status: SettingsAccountStatus,
    pub status_text: String,
    pub capability_tags: Vec<String>,
}

/// Selected **Account** detail card in the **Settings** studio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountDetail {
    pub account_id: AccountId,
    pub title: String,
    pub context: ContextKind,
    pub provider_badge_code: String,
    pub provider_badge_accent_hex: String,
    pub provider_kind_label: String,
    pub identity: String,
    pub status: SettingsAccountStatus,
    pub status_text: String,
    pub capability_tags: Vec<String>,
    pub security_session_line: String,
    pub error_banner: Option<String>,
    pub actions: Vec<SettingsAccountAction>,
    pub calendar_sources: Vec<SettingsAccountCalendarRow>,
}

/// One owned **CalendarSource** row on an **Account** detail card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountCalendarRow {
    pub source_id: String,
    pub name: String,
    pub color_hex: String,
    pub access_label: String,
    pub enabled: bool,
    pub default_for_work: bool,
    pub default_for_personal: bool,
}

/// **Provider**-appropriate action on an **Account** detail card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAccountAction {
    OpenTeamsWindow,
    HeadlessStart,
    ProbeSession,
    Stop,
    SyncNow,
    Remove,
}

/// Live status for a **Settings** **Account** row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAccountStatus {
    Ok,
    Warning,
    Error,
}

/// **Account**s grouped under one **Context** heading in the Master list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountGroup {
    pub context: ContextKind,
    pub accounts: Vec<SettingsAccountSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StudioProvider {
    TeamsOrg,
    TeamsPersonal,
    Google,
    AppleIcloud,
    Nextcloud,
    CustomCaldav,
    Ics,
    Slack,
    Matrix,
    Talk,
    Sip,
    Imap,
    CardDav,
    Plugin,
}

impl HubController {
    /// Unified **Settings** **Account** list grouped by **Context**, filtered by the active
    /// **Context** filter and the **Settings** search query.
    pub fn settings_account_groups(&self) -> Vec<SettingsAccountGroup> {
        self.group_settings_accounts(true)
    }

    /// Total configured **Settings** **Account** rows before **Context**/search filters.
    pub fn settings_account_count(&self) -> usize {
        self.collect_settings_account_summaries().len()
    }

    /// Select an **Account** for the **Settings** detail studio pane.
    pub fn select_settings_account(&mut self, account_id: AccountId) {
        self.selected_settings_account_id = Some(account_id.clone());
        let present = self
            .collect_settings_account_summaries()
            .iter()
            .any(|summary| summary.account_id == account_id);
        if present {
            self.settings_studio_pane = SettingsStudioPaneMode::AccountDetail(account_id);
        }
    }

    /// Clear the **Settings** detail selection.
    pub fn clear_settings_account_selection(&mut self) {
        self.selected_settings_account_id = None;
        if let Some(account_id) = self
            .collect_settings_account_summaries()
            .into_iter()
            .next()
            .map(|summary| summary.account_id)
        {
            self.select_settings_account(account_id);
        } else {
            self.open_settings_provider_catalog();
        }
    }

    /// Currently selected **Settings** **Account**, if any.
    pub fn selected_settings_account_id(&self) -> Option<&AccountId> {
        match &self.settings_studio_pane {
            SettingsStudioPaneMode::AccountDetail(account_id) => Some(account_id),
            SettingsStudioPaneMode::AddProviderCatalog(_) => {
                self.selected_settings_account_id.as_ref()
            }
        }
    }

    /// Detail card for the selected **Settings** **Account**.
    pub fn settings_account_detail(&self) -> Option<SettingsAccountDetail> {
        let account_id = match &self.settings_studio_pane {
            SettingsStudioPaneMode::AccountDetail(account_id) => account_id.clone(),
            SettingsStudioPaneMode::AddProviderCatalog(_) => return None,
        };
        let summary = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| summary.account_id == account_id)?;
        let provider = self.studio_provider_for_summary(&summary);
        let calendar_sources = self.calendar_rows_for_account(&summary.account_id);
        let error_banner = self.error_banner_for_account(&summary.account_id);
        Some(SettingsAccountDetail {
            account_id: summary.account_id,
            title: summary.title,
            context: summary.context,
            provider_badge_code: summary.provider_badge_code,
            provider_badge_accent_hex: summary.provider_badge_accent_hex,
            provider_kind_label: summary.provider_kind_label,
            identity: summary.identity,
            status: summary.status,
            status_text: summary.status_text,
            capability_tags: summary.capability_tags,
            security_session_line: provider.security_session_line(self).into(),
            error_banner,
            actions: provider.detail_actions(),
            calendar_sources,
        })
    }

    fn error_banner_for_account(&self, account_id: &AccountId) -> Option<String> {
        let owns_source = |source_id: &str| {
            self.config
                .calendar_sources
                .iter()
                .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .mail_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .address_book_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
        };
        let message = self
            .last_sync_errors
            .iter()
            .find(|error| owns_source(&error.source_id))
            .map(|error| error.message.as_str())?;
        Some(self.settings_shown_message(message))
    }

    fn calendar_rows_for_account(&self, account_id: &AccountId) -> Vec<SettingsAccountCalendarRow> {
        let work_default = self.config.work_default_calendar_id.as_deref();
        let personal_default = self.config.personal_default_calendar_id.as_deref();
        self.config
            .calendar_sources
            .iter()
            .filter(|source| &source.account_id == account_id)
            .map(|source| SettingsAccountCalendarRow {
                source_id: source.id.clone(),
                name: source.name.clone(),
                color_hex: source.color_hex.clone(),
                access_label: self.settings_access_label(source.writable).into(),
                enabled: source.enabled,
                default_for_work: work_default == Some(source.id.as_str()),
                default_for_personal: personal_default == Some(source.id.as_str()),
            })
            .collect()
    }

    fn studio_provider_for_summary(&self, summary: &SettingsAccountSummary) -> StudioProvider {
        if let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|account| account.id == summary.account_id)
        {
            return self.studio_provider_for_account(&account.id, account.provider.clone());
        }
        if let Some(source) = self
            .config
            .calendar_sources
            .iter()
            .find(|source| source.account_id == summary.account_id)
        {
            return self.studio_provider_for_calendar(source);
        }
        if self
            .config
            .mail_sources
            .iter()
            .any(|source| source.account_id == summary.account_id)
        {
            return StudioProvider::Imap;
        }
        if self
            .config
            .address_book_sources
            .iter()
            .any(|source| source.account_id == summary.account_id)
        {
            return StudioProvider::CardDav;
        }
        if self
            .config
            .sip_endpoints
            .iter()
            .any(|endpoint| endpoint.account_id == summary.account_id)
        {
            return StudioProvider::Sip;
        }
        if self
            .config
            .matrix_accounts
            .iter()
            .any(|account| account.account_id == summary.account_id)
        {
            return StudioProvider::Matrix;
        }
        if self
            .config
            .slack_accounts
            .iter()
            .any(|account| account.account_id == summary.account_id)
        {
            return StudioProvider::Slack;
        }
        if self
            .config
            .talk_accounts
            .iter()
            .any(|account| account.account_id == summary.account_id)
        {
            return StudioProvider::Talk;
        }
        StudioProvider::Plugin
    }

    fn group_settings_accounts(&self, apply_filters: bool) -> Vec<SettingsAccountGroup> {
        let summaries = self.collect_settings_account_summaries();
        let query = self.settings_search_query.to_lowercase();
        let mut groups = Vec::new();
        for context in [ContextKind::Work, ContextKind::Personal] {
            if apply_filters && !self.context_filter.matches(context) {
                continue;
            }
            let accounts: Vec<_> = summaries
                .iter()
                .filter(|summary| summary.context == context)
                .filter(|summary| {
                    !apply_filters
                        || query.is_empty()
                        || summary.title.to_lowercase().contains(&query)
                        || summary.identity.to_lowercase().contains(&query)
                        || summary.provider_kind_label.to_lowercase().contains(&query)
                        || summary.provider_badge_code.to_lowercase().contains(&query)
                        || summary
                            .capability_tags
                            .iter()
                            .any(|tag| tag.to_lowercase().contains(&query))
                })
                .cloned()
                .collect();
            if !accounts.is_empty() {
                groups.push(SettingsAccountGroup { context, accounts });
            }
        }
        groups
    }

    pub(crate) fn collect_settings_account_summaries(&self) -> Vec<SettingsAccountSummary> {
        let mut summaries = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for account in &self.config.accounts {
            seen.insert(account.id.clone());
            summaries.push(self.summary_for_configured_account(account));
        }
        for source in &self.config.calendar_sources {
            if seen.insert(source.account_id.clone()) {
                let provider = self.studio_provider_for_calendar(source);
                summaries.push(self.summary_from_parts(
                    source.account_id.clone(),
                    source.name.clone(),
                    source.context,
                    provider,
                    self.identity_for_calendar(source),
                ));
            }
        }
        for source in &self.config.mail_sources {
            if seen.insert(source.account_id.clone()) {
                summaries.push(
                    self.summary_from_parts(
                        source.account_id.clone(),
                        source.name.clone(),
                        source.context,
                        StudioProvider::Imap,
                        source
                            .username
                            .clone()
                            .unwrap_or_else(|| source.url.clone()),
                    ),
                );
            }
        }
        for source in &self.config.address_book_sources {
            if seen.insert(source.account_id.clone()) {
                summaries.push(
                    self.summary_from_parts(
                        source.account_id.clone(),
                        source.name.clone(),
                        source.context,
                        StudioProvider::CardDav,
                        source
                            .username
                            .clone()
                            .unwrap_or_else(|| source.url.clone()),
                    ),
                );
            }
        }
        for endpoint in &self.config.sip_endpoints {
            if seen.insert(endpoint.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    endpoint.account_id.clone(),
                    endpoint.name.clone(),
                    endpoint.context,
                    StudioProvider::Sip,
                    format!("{} · {}", endpoint.registrar, endpoint.username),
                ));
            }
        }
        for account in &self.config.matrix_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Matrix,
                    account.user_id.clone(),
                ));
            }
        }
        for account in &self.config.slack_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Slack,
                    format!("{} · {}", account.team_name, account.user_id),
                ));
            }
        }
        for account in &self.config.talk_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Talk,
                    account.base_url.clone(),
                ));
            }
        }
        for account in &self.config.plugin_accounts {
            if seen.insert(account.account_id.clone()) {
                summaries.push(self.summary_from_parts(
                    account.account_id.clone(),
                    account.name.clone(),
                    account.context,
                    StudioProvider::Plugin,
                    account.command.clone(),
                ));
            }
        }
        summaries
    }

    fn summary_for_configured_account(
        &self,
        account: &xbabel_store::AccountConfig,
    ) -> SettingsAccountSummary {
        let provider = self.studio_provider_for_account(&account.id, account.provider.clone());
        let identity = self.identity_for_account(&account.id, provider);
        self.summary_from_parts(
            account.id.clone(),
            account.display_name.clone(),
            account.context,
            provider,
            identity,
        )
    }

    fn summary_from_parts(
        &self,
        account_id: AccountId,
        title: String,
        context: ContextKind,
        provider: StudioProvider,
        identity: String,
    ) -> SettingsAccountSummary {
        let (badge, accent) = provider.badge();
        let (status, status_text) = self.live_status_for(&account_id);
        SettingsAccountSummary {
            account_id,
            title,
            context,
            provider_badge_code: badge.into(),
            provider_badge_accent_hex: accent.into(),
            provider_kind_label: provider.kind_label(self.interface_language).into(),
            identity,
            status,
            status_text,
            capability_tags: provider
                .capability_tags(self.interface_language)
                .iter()
                .copied()
                .map(str::to_string)
                .collect(),
        }
    }

    /// Group heading for the Master list in the active **InterfaceLanguage**.
    pub fn settings_account_group_heading(&self, context: ContextKind) -> String {
        match context {
            ContextKind::Work => self.calendar_context_work().into(),
            ContextKind::Personal => self.calendar_context_personal().into(),
        }
    }

    /// Label for a detail-card action in the active **InterfaceLanguage**.
    pub fn settings_account_action_label(&self, action: SettingsAccountAction) -> String {
        match action {
            SettingsAccountAction::OpenTeamsWindow => self.settings_teams_open_window().into(),
            SettingsAccountAction::HeadlessStart => self.settings_teams_without_window().into(),
            SettingsAccountAction::ProbeSession => self.settings_teams_check_session().into(),
            SettingsAccountAction::Stop => match self.interface_language {
                InterfaceLanguage::German => "Stoppen".into(),
                InterfaceLanguage::English => "Stop".into(),
            },
            SettingsAccountAction::SyncNow => match self.interface_language {
                InterfaceLanguage::German => "Jetzt synchronisieren".into(),
                InterfaceLanguage::English => "Sync now".into(),
            },
            SettingsAccountAction::Remove => self.settings_delete_account().into(),
        }
    }

    /// Default-calendar badge for a **CalendarSource** row in the active **InterfaceLanguage**.
    pub fn settings_default_calendar_badge(&self, context: ContextKind) -> String {
        match (self.interface_language, context) {
            (InterfaceLanguage::German, ContextKind::Work) => "Standard Arbeit".into(),
            (InterfaceLanguage::German, ContextKind::Personal) => "Standard Privat".into(),
            (InterfaceLanguage::English, ContextKind::Work) => "Default Work".into(),
            (InterfaceLanguage::English, ContextKind::Personal) => "Default Personal".into(),
        }
    }

    fn live_status_for(&self, account_id: &AccountId) -> (SettingsAccountStatus, String) {
        let owns_source = |source_id: &str| {
            self.config
                .calendar_sources
                .iter()
                .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .mail_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
                || self
                    .config
                    .address_book_sources
                    .iter()
                    .any(|source| source.id == source_id && &source.account_id == account_id)
        };
        if self
            .last_sync_errors
            .iter()
            .any(|error| owns_source(&error.source_id))
        {
            return (
                SettingsAccountStatus::Error,
                match self.interface_language {
                    InterfaceLanguage::German => "Sync-Fehler",
                    InterfaceLanguage::English => "Sync error",
                }
                .into(),
            );
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            let health = self.sip_registrar.health(&endpoint.id);
            if !endpoint.enabled || matches!(health, Some(SessionHealth::Offline) | None) {
                return (
                    SettingsAccountStatus::Warning,
                    match self.interface_language {
                        InterfaceLanguage::German => "Offline",
                        InterfaceLanguage::English => "Offline",
                    }
                    .into(),
                );
            }
            if matches!(health, Some(SessionHealth::NeedsSignIn)) {
                return (
                    SettingsAccountStatus::Warning,
                    match self.interface_language {
                        InterfaceLanguage::German => "Anmeldung nötig",
                        InterfaceLanguage::English => "Needs sign-in",
                    }
                    .into(),
                );
            }
        }
        (
            SettingsAccountStatus::Ok,
            match self.interface_language {
                InterfaceLanguage::German => "Bereit",
                InterfaceLanguage::English => "Ready",
            }
            .into(),
        )
    }

    fn studio_provider_for_account(
        &self,
        account_id: &AccountId,
        provider: ProviderKind,
    ) -> StudioProvider {
        match provider {
            ProviderKind::TeamsOrg => StudioProvider::TeamsOrg,
            ProviderKind::TeamsPersonal => StudioProvider::TeamsPersonal,
            ProviderKind::Slack => StudioProvider::Slack,
            ProviderKind::Matrix => StudioProvider::Matrix,
            ProviderKind::NextcloudTalk => StudioProvider::Talk,
            ProviderKind::Sip => StudioProvider::Sip,
            ProviderKind::ExternalPlugin(kind) => match kind.as_str() {
                "google-calendar" => StudioProvider::Google,
                "ics" => StudioProvider::Ics,
                "imap" => StudioProvider::Imap,
                "carddav" => StudioProvider::CardDav,
                "caldav" => self
                    .config
                    .calendar_sources
                    .iter()
                    .find(|source| &source.account_id == account_id)
                    .map(|source| self.studio_provider_for_calendar(source))
                    .unwrap_or(StudioProvider::CustomCaldav),
                _ => StudioProvider::Plugin,
            },
            ProviderKind::Jitsi
            | ProviderKind::GoogleMeet
            | ProviderKind::Zoom
            | ProviderKind::BigBlueButton => StudioProvider::Plugin,
        }
    }

    fn studio_provider_for_calendar(&self, source: &CalendarSourceConfig) -> StudioProvider {
        match source.kind {
            CalendarSourceKind::OutlookTeams => {
                if self.config.accounts.iter().any(|account| {
                    account.id == source.account_id
                        && account.provider == ProviderKind::TeamsPersonal
                }) {
                    StudioProvider::TeamsPersonal
                } else {
                    StudioProvider::TeamsOrg
                }
            }
            CalendarSourceKind::GoogleCalendar => StudioProvider::Google,
            CalendarSourceKind::IcsFeed => StudioProvider::Ics,
            CalendarSourceKind::CalDav => {
                let url = source.url.to_lowercase();
                if url.contains("icloud.com") {
                    StudioProvider::AppleIcloud
                } else if url.contains("nextcloud") || url.contains("/remote.php/dav") {
                    StudioProvider::Nextcloud
                } else {
                    StudioProvider::CustomCaldav
                }
            }
        }
    }

    fn identity_for_account(&self, account_id: &AccountId, provider: StudioProvider) -> String {
        if let Some(source) = self
            .config
            .calendar_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            let identity = self.identity_for_calendar(source);
            if !identity.is_empty() {
                return identity;
            }
        }
        if let Some(source) = self
            .config
            .mail_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            return source
                .username
                .clone()
                .unwrap_or_else(|| source.url.clone());
        }
        if let Some(source) = self
            .config
            .address_book_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            return source
                .username
                .clone()
                .unwrap_or_else(|| source.url.clone());
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            return format!("{} · {}", endpoint.registrar, endpoint.username);
        }
        if let Some(account) = self
            .config
            .matrix_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.user_id.clone();
        }
        if let Some(account) = self
            .config
            .slack_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return format!("{} · {}", account.team_name, account.user_id);
        }
        if let Some(account) = self
            .config
            .talk_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.base_url.clone();
        }
        if let Some(account) = self
            .config
            .plugin_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.command.clone();
        }
        let _ = provider;
        account_id.0.clone()
    }

    fn identity_for_calendar(&self, source: &CalendarSourceConfig) -> String {
        match (&source.username, source.url.as_str()) {
            (Some(user), url) if !url.is_empty() && source.kind == CalendarSourceKind::CalDav => {
                format!("{user} · {url}")
            }
            (Some(user), _) => user.clone(),
            (None, url) if !url.is_empty() && source.kind == CalendarSourceKind::IcsFeed => {
                url.to_string()
            }
            _ => String::new(),
        }
    }
}

impl StudioProvider {
    fn badge(self) -> (&'static str, &'static str) {
        match self {
            Self::TeamsOrg => ("TO", "#3B49DF"),
            Self::TeamsPersonal => ("TP", "#4F46E5"),
            Self::Google => ("G", "#1D4ED8"),
            Self::AppleIcloud => ("iC", "#0284C7"),
            Self::Nextcloud => ("NC", "#0369A1"),
            Self::CustomCaldav => ("CD", "#0F766E"),
            Self::Ics => ("ICS", "#475569"),
            Self::Slack => ("SL", "#6D28D9"),
            Self::Matrix => ("MX", "#047857"),
            Self::Talk => ("TK", "#0E7490"),
            Self::Sip => ("SIP", "#B45309"),
            Self::Imap => ("IM", "#334155"),
            Self::CardDav => ("AB", "#4338CA"),
            Self::Plugin => ("PL", "#52525B"),
        }
    }

    fn kind_label(self, language: InterfaceLanguage) -> &'static str {
        match (self, language) {
            (Self::TeamsOrg, _) => "Microsoft Teams · Org",
            (Self::TeamsPersonal, _) => "Microsoft Teams · Personal",
            (Self::Google, _) => "Google Workspace · OAuth PKCE",
            (Self::AppleIcloud, _) => "Apple iCloud · CalDAV",
            (Self::Nextcloud, _) => "Nextcloud · CalDAV",
            (Self::CustomCaldav, _) => "Custom CalDAV",
            (Self::Ics, _) => "ICS",
            (Self::Slack, _) => "Slack · Web API",
            (Self::Matrix, _) => "Matrix · E2EE",
            (Self::Talk, _) => "Nextcloud Talk · OCS",
            (Self::Sip, _) => "SIP / VoIP · Softphone",
            (Self::Imap, _) => "IMAP",
            (Self::CardDav, _) => "CardDAV",
            (Self::Plugin, _) => "IPC Plugin",
        }
    }

    fn capability_tags(self, language: InterfaceLanguage) -> &'static [&'static str] {
        let _ = language;
        match self {
            Self::TeamsOrg => &[
                "Chat",
                "Channel",
                "Call",
                "Presence",
                "CalendarSource",
                "MailSource",
                "MeetingStage",
            ],
            Self::TeamsPersonal => &["Chat", "MeetingStage", "CalendarSource"],
            Self::Google => &[
                "CalendarSource",
                "MeetingStage",
                "AddressBookSource",
                "MailSource",
            ],
            Self::AppleIcloud | Self::Nextcloud | Self::CustomCaldav | Self::Ics => {
                &["CalendarSource"]
            }
            Self::Slack => &["Chat", "Channel"],
            Self::Matrix => &["Chat"],
            Self::Talk => &["Chat", "MeetingStage"],
            Self::Sip => &["Call"],
            Self::Imap => &["MailSource"],
            Self::CardDav => &["AddressBookSource"],
            Self::Plugin => &["Chat"],
        }
    }

    fn security_session_line(self, hub: &HubController) -> &'static str {
        match self {
            Self::TeamsOrg => hub.settings_teams_org_hint(),
            Self::TeamsPersonal => hub.settings_teams_personal_hint(),
            Self::Google => hub.settings_google_hint(),
            Self::AppleIcloud => hub.settings_apple_hint(),
            Self::Nextcloud => hub.settings_nextcloud_hint(),
            Self::CustomCaldav => hub.settings_custom_caldav_hint(),
            Self::Ics => hub.settings_ics_hint(),
            Self::Slack => hub.settings_slack_hint(),
            Self::Matrix => hub.settings_matrix_hint(),
            Self::Talk => hub.settings_talk_hint(),
            Self::Sip => hub.settings_sip_hint(),
            Self::Imap => hub.settings_imap_hint(),
            Self::CardDav => hub.settings_carddav_hint(),
            Self::Plugin => hub.settings_plugin_hint(),
        }
    }

    fn detail_actions(self) -> Vec<SettingsAccountAction> {
        match self {
            Self::TeamsOrg | Self::TeamsPersonal => vec![
                SettingsAccountAction::OpenTeamsWindow,
                SettingsAccountAction::HeadlessStart,
                SettingsAccountAction::ProbeSession,
                SettingsAccountAction::Stop,
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::Remove,
            ],
            _ => vec![
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::Remove,
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn empty_hub_exposes_empty_settings_account_groups() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(hub.settings_account_groups().is_empty());
    }

    #[test]
    fn settings_account_list_groups_configured_accounts_by_context() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Microsoft Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
            ],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].context, ContextKind::Work);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(groups[0].accounts[0].account_id, AccountId("work".into()));
        assert_eq!(groups[0].accounts[0].title, "Example AG");
        assert_eq!(groups[1].context, ContextKind::Personal);
        assert_eq!(groups[1].accounts.len(), 1);
        assert_eq!(
            groups[1].accounts[0].account_id,
            AccountId("personal".into())
        );
        assert_eq!(groups[1].accounts[0].title, "Microsoft Privat");
    }

    #[test]
    fn settings_account_list_includes_orphan_calendar_sources() {
        use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-ics-1".into(),
                account_id: AccountId("ics-orphan".into()),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Feiertage ZH".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].context, ContextKind::Personal);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(
            groups[0].accounts[0].account_id,
            AccountId("ics-orphan".into())
        );
        assert_eq!(groups[0].accounts[0].title, "Feiertage ZH");
    }

    #[test]
    fn settings_account_list_includes_orphan_mail_address_book_sip_and_chat() {
        use xbabel_core::{
            AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
            MailSourceConfig, MailSourceKind, MatrixAccountConfig, SipEndpointConfig, SipTransport,
            SlackAccountConfig,
        };

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            mail_sources: vec![MailSourceConfig {
                id: "src-imap-1".into(),
                account_id: AccountId("imap-orphan".into()),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "IMAP Postfach".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
            }],
            address_book_sources: vec![AddressBookSourceConfig {
                id: "src-carddav-1".into(),
                account_id: AccountId("carddav-orphan".into()),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Personal,
                name: "CardDAV Kontakte".into(),
                enabled: true,
                url: "https://contacts.example.ch".into(),
                username: Some("joe".into()),
            }],
            sip_endpoints: vec![SipEndpointConfig {
                id: "sip-ep-1".into(),
                account_id: AccountId("sip-orphan".into()),
                context: ContextKind::Work,
                name: "Büro SIP".into(),
                enabled: true,
                registrar: "sip.example.ch".into(),
                username: "4144".into(),
                transport: SipTransport::Udp,
                stun_url: None,
            }],
            matrix_accounts: vec![MatrixAccountConfig {
                id: "src-matrix-1".into(),
                account_id: AccountId("matrix-orphan".into()),
                context: ContextKind::Work,
                name: "Chaos & Ops".into(),
                enabled: true,
                homeserver_url: "https://matrix.org".into(),
                user_id: "@joe:matrix.org".into(),
                device_id: "XBL09".into(),
            }],
            slack_accounts: vec![SlackAccountConfig {
                id: "src-slack-1".into(),
                account_id: AccountId("slack-orphan".into()),
                context: ContextKind::Work,
                name: "KMU-Hub".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let groups = hub.settings_account_groups();
        let ids: Vec<_> = groups
            .iter()
            .flat_map(|group| group.accounts.iter().map(|a| a.account_id.0.as_str()))
            .collect();
        assert!(ids.contains(&"imap-orphan"));
        assert!(ids.contains(&"carddav-orphan"));
        assert!(ids.contains(&"sip-orphan"));
        assert!(ids.contains(&"matrix-orphan"));
        assert!(ids.contains(&"slack-orphan"));
    }

    #[test]
    fn english_teams_org_row_carries_badge_kind_identity_status_and_capabilities() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-teams-1".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Example AG".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let row = hub
            .settings_account_groups()
            .into_iter()
            .flat_map(|group| group.accounts)
            .find(|row| row.account_id == AccountId("teams:org:1".into()))
            .expect("teams org row");
        assert_eq!(row.provider_badge_code, "TO");
        assert_eq!(row.provider_badge_accent_hex, "#3B49DF");
        assert_eq!(row.provider_kind_label, "Microsoft Teams · Org");
        assert_eq!(row.identity, "joe@example.com");
        assert_eq!(row.status, SettingsAccountStatus::Ok);
        assert_eq!(row.status_text, "Ready");
        assert_eq!(
            row.capability_tags,
            vec![
                "Chat".to_string(),
                "Channel".to_string(),
                "Call".to_string(),
                "Presence".to_string(),
                "CalendarSource".to_string(),
                "MailSource".to_string(),
                "MeetingStage".to_string(),
            ]
        );
    }

    #[test]
    fn settings_account_list_follows_the_active_context_filter() {
        use xbabel_core::{AccountId, ContextFilter, ContextKind, ProviderKind};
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
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].context, ContextKind::Work);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(groups[0].accounts[0].account_id, AccountId("work".into()));
    }

    #[test]
    fn settings_account_list_follows_the_settings_search_query() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Microsoft Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("privat");
        let groups = hub.settings_account_groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].context, ContextKind::Personal);
        assert_eq!(groups[0].accounts.len(), 1);
        assert_eq!(
            groups[0].accounts[0].account_id,
            AccountId("personal".into())
        );
    }

    #[test]
    fn selecting_a_settings_account_exposes_its_detail_model() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.open_settings_provider_catalog();
        assert!(hub.settings_account_detail().is_none());
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.account_id, AccountId("teams:org:1".into()));
        assert_eq!(detail.title, "Example AG");
        assert_eq!(detail.context, ContextKind::Work);
        assert_eq!(detail.status, SettingsAccountStatus::Ok);
        assert_eq!(detail.status_text, "Ready");
        assert!(detail.capability_tags.contains(&"Chat".to_string()));
        assert_eq!(
            hub.selected_settings_account_id(),
            Some(&AccountId("teams:org:1".into()))
        );
    }

    #[test]
    fn settings_account_detail_includes_a_security_session_line() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.security_session_line, hub.settings_teams_org_hint());
    }

    #[test]
    fn settings_account_detail_lists_owned_calendar_sources_with_default_flags() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-main".into(),
                    account_id: AccountId("teams:org:1".into()),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Kalender".into(),
                    color_hex: "#60A5FA".into(),
                    enabled: true,
                    writable: true,
                    url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: "src-ro".into(),
                    account_id: AccountId("teams:org:1".into()),
                    kind: CalendarSourceKind::OutlookTeams,
                    context: ContextKind::Work,
                    name: "Pikett".into(),
                    color_hex: "#38BDF8".into(),
                    enabled: false,
                    writable: false,
                    url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                    username: Some("joe@example.com".into()),
                },
                CalendarSourceConfig {
                    id: "src-other".into(),
                    account_id: AccountId("other".into()),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Personal,
                    name: "Feiertage".into(),
                    color_hex: "#475569".into(),
                    enabled: true,
                    writable: false,
                    url: "https://feiertage.ch/zh.ics".into(),
                    username: None,
                },
            ],
            work_default_calendar_id: Some("src-main".into()),
            personal_default_calendar_id: Some("src-other".into()),
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        assert_eq!(detail.calendar_sources.len(), 2);
        assert_eq!(detail.calendar_sources[0].source_id, "src-main");
        assert_eq!(detail.calendar_sources[0].name, "Kalender");
        assert_eq!(detail.calendar_sources[0].color_hex, "#60A5FA");
        assert_eq!(detail.calendar_sources[0].access_label, "Writable");
        assert!(detail.calendar_sources[0].enabled);
        assert!(detail.calendar_sources[0].default_for_work);
        assert!(!detail.calendar_sources[0].default_for_personal);
        assert_eq!(detail.calendar_sources[1].source_id, "src-ro");
        assert_eq!(detail.calendar_sources[1].access_label, "Read only");
        assert!(!detail.calendar_sources[1].enabled);
        assert!(!detail.calendar_sources[1].default_for_work);
        assert!(!detail.calendar_sources[1].default_for_personal);
    }

    #[test]
    fn settings_account_detail_error_banner_uses_shown_message_never_raw_json() {
        use xbabel_core::{
            AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        };
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("icloud:1".into()),
                display_name: "iCloud Familie".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Personal,
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-icloud".into(),
                account_id: AccountId("icloud:1".into()),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Personal,
                name: "Familie".into(),
                color_hex: "#EAB308".into(),
                enabled: true,
                writable: true,
                url: "https://caldav.icloud.com/".into(),
                username: Some("joe@icloud.example.com".into()),
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let raw = r#"{"error":"invalid_grant","error_description":"token revoked"}"#;
        hub.last_sync_errors = vec![SourceSyncError {
            source_id: "src-icloud".into(),
            source_name: "Familie".into(),
            message: raw.into(),
        }];
        hub.select_settings_account(AccountId("icloud:1".into()));
        let detail = hub.settings_account_detail().expect("detail");
        let banner = detail.error_banner.expect("error banner");
        assert!(!banner.contains('{'));
        assert!(!banner.contains("invalid_grant"));
        assert!(!banner.contains("error_description"));
        assert_eq!(banner, hub.settings_shown_message(raw));
        assert!(
            banner.to_lowercase().contains("cache")
                || banner.to_lowercase().contains("cached")
                || banner.contains("available")
        );
    }

    #[test]
    fn settings_account_detail_exposes_provider_appropriate_actions() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams:org:1".into()),
                    display_name: "Example AG".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("slack:1".into()),
                    display_name: "KMU-Hub".into(),
                    provider: ProviderKind::Slack,
                    context: ContextKind::Work,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_account(AccountId("teams:org:1".into()));
        let teams = hub.settings_account_detail().expect("teams detail");
        assert_eq!(
            teams.actions,
            vec![
                SettingsAccountAction::OpenTeamsWindow,
                SettingsAccountAction::HeadlessStart,
                SettingsAccountAction::ProbeSession,
                SettingsAccountAction::Stop,
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::Remove,
            ]
        );
        hub.select_settings_account(AccountId("slack:1".into()));
        let slack = hub.settings_account_detail().expect("slack detail");
        assert_eq!(
            slack.actions,
            vec![
                SettingsAccountAction::SyncNow,
                SettingsAccountAction::Remove
            ]
        );
    }
}
