//! Expired Google **Session**: Google refused the grant of a Google **Account**.

use super::*;
use xbabel_calendar::google::is_refused_google_grant;

/// Google ends a grant of an OAuth client in the publishing status «Testing» after 7 days.
const TESTING_GRANT_LIFETIME_SECS: i64 = 7 * 24 * 60 * 60;

/// A Google **Account** whose expired Google **Session** a notice offers to sign in again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleSignInOffer {
    pub account_id: AccountId,
    pub account_name: String,
}

impl HubController {
    /// Every Google **Account** whose Google **Session** is expired, in configuration order.
    /// The calendar sync notice shows one «Erneut anmelden» per offer.
    pub fn google_sign_in_offers(&self) -> Vec<GoogleSignInOffer> {
        self.collect_settings_account_summaries()
            .into_iter()
            .filter(|summary| {
                self.expired_google_sessions
                    .contains_key(&summary.account_id)
            })
            .map(|summary| GoogleSignInOffer {
                account_id: summary.account_id,
                account_name: summary.title,
            })
            .collect()
    }

    /// Whether the **Settings** card of this **Account** offers «Erneut anmelden» in its banner.
    pub fn offers_google_sign_in(&self, account_id: &AccountId) -> bool {
        self.expired_google_sessions.contains_key(account_id)
    }

    /// The line the shell shows for one sync error. A refused grant of a Google **Account**
    /// whose **Session** is expired reads as an expired sign-in of the **Account** identity.
    /// The age of the grant at the refusing sync picks the cause: 7 days or more names the
    /// «Testing» publishing status, under 7 days says the access was revoked, and a grant
    /// without a grant time keeps the plain expired line. Every other error keeps its shown
    /// message.
    pub fn sync_error_shown_line(&self, error: &SourceSyncError) -> String {
        match self.google_account_of_source(&error.source_id) {
            Some(account_id) if is_refused_google_grant(&error.message) => {
                let Some(&refused_at) = self.expired_google_sessions.get(&account_id) else {
                    return self.settings_shown_message(&error.message);
                };
                let identity = self
                    .shown_account_identity(&account_id)
                    .unwrap_or_else(|| error.source_name.clone());
                let granted_at = self
                    .stored_google_grant(&account_id)
                    .and_then(|grant| grant.granted_at_epoch_secs);
                match granted_at {
                    Some(granted_at) if refused_at - granted_at >= TESTING_GRANT_LIFETIME_SECS => {
                        self.settings_google_session_expired_in_testing(&identity)
                    }
                    Some(_) => self.settings_google_access_revoked(&identity),
                    None => self.settings_google_session_expired(&identity),
                }
            }
            _ => self.settings_shown_message(&error.message),
        }
    }

    /// Marks each Google **Account** whose grant the last sync refused. While the **Account**
    /// stays expired, the mark keeps the sync time of the first refusal, so the age of the
    /// grant is its age when Google first refused it. A sync without the refusal clears the
    /// mark of that **Account**. A refusal from a sync that started before the **Account**
    /// was signed in again refused the old grant: it neither marks nor stays a sync error.
    pub(super) fn record_google_session_refusals(&mut self, sync_started_epoch_secs: i64) {
        let errors = std::mem::take(&mut self.last_sync_errors);
        let current: Vec<SourceSyncError> = errors
            .into_iter()
            .filter(|error| !self.refused_an_older_grant(error, sync_started_epoch_secs))
            .collect();
        self.last_sync_errors = current;
        let expired = self
            .last_sync_errors
            .iter()
            .filter(|error| is_refused_google_grant(&error.message))
            .filter_map(|error| self.google_account_of_source(&error.source_id))
            .map(|account_id| {
                let refused_at = self
                    .expired_google_sessions
                    .get(&account_id)
                    .map_or(sync_started_epoch_secs, |&first| {
                        first.min(sync_started_epoch_secs)
                    });
                (account_id, refused_at)
            })
            .collect();
        self.expired_google_sessions = expired;
    }

    /// Whether this refused grant is older than the grant the **Account** holds now: the
    /// sync started before the grant time of the stored grant.
    fn refused_an_older_grant(
        &self,
        error: &SourceSyncError,
        sync_started_epoch_secs: i64,
    ) -> bool {
        is_refused_google_grant(&error.message)
            && self
                .google_account_of_source(&error.source_id)
                .and_then(|account_id| self.stored_google_grant(&account_id))
                .and_then(|grant| grant.granted_at_epoch_secs)
                .is_some_and(|granted_at| granted_at > sync_started_epoch_secs)
    }

    /// A successful sign-in again: the expired Google **Session** of this **Account** clears
    /// at once, and so do the refused-grant errors of its **CalendarSource**s. Other sync
    /// errors stay until the next sync.
    pub(super) fn clear_google_session_refusals(&mut self, account_id: &AccountId) {
        self.expired_google_sessions.remove(account_id);
        let google_sources: Vec<String> = self
            .config
            .calendar_sources
            .iter()
            .filter(|source| {
                &source.account_id == account_id
                    && source.kind == CalendarSourceKind::GoogleCalendar
            })
            .map(|source| source.id.clone())
            .collect();
        self.last_sync_errors.retain(|error| {
            !(google_sources.contains(&error.source_id) && is_refused_google_grant(&error.message))
        });
    }

    /// Sync status of an **Account** row. An expired Google **Session** is «Anmeldung nötig»
    /// and takes precedence over «Sync-Fehler».
    pub(super) fn sync_status_for_account(
        &self,
        account_id: &AccountId,
        has_sync_error: bool,
    ) -> Option<(SettingsAccountStatus, String)> {
        if self.expired_google_sessions.contains_key(account_id) {
            Some((
                SettingsAccountStatus::Warning,
                self.settings_account_status_needs_sign_in().into(),
            ))
        } else if has_sync_error {
            Some((
                SettingsAccountStatus::Error,
                self.settings_account_status_sync_error().into(),
            ))
        } else {
            None
        }
    }

    /// How a notice or the re-authentication form names an **Account**: its identity, or its
    /// **Account** name when the identity is empty or only the internal **Account** id.
    pub(super) fn shown_account_identity(&self, account_id: &AccountId) -> Option<String> {
        let summary = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)?;
        if summary.identity.is_empty() || summary.identity == account_id.0 {
            Some(summary.title)
        } else {
            Some(summary.identity)
        }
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
