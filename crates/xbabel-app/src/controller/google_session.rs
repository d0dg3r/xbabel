//! Expired Google **Session**: Google refused the grant of a Google **Account**.

use super::*;
use xbabel_calendar::google::is_refused_google_grant;

impl HubController {
    /// The line the shell shows for one sync error. A refused grant of a Google **Account**
    /// whose **Session** is expired reads as an expired sign-in of the **Account** identity.
    /// Every other error keeps its shown message.
    pub fn sync_error_shown_line(&self, error: &SourceSyncError) -> String {
        match self.google_account_of_source(&error.source_id) {
            Some(account_id)
                if self.expired_google_sessions.contains_key(&account_id)
                    && is_refused_google_grant(&error.message) =>
            {
                let identity = self
                    .collect_settings_account_summaries()
                    .into_iter()
                    .find(|summary| summary.account_id == account_id)
                    .map(|summary| summary.identity)
                    .filter(|identity| !identity.is_empty())
                    .unwrap_or_else(|| error.source_name.clone());
                self.settings_google_session_expired(&identity)
            }
            _ => self.settings_shown_message(&error.message),
        }
    }

    /// Marks each Google **Account** whose grant this sync refused. A sync without the
    /// refusal clears the mark of that **Account**.
    pub(super) fn record_google_session_refusals(
        &mut self,
        errors: &[SourceSyncError],
        now_epoch_secs: i64,
    ) {
        self.expired_google_sessions = errors
            .iter()
            .filter(|error| is_refused_google_grant(&error.message))
            .filter_map(|error| self.google_account_of_source(&error.source_id))
            .map(|account_id| (account_id, now_epoch_secs))
            .collect();
    }

    /// Sync status of an **Account** row. An expired Google **Session** is «Anmeldung nötig»
    /// and takes precedence over «Sync-Fehler».
    pub(super) fn sync_status_for_account(
        &self,
        account_id: &AccountId,
        has_sync_error: bool,
    ) -> Option<(SettingsAccountStatus, String)> {
        let (status, german, english) = if self.expired_google_sessions.contains_key(account_id) {
            (
                SettingsAccountStatus::Warning,
                "Anmeldung nötig",
                "Needs sign-in",
            )
        } else if has_sync_error {
            (SettingsAccountStatus::Error, "Sync-Fehler", "Sync error")
        } else {
            return None;
        };
        let text = match self.interface_language {
            InterfaceLanguage::German => german,
            InterfaceLanguage::English => english,
        };
        Some((status, text.into()))
    }

    fn google_account_of_source(&self, source_id: &str) -> Option<AccountId> {
        self.config
            .calendar_sources
            .iter()
            .find(|source| {
                source.id == source_id && source.kind == CalendarSourceKind::GoogleCalendar
            })
            .map(|source| source.account_id.clone())
    }
}

#[cfg(test)]
#[path = "google_session_tests.rs"]
mod tests;
