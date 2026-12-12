//! One sync of the Hub: the calendar fetch and the mail fetch run side by side in the
//! background; the Hub applies each result when it lands.
//!
//! The view runs both fetches on the background executor (with its own keyring) and hands
//! each finished result here. No network call or keyring read happens on this side.

use super::*;
use xbabel_calendar::sync::FetchedCalendar;
use xbabel_store::CalendarSourceConfig;

/// What one sync fetches in the background. A snapshot: the config may change meanwhile.
pub struct HubSyncStart {
    pub now_epoch_secs: i64,
    pub calendar_sources: Vec<CalendarSourceConfig>,
    pub address_book_sources: Vec<xbabel_core::AddressBookSourceConfig>,
    pub mail_sources: Vec<xbabel_core::MailSourceConfig>,
    /// **Invitation** scans; they run after the mail fetch, in the same background job.
    pub invitation_scans: Vec<xbabel_mail::InvitationScan>,
}

/// The running sync counts until both halves have landed.
#[derive(Debug, Default)]
pub(crate) struct HubSync {
    calendar_pending: bool,
    mail_pending: bool,
}

impl HubController {
    /// Start one sync: the snapshot the two background fetches need. `None` while a sync runs,
    /// so a second «Jetzt synchronisieren» starts nothing.
    pub fn begin_hub_sync(&mut self, now_epoch_secs: i64) -> Option<HubSyncStart> {
        if self.hub_sync_running() {
            return None;
        }
        self.hub_sync = HubSync {
            calendar_pending: true,
            mail_pending: true,
        };
        Some(HubSyncStart {
            now_epoch_secs,
            calendar_sources: self.config.calendar_sources.clone(),
            address_book_sources: self.config.address_book_sources.clone(),
            mail_sources: self.config.mail_sources.clone(),
            invitation_scans: self.invitation_scans(now_epoch_secs),
        })
    }

    /// A sync runs until its calendar result and its mail result have both landed.
    pub fn hub_sync_running(&self) -> bool {
        self.hub_sync.calendar_pending || self.hub_sync.mail_pending
    }

    /// The calendar half landed.
    pub fn apply_calendar_sync(
        &mut self,
        fetched: FetchedCalendar,
        now_epoch_secs: i64,
    ) -> Result<SyncReport, StoreError> {
        self.hub_sync.calendar_pending = false;
        self.renew_graph_tokens_after_outlook_lifetime_errors(&fetched.errors);
        self.forget_events_the_fetch_did_not_return(&fetched)?;
        let FetchedCalendar {
            events,
            synced_source_ids,
            errors,
            ..
        } = fetched;
        self.apply_fetched_sync(events, synced_source_ids.len(), errors, now_epoch_secs)
    }

    /// The mail half landed: ingest it into the **Person** index. Returns the notice for the
    /// first failed source that is still live.
    pub fn apply_mail_sync(
        &mut self,
        fetched: xbabel_mail::FetchedPersonMail,
        now_epoch_secs: i64,
    ) -> Option<String> {
        self.hub_sync.mail_pending = false;
        self.last_mail_sync_epoch_secs = Some(now_epoch_secs);
        self.ingest_fetched_mail(fetched)
    }

    /// The first fetch of a just connected source landed. The sync clock does not move.
    pub fn apply_source_fetch(
        &mut self,
        fetched: xbabel_mail::FetchedPersonMail,
    ) -> Option<String> {
        self.ingest_fetched_mail(fetched)
    }

    fn ingest_fetched_mail(&mut self, fetched: xbabel_mail::FetchedPersonMail) -> Option<String> {
        // A source removed or switched off while its fetch ran is no longer live.
        let live = xbabel_mail::live_source_ids(
            &self.config.address_book_sources,
            &self.config.mail_sources,
        );
        let fetched_ids: std::collections::HashSet<String> = fetched
            .address_books
            .iter()
            .map(|book| book.source_id.clone())
            .chain(
                fetched
                    .mailboxes
                    .iter()
                    .map(|mailbox| mailbox.source_id.clone()),
            )
            .chain(fetched.errors.iter().map(|error| error.source_id.clone()))
            .collect();
        let report = xbabel_mail::ingest_person_mail(
            fetched,
            &live,
            &mut self.person_mail_index,
            &mut NoPersonMailCache,
        );
        // Each fetched source replaces its own error; errors of other live sources stay.
        self.last_mail_sync_errors.retain(|error| {
            live.contains(&error.source_id) && !fetched_ids.contains(&error.source_id)
        });
        self.last_mail_sync_errors
            .extend(report.errors.iter().cloned());
        report.errors.first().map(|error| {
            let status = self.settings_mail_source_status(&error.source_id);
            let message = status.unwrap_or_else(|| error.message.clone());
            self.settings_mail_sync_notice(&message, &error.source_name)
        })
    }
}

/// The Hub keeps **Person**s and **MailMessage**s in memory only.
struct NoPersonMailCache;

impl xbabel_core::PersonMailCache for NoPersonMailCache {
    fn upsert_person(&mut self, _person: &xbabel_core::Person) -> Result<(), ProviderError> {
        Ok(())
    }

    fn upsert_mail_message(
        &mut self,
        _message: &xbabel_core::MailMessage,
    ) -> Result<(), ProviderError> {
        Ok(())
    }
}
