//! The **Account** card error on **Settings**: one localized sentence per failure kind.
//! It names the **Provider** and says what the user can do. The raw browser or
//! **Provider** text goes only to the log (`chats/status_error.rs`).
use super::*;
use crate::controller::chats::StatusErrorKind;

impl HubController {
    pub(super) fn error_banner_for_account(&self, account_id: &AccountId) -> Option<String> {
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
        if let Some(error) = self
            .last_sync_errors
            .iter()
            .find(|error| owns_source(&error.source_id))
        {
            return Some(self.sync_error_shown_line(error));
        }
        if let Some(message) = self.teams_start_errors.get(account_id) {
            return Some(self.account_start_error_sentence(account_id, message));
        }
        let teams_needs_auth = matches!(
            self.observed_health.get(account_id),
            Some(SessionHealth::NeedsSignIn)
        ) || matches!(
            self.teams_probe_status.get(account_id),
            Some(session_lifecycle::TeamsProbeStatus::NeedsSignIn)
        );
        if teams_needs_auth {
            return Some(
                self.settings_shown_message(self.settings_account_sync_failed_cache_available()),
            );
        }
        None
    }

    /// Status of a stopped Teams-Sessions row after a failed start: the same sentence
    /// the **Account** card shows. The raw text stays in the log.
    pub(crate) fn settings_teams_session_status(&self, account_id: &AccountId) -> Option<String> {
        let raw = self.teams_start_status(account_id)?;
        Some(self.account_start_error_sentence(account_id, &raw))
    }

    /// A failed Teams start or **Session**: the catalog sentence when the text is known,
    /// otherwise the sentence that asks to open the window or sign in again.
    fn account_start_error_sentence(&self, account_id: &AccountId, raw: &str) -> String {
        let shown = self.settings_shown_message(raw);
        if shown != raw {
            return shown;
        }
        let provider = self.status_error_provider(Some(account_id));
        self.status_error_sentence(StatusErrorKind::SessionFailed, &provider)
    }

    /// The one-second tick writes each changed raw **Account** card error to the log;
    /// a steady error is written once, and the card never shows it.
    pub(in crate::controller) fn log_account_error_change(&mut self) {
        let mut current: Vec<(AccountId, String)> = self
            .teams_start_errors
            .iter()
            .map(|(account_id, raw)| (account_id.clone(), raw.clone()))
            .collect();
        current.sort_by(|left, right| left.0.0.cmp(&right.0.0));
        if current == self.status_error_origin.logged_accounts {
            return;
        }
        for (account_id, raw) in &current {
            let entry = (account_id.clone(), raw.clone());
            if self.status_error_origin.logged_accounts.contains(&entry) {
                continue;
            }
            // The Hub has no logger; stderr is the diagnostics log (like the status error).
            eprintln!("xbabel-account-error {} {raw}", account_id.0);
            #[cfg(test)]
            {
                self.status_error_origin.account_log_count += 1;
            }
        }
        self.status_error_origin.logged_accounts = current;
    }

    #[cfg(test)]
    pub(crate) fn account_error_log_count(&self) -> u64 {
        self.status_error_origin.account_log_count
    }
}
