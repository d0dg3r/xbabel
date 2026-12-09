//! A token renewal after an Outlook error: the Graph access token read of that **Account**'s
//! Teams **Session** runs in the background (ADR-0004 / ADR-0018). The calendar sync result
//! that carried the error returns without waiting for the page.

use super::*;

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
    }
}
