//! A calendar sync removes what a **CalendarSource** no longer holds: a stored
//! **UnifiedEvent** the fetch did not return is gone from the **Hub**.

use super::*;
use xbabel_calendar::sync::FetchedCalendar;

/// The domain of every `UID` the **Hub** gives a **UnifiedEvent** it creates.
pub(super) const HUB_EVENT_UID_DOMAIN: &str = "@xbabel.local";

impl HubController {
    /// Runs before the fetched events are written, so nothing it removes is one of them.
    pub(super) fn forget_events_the_fetch_did_not_return(
        &mut self,
        fetched: &FetchedCalendar,
    ) -> Result<(), StoreError> {
        let returned: HashSet<&str> = fetched.events.iter().map(|e| e.id.as_str()).collect();
        let synced: HashSet<&str> = fetched
            .synced_source_ids
            .iter()
            .map(String::as_str)
            .collect();
        let (window_start, window_end) = fetched.window;
        let gone: Vec<String> = self
            .store
            .list_events_in_range(window_start, window_end)?
            .into_iter()
            .filter(|event| inside_the_window(event, fetched.window))
            .filter(|event| !returned.contains(event.id.as_str()))
            .filter(|event| !never_reached_a_source(event))
            .filter(|event| {
                event
                    .source_ids
                    .iter()
                    .any(|id| synced.contains(id.as_str()))
            })
            .map(|event| event.id)
            .collect();
        let owners: Vec<(String, AccountId)> = self
            .config
            .calendar_sources
            .iter()
            .map(|source| (source.id.clone(), source.account_id.clone()))
            .collect();
        self.store
            .forget_calendar_sources_of_events(&gone, &fetched.synced_source_ids, &owners)?;
        Ok(())
    }
}

/// Only an event that lies wholly inside the window counts: one that crosses an edge, or
/// touches it, may be one a source leaves out of its answer, so it stays.
fn inside_the_window(event: &UnifiedEvent, (window_start, window_end): (i64, i64)) -> bool {
    event.start_epoch_secs > window_start && event.end_epoch_secs < window_end
}

/// Created in the **Hub**, and no write to a **CalendarSource** came back with its copy
/// (no `remote_href`). There is no write queue, so this row is the only copy there is.
fn never_reached_a_source(event: &UnifiedEvent) -> bool {
    event.remote_href.is_none() && event.id.ends_with(HUB_EVENT_UID_DOMAIN)
}
