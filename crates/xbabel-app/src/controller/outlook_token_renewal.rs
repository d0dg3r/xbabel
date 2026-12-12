//! A token renewal after an Outlook error: the Graph access token read of that **Account**'s
//! Teams **Session** runs in the background (ADR-0004 / ADR-0018). The calendar sync result
//! that carried the error returns without waiting for the page. The renewal waits for the
//! first read of that **Account** that finds a token (a sign-in window's read may find none,
//! the windowless restart's read after it does); then the calendar fetch of that **Account**
//! is due again, and the view runs it in the background.

use super::*;
use xbabel_calendar::sync::FetchedCalendar;
use xbabel_store::CalendarSourceConfig;

/// Teams **Account**s whose renewal waits for a token, and those whose calendar fetch is due
/// again.
#[derive(Debug, Default)]
pub(crate) struct OutlookTokenRenewal {
    awaiting_token: HashSet<AccountId>,
    refetch_due: HashSet<AccountId>,
}

/// The Outlook **CalendarSource**s to fetch again after a renewal. A snapshot of the config.
pub struct CalendarRefetch {
    pub sources: Vec<CalendarSourceConfig>,
}

impl HubController {
    /// Starts a background Graph access token read for every Teams **Account** whose Outlook
    /// **CalendarSource** reported `Invalid token lifetime`. It never waits for the page.
    pub(crate) fn renew_graph_tokens_after_outlook_lifetime_errors(
        &mut self,
        errors: &[SourceSyncError],
    ) {
        use xbabel_calendar::outlook::outlook_token_lifetime_invalid;

        let accounts: HashSet<AccountId> = errors
            .iter()
            .filter(|error| outlook_token_lifetime_invalid(&error.message))
            .filter_map(|error| {
                self.config
                    .calendar_sources
                    .iter()
                    .find(|source| {
                        source.id == error.source_id
                            && source.kind == CalendarSourceKind::OutlookTeams
                    })
                    .map(|source| source.account_id.clone())
            })
            .collect();
        let Some(runtime) = self.teams_runtime.as_mut() else {
            return;
        };
        for account_id in &accounts {
            runtime.begin_graph_token_read(account_id);
        }
        self.outlook_token_renewal.awaiting_token.extend(accounts);
    }

    /// A Graph access token read of this **Account** finished. After a renewal, the first read
    /// that found a token makes that **Account**'s calendar fetch due again; a read that found
    /// none leaves the renewal waiting.
    pub(super) fn note_graph_token_read(&mut self, account_id: &AccountId, found_token: bool) {
        if found_token && self.outlook_token_renewal.awaiting_token.remove(account_id) {
            self.outlook_token_renewal
                .refetch_due
                .insert(account_id.clone());
        }
    }

    /// The enabled Outlook **CalendarSource**s whose fetch is due again after a renewal.
    /// Taking it clears it.
    pub fn take_calendar_refetch(&mut self) -> Option<CalendarRefetch> {
        let due = std::mem::take(&mut self.outlook_token_renewal.refetch_due);
        let sources: Vec<CalendarSourceConfig> = self
            .config
            .calendar_sources
            .iter()
            .filter(|source| {
                source.enabled
                    && source.kind == CalendarSourceKind::OutlookTeams
                    && due.contains(&source.account_id)
            })
            .cloned()
            .collect();
        (!sources.is_empty()).then_some(CalendarRefetch { sources })
    }

    /// The fetch again landed: its events go into the store, what its sources no longer hold
    /// leaves it, and the errors of the fetched **CalendarSource**s are replaced by its own.
    /// Errors of other sources stay.
    pub fn apply_calendar_refetch(
        &mut self,
        refetch: CalendarRefetch,
        fetched: FetchedCalendar,
    ) -> Result<(), StoreError> {
        self.forget_events_the_fetch_did_not_return(&fetched)?;
        for event in &fetched.events {
            self.store.upsert_unified_event(event)?;
        }
        let refetched_ids: HashSet<&str> = refetch
            .sources
            .iter()
            .map(|source| source.id.as_str())
            .collect();
        self.last_sync_errors
            .retain(|error| !refetched_ids.contains(error.source_id.as_str()));
        self.last_sync_errors.extend(fetched.errors);
        self.refresh_from_store()
    }
}
