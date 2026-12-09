//! One sync of the Hub: the calendar fetch and the mail fetch run side by side in the
//! background; the Hub applies each result when it lands.
//!
//! The view runs both fetches on the background executor (with its own keyring) and hands
//! each finished result here. No network call or keyring read happens on this side.

use super::*;
use xbabel_store::CalendarSourceConfig;

/// What one sync fetches in the background. A snapshot: the config may change meanwhile.
pub struct HubSyncStart {
    pub now_epoch_secs: i64,
    pub calendar_sources: Vec<CalendarSourceConfig>,
    pub address_book_sources: Vec<xbabel_core::AddressBookSourceConfig>,
    pub mail_sources: Vec<xbabel_core::MailSourceConfig>,
}

impl HubController {
    /// Start one sync: the snapshot the two background fetches need.
    pub fn begin_hub_sync(&mut self, now_epoch_secs: i64) -> Option<HubSyncStart> {
        Some(HubSyncStart {
            now_epoch_secs,
            calendar_sources: self.config.calendar_sources.clone(),
            address_book_sources: self.config.address_book_sources.clone(),
            mail_sources: self.config.mail_sources.clone(),
        })
    }

    /// The calendar half landed.
    pub fn apply_calendar_sync(
        &mut self,
        events: Vec<UnifiedEvent>,
        synced_sources: usize,
        errors: Vec<SourceSyncError>,
        now_epoch_secs: i64,
    ) -> Result<SyncReport, StoreError> {
        self.apply_fetched_sync(events, synced_sources, errors, now_epoch_secs)
    }

    /// The mail half landed: ingest it into the **Person** index.
    pub fn apply_mail_sync(&mut self, fetched: xbabel_mail::FetchedPersonMail, _now_epoch_secs: i64) {
        let live: HashSet<String> = fetched
            .address_books
            .iter()
            .map(|book| book.source_id.clone())
            .chain(fetched.mailboxes.iter().map(|mailbox| mailbox.source_id.clone()))
            .collect();
        xbabel_mail::ingest_person_mail(
            fetched,
            &live,
            &mut self.person_mail_index,
            &mut NoPersonMailCache,
        );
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
