//! The **Account** identity line on **Settings**: the **Provider** identity
//! (email, handle, host, or extension) when one is known, otherwise nothing.
//! It never falls back to the raw **Account** id.
use super::*;

impl HubController {
    /// Teams-Sessions row label: the **Account** name, the **Provider** identity
    /// when one is known, then the session mode.
    pub fn settings_teams_session_label(&self, account_id: &AccountId, mode: &str) -> String {
        let Some(summary) = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
        else {
            return mode.to_string();
        };
        if summary.identity.is_empty() {
            format!("{} · {mode}", summary.title)
        } else {
            format!("{} · {} · {mode}", summary.title, summary.identity)
        }
    }

    /// The identity of the first source of this **Account** that has one.
    pub(super) fn identity_for_account(&self, account_id: &AccountId) -> String {
        self.account_sources(account_id)
            .find_map(|source| {
                let identity = self.source_identity(source);
                (!identity.is_empty()).then_some(identity)
            })
            .unwrap_or_default()
    }

    /// Whether a synced source (calendar, mail, address book) with this id belongs to
    /// this **Account**. The **Account** card error uses it for sync errors.
    pub(super) fn account_owns_source(&self, account_id: &AccountId, source_id: &str) -> bool {
        self.account_sources(account_id)
            .any(|source| source.synced_source_id() == Some(source_id))
    }

    /// Every configured source of this **Account**, list by list in identity order.
    fn account_sources<'a>(
        &'a self,
        account_id: &'a AccountId,
    ) -> impl Iterator<Item = AccountSource<'a>> + 'a {
        let config = &self.config;
        config
            .calendar_sources
            .iter()
            .filter(move |source| &source.account_id == account_id)
            .map(AccountSource::Calendar)
            .chain(
                config
                    .mail_sources
                    .iter()
                    .filter(move |source| &source.account_id == account_id)
                    .map(AccountSource::Mail),
            )
            .chain(
                config
                    .address_book_sources
                    .iter()
                    .filter(move |source| &source.account_id == account_id)
                    .map(AccountSource::AddressBook),
            )
            .chain(
                config
                    .sip_endpoints
                    .iter()
                    .filter(move |source| &source.account_id == account_id)
                    .map(AccountSource::Sip),
            )
            .chain(
                config
                    .matrix_accounts
                    .iter()
                    .filter(move |source| &source.account_id == account_id)
                    .map(AccountSource::Matrix),
            )
            .chain(
                config
                    .slack_accounts
                    .iter()
                    .filter(move |source| &source.account_id == account_id)
                    .map(AccountSource::Slack),
            )
            .chain(
                config
                    .talk_accounts
                    .iter()
                    .filter(move |source| &source.account_id == account_id)
                    .map(AccountSource::Talk),
            )
            .chain(
                config
                    .plugin_accounts
                    .iter()
                    .filter(move |source| &source.account_id == account_id)
                    .map(AccountSource::Plugin),
            )
    }

    fn source_identity(&self, source: AccountSource<'_>) -> String {
        match source {
            AccountSource::Calendar(source) => self.identity_for_calendar(source),
            AccountSource::Mail(source) => source
                .username
                .clone()
                .unwrap_or_else(|| source.url.clone()),
            AccountSource::AddressBook(source) => source
                .username
                .clone()
                .unwrap_or_else(|| source.url.clone()),
            AccountSource::Sip(endpoint) => {
                format!("{} · {}", endpoint.registrar, endpoint.username)
            }
            AccountSource::Matrix(account) => account.user_id.clone(),
            AccountSource::Slack(account) => format!("{} · {}", account.team_name, account.user_id),
            AccountSource::Talk(account) => account.base_url.clone(),
            AccountSource::Plugin(account) => account.command.clone(),
        }
    }
}

/// One configured source of an **Account**, whichever config list holds it.
#[derive(Clone, Copy)]
enum AccountSource<'a> {
    Calendar(&'a xbabel_core::CalendarSourceConfig),
    Mail(&'a xbabel_core::MailSourceConfig),
    AddressBook(&'a xbabel_core::AddressBookSourceConfig),
    Sip(&'a xbabel_core::SipEndpointConfig),
    Matrix(&'a xbabel_core::MatrixAccountConfig),
    Slack(&'a xbabel_core::SlackAccountConfig),
    Talk(&'a xbabel_core::TalkAccountConfig),
    Plugin(&'a xbabel_core::PluginAccountConfig),
}

impl AccountSource<'_> {
    /// The id a sync error names; only the synced kinds have one.
    fn synced_source_id(&self) -> Option<&str> {
        match self {
            Self::Calendar(source) => Some(&source.id),
            Self::Mail(source) => Some(&source.id),
            Self::AddressBook(source) => Some(&source.id),
            _ => None,
        }
    }
}

impl SettingsAccountDetail {
    /// Detail-card subtitle: the **Provider** kind, then the identity when one is known.
    pub fn subtitle(&self) -> String {
        if self.identity.is_empty() {
            self.provider_kind_label.clone()
        } else {
            format!("{} · {}", self.provider_kind_label, self.identity)
        }
    }
}
