//! Local SQLite and full-text search cache boundaries for xbabel.

pub mod avatar_cache;
pub mod config;
mod instance_lock;
pub mod news;
pub mod private_files;
pub mod secrets;
pub mod sqlite;
mod sqlite_event_search;
mod sqlite_news;
mod sqlite_transcripts;

pub use avatar_cache::{AvatarCache, AvatarLookup};

pub use config::{
    AccountConfig, BabelfishConfig, ConfigRecovery, HubConfig, QuickLinkConfig, QuietHoursConfig,
    RecoveredFrom, SpeedDialConfig, TranscriptModelFileConfig, TranscriptionConfig, XdgPaths,
    config_backup_path, default_model_folder, load_config, load_config_recovering, save_config,
    unused_calendar_source_id, unused_id_number,
};
pub use instance_lock::HubInstanceLock;
pub use news::{
    NewsFetchOutcome, ParsedNewsFeed, ParsedNewsItem, fetch_news_feed, parse_news_feed_xml,
};
pub use secrets::OsKeyringSecretStore;
pub use sqlite::SqliteHubStore;
pub use xbabel_core::{
    CalendarSourceConfig, InMemorySecretStore, NewsFeedConfig, NewsFeedState, NewsItem,
    SecretStore, normalize_news_feed_url,
};

use std::fmt;
use xbabel_core::{
    AccountId, ChannelSummary, ContextKind, ConversationSummary, DraftProposal, EventCache,
    ProviderError, Transcript, UnifiedEvent,
};

impl From<ProviderError> for StoreError {
    fn from(err: ProviderError) -> Self {
        StoreError::new(err.message)
    }
}

/// Adapts a `HubStore` to the calendar `EventCache` seam.
pub struct HubStoreEventCache<'a> {
    pub inner: &'a mut dyn HubStore,
}

