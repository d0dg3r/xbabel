//! Local SQLite and full-text search cache boundaries for xbabel.

pub mod config;
pub mod secrets;
pub mod sqlite;

pub use config::{
    AccountConfig, CalendarSourceConfig, HubConfig, QuietHoursConfig, XdgPaths, load_config,
    save_config,
};
pub use secrets::{InMemorySecretStore, OsKeyringSecretStore, SecretStore};
pub use sqlite::SqliteHubStore;

use std::fmt;
use xbabel_core::{ConversationSummary, UnifiedEvent};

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

/// Repository contract backing instant startup, offline reading, and `Ctrl+K` FTS.
pub trait HubStore {
    fn search_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>, StoreError>;
    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), StoreError>;
    fn list_events_in_range(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, StoreError>;
    fn search_events(&self, query: &str) -> Result<Vec<UnifiedEvent>, StoreError>;
}
