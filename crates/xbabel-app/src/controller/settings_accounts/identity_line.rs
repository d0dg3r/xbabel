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

    pub(super) fn identity_for_account(&self, account_id: &AccountId) -> String {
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
        String::new()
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
