//! The **UnifiedEvent** table and its title search. Each search row in `events_fts` shares
//! its rowid with the event's `search_key`, an `INTEGER PRIMARY KEY`, so `VACUUM` or a
//! dump and reload of `hub.sqlite` keeps search rows and events paired.

use crate::{SqliteHubStore, StoreError};

/// The event columns after `search_key`, in table order.
const EVENT_COLUMNS: &str = "id, ical_uid, title, start_epoch_secs, end_epoch_secs,
    source_accounts_json, meeting_links_json, all_day_date, all_day_end_date, description,
    location, source_ids_json, read_only, rsvp_status_json, remote_href, etag,
    organizer_address, attendee_addresses_json";

fn create_event_table(name: &str) -> String {
    format!(
        "CREATE TABLE IF NOT EXISTS {name} (
            search_key INTEGER PRIMARY KEY,
            id TEXT NOT NULL UNIQUE,
            ical_uid TEXT,
            title TEXT NOT NULL,
            start_epoch_secs INTEGER NOT NULL,
            end_epoch_secs INTEGER NOT NULL,
            source_accounts_json TEXT NOT NULL,
            meeting_links_json TEXT NOT NULL,
            all_day_date TEXT,
            all_day_end_date TEXT,
            description TEXT,
            location TEXT,
            source_ids_json TEXT NOT NULL DEFAULT '[]',
            read_only INTEGER NOT NULL DEFAULT 0,
            rsvp_status_json TEXT,
            remote_href TEXT,
            etag TEXT,
            organizer_address TEXT,
            attendee_addresses_json TEXT NOT NULL DEFAULT '[]'
        );"
    )
}

const CREATE_EVENT_INDEX_AND_SEARCH: &str = "
    CREATE INDEX IF NOT EXISTS idx_unified_events_range
        ON unified_events (start_epoch_secs, end_epoch_secs);
    CREATE VIRTUAL TABLE IF NOT EXISTS events_fts USING fts5(title);
";

impl SqliteHubStore {
    pub(crate) fn init_event_schema(&self) -> Result<(), StoreError> {
        self.conn
            .execute_batch(&format!(
                "{}{CREATE_EVENT_INDEX_AND_SEARCH}",
                create_event_table("unified_events")
            ))
            .map_err(|err| StoreError::new(format!("init event schema failed: {err}")))
    }

    /// An older store has no `search_key`: its search rows follow the implicit rowid
    /// (ticket 07 layout) or an unindexed `event_id` column (before that). Both lose their
    /// pairing when a compaction renumbers rowids. Runs after the column migrations, so the
    /// old table has every column; each event keeps its rowid as its `search_key`, and the
    /// search rows are rebuilt from the titles.
    pub(crate) fn key_event_search_to_search_key(&self) -> Result<(), StoreError> {
        let has_search_key: bool = self
            .conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM pragma_table_info('unified_events')
                 WHERE name = 'search_key'",
                [],
                |row| row.get(0),
            )
            .map_err(|err| StoreError::new(format!("pragma table_info failed: {err}")))?;
        if has_search_key {
            return Ok(());
        }
        self.conn
            .execute_batch(&format!(
                "
                BEGIN;
                {create_keyed}
                INSERT INTO unified_events_keyed (search_key, {EVENT_COLUMNS})
                    SELECT rowid, {EVENT_COLUMNS} FROM unified_events;
                DROP TABLE unified_events;
                ALTER TABLE unified_events_keyed RENAME TO unified_events;
                DROP TABLE events_fts;
                {CREATE_EVENT_INDEX_AND_SEARCH}
                INSERT INTO events_fts (rowid, title) SELECT search_key, title FROM unified_events;
                COMMIT;
                ",
                create_keyed = create_event_table("unified_events_keyed"),
            ))
            .map_err(|err| StoreError::new(format!("migrate event search failed: {err}")))
    }
}