impl EventCache for HubStoreEventCache<'_> {
    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), ProviderError> {
        self.inner
            .upsert_unified_event(event)
            .map_err(|err| ProviderError::new(err.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError {
    pub message: String,
}

impl StoreError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for StoreError {}

/// Persistence for Babelfish **DraftProposal**s (create / list-by-**Context** / discard).
pub trait DraftStore {
    fn create_draft(&mut self, draft: &DraftProposal) -> Result<(), StoreError>;
    fn list_drafts_by_context(
        &self,
        context_id: ContextKind,
    ) -> Result<Vec<DraftProposal>, StoreError>;
    fn discard_draft(&mut self, id: &str) -> Result<(), StoreError>;
}

/// Retention cap per **NewsFeed** in SQLite.
pub const NEWS_ITEMS_PER_FEED_CAP: usize = 50;

/// Persistence for **NewsItem**s and per-**NewsFeed** sync state (outside **HubBackup**).
pub trait NewsStore {
    fn upsert_news_items(&mut self, feed_id: &str, items: &[NewsItem]) -> Result<(), StoreError>;
    fn list_news_items(&self) -> Result<Vec<NewsItem>, StoreError>;
    fn set_news_item_read(
        &mut self,
        feed_id: &str,
        item_id: &str,
        read: bool,
    ) -> Result<bool, StoreError>;
    fn mark_news_items_read(&mut self, keys: &[(String, String)]) -> Result<usize, StoreError>;
    fn delete_news_feed_data(&mut self, feed_id: &str) -> Result<(), StoreError>;
    fn upsert_news_feed_state(&mut self, state: &NewsFeedState) -> Result<(), StoreError>;
    fn get_news_feed_state(&self, feed_id: &str) -> Result<Option<NewsFeedState>, StoreError>;
    fn list_news_feed_states(&self) -> Result<Vec<NewsFeedState>, StoreError>;
}

/// Persistence for **Transcript**s of native **Call**s. Text only, outside a **HubBackup**.
pub trait TranscriptStore {
    /// Stores `transcript` and returns its new id.
    fn save_transcript(&mut self, transcript: &Transcript) -> Result<i64, StoreError>;
    /// Every stored **Transcript**, oldest first.
    fn list_transcripts(&self) -> Result<Vec<Transcript>, StoreError>;
    fn delete_transcript(&mut self, id: i64) -> Result<(), StoreError>;
}

/// Repository contract backing instant startup, offline reading, and `Ctrl+K` FTS.
///
/// Includes [`DraftStore`] and [`NewsStore`] so the Hub shares one SQLite handle.
pub trait HubStore: DraftStore + NewsStore + TranscriptStore {
    fn upsert_conversation(&mut self, conversation: &ConversationSummary)
    -> Result<(), StoreError>;
    fn delete_conversation(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), StoreError>;
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, StoreError>;
    fn search_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>, StoreError>;
    fn upsert_channel(&mut self, channel: &ChannelSummary) -> Result<(), StoreError>;
    fn list_channels(&self) -> Result<Vec<ChannelSummary>, StoreError>;
    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), StoreError>;
    /// Upsert every **UnifiedEvent** of one calendar sync in one transaction: all or none.
    fn upsert_unified_events(&mut self, events: &[UnifiedEvent]) -> Result<(), StoreError>;
    /// Remove one **UnifiedEvent** and its search row.
    fn delete_unified_event(&mut self, event_id: &str) -> Result<(), StoreError>;
    fn list_events_in_range(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, StoreError>;
    fn search_events(&self, query: &str) -> Result<Vec<UnifiedEvent>, StoreError>;
    fn forget_account(
        &mut self,
        account_id: &AccountId,
        removed_source_ids: &[String],
    ) -> Result<(), StoreError>;
    /// Strip removed **CalendarSource** ids from **UnifiedEvent**s.
    /// Rebuild `source_accounts` from `remaining_source_owners` for leftover
    /// `source_ids`. An event with no remaining sources is deleted. Conversations stay.
    fn forget_calendar_sources(
        &mut self,
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError>;
    /// Like `forget_calendar_sources`, for the named **UnifiedEvent**s only: the sources a
    /// sync fetched leave the stored events that fetch no longer returned.
    fn forget_calendar_sources_of_events(
        &mut self,
        event_ids: &[String],
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError>;
    /// Point stored **Conversation**s and **DraftProposal**s of one **Account** at a **Context**.
    fn set_account_history_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
    ) -> Result<(), StoreError>;
    /// Replace the **Call** history rows. Oldest first. Stays outside a **HubBackup**.
    fn replace_call_history(&mut self, rows: &[CallHistoryRecord]) -> Result<(), StoreError>;
    /// Stored **Call** history, oldest first.
    fn list_call_history(&self) -> Result<Vec<CallHistoryRecord>, StoreError>;
    /// The Org **Conversation** archive for this **Account** has followed `backwardLink` to the end.
    fn mark_conversation_archive_walk_finished(
        &mut self,
        account_id: &AccountId,
    ) -> Result<(), StoreError>;
    /// **Account**s whose Org **Conversation** archive walk has finished.
    fn list_finished_conversation_archive_walks(&self) -> Result<Vec<AccountId>, StoreError>;
    /// Remember one local **Person** saved from a **DirectoryPerson**.
    fn upsert_local_person(&mut self, record: &LocalPersonRecord) -> Result<(), StoreError>;
    /// Local **Person** saves, ordered by email.
    fn list_local_people(&self) -> Result<Vec<LocalPersonRecord>, StoreError>;
}

/// A **Person** kept by an explicit local save: name, email, **Context**, and **Account**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalPersonRecord {
    pub display_name: String,
    pub email: String,
    pub context: ContextKind,
    pub account_id: AccountId,
}

/// One past **Call** kept by the **Hub**, outside a **HubBackup**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHistoryRecord {
    pub account_id: AccountId,
    pub context: ContextKind,
    pub outgoing: bool,
    pub missed: bool,
    pub counterpart: String,
    pub started_at_epoch_secs: i64,
    pub duration_secs: u64,
}
