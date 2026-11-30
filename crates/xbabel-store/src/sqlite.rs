//! SQLite + FTS5 persistence backing `HubStore`.

use crate::{HubStore, StoreError};
use rusqlite::{Connection, params};
use std::path::Path;
use xbabel_core::{AccountId, ConversationSummary, MeetingLink, UnifiedEvent};

pub struct SqliteHubStore {
    conn: Connection,
}

impl SqliteHubStore {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| StoreError::new(format!("create db dir failed: {err}")))?;
        }
        let conn = Connection::open(path)
            .map_err(|err| StoreError::new(format!("open sqlite failed: {err}")))?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()
            .map_err(|err| StoreError::new(format!("open in-memory sqlite failed: {err}")))?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<(), StoreError> {
        self.conn
            .execute_batch(
                "
                PRAGMA journal_mode = WAL;
                CREATE TABLE IF NOT EXISTS unified_events (
                    id TEXT PRIMARY KEY,
                    ical_uid TEXT,
                    title TEXT NOT NULL,
                    start_epoch_secs INTEGER NOT NULL,
                    end_epoch_secs INTEGER NOT NULL,
                    source_accounts_json TEXT NOT NULL,
                    meeting_links_json TEXT NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_unified_events_range
                    ON unified_events (start_epoch_secs, end_epoch_secs);
                CREATE VIRTUAL TABLE IF NOT EXISTS events_fts USING fts5(
                    event_id UNINDEXED,
                    title
                );
                ",
            )
            .map_err(|err| StoreError::new(format!("init schema failed: {err}")))
    }
}

impl HubStore for SqliteHubStore {
    fn search_conversations(&self, _query: &str) -> Result<Vec<ConversationSummary>, StoreError> {
        Ok(Vec::new())
    }

    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), StoreError> {
        let accounts_json = serde_json::to_string(&event.source_accounts)
            .map_err(|err| StoreError::new(format!("serialize accounts failed: {err}")))?;
        let links_json = serde_json::to_string(&event.meeting_links)
            .map_err(|err| StoreError::new(format!("serialize links failed: {err}")))?;

        self.conn
            .execute(
                "INSERT INTO unified_events (
                    id, ical_uid, title, start_epoch_secs, end_epoch_secs,
                    source_accounts_json, meeting_links_json
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                    ical_uid = excluded.ical_uid,
                    title = excluded.title,
                    start_epoch_secs = excluded.start_epoch_secs,
                    end_epoch_secs = excluded.end_epoch_secs,
                    source_accounts_json = excluded.source_accounts_json,
                    meeting_links_json = excluded.meeting_links_json",
                params![
                    event.id,
                    event.ical_uid,
                    event.title,
                    event.start_epoch_secs,
                    event.end_epoch_secs,
                    accounts_json,
                    links_json,
                ],
            )
            .map_err(|err| StoreError::new(format!("upsert event failed: {err}")))?;

        self.conn
            .execute(
                "DELETE FROM events_fts WHERE event_id = ?1",
                params![event.id],
            )
            .map_err(|err| StoreError::new(format!("delete stale fts row failed: {err}")))?;

        self.conn
            .execute(
                "INSERT INTO events_fts (event_id, title) VALUES (?1, ?2)",
                params![event.id, event.title],
            )
            .map_err(|err| StoreError::new(format!("insert fts row failed: {err}")))?;

        Ok(())
    }

    fn list_events_in_range(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, ical_uid, title, start_epoch_secs, end_epoch_secs,
                        source_accounts_json, meeting_links_json
                 FROM unified_events
                 WHERE end_epoch_secs >= ?1 AND start_epoch_secs <= ?2
                 ORDER BY start_epoch_secs ASC, title ASC",
            )
            .map_err(|err| StoreError::new(format!("prepare range query failed: {err}")))?;

        let rows = stmt
            .query_map(params![from_epoch_secs, to_epoch_secs], row_to_event)
            .map_err(|err| StoreError::new(format!("query range failed: {err}")))?;

        let mut events = Vec::new();
        for row in rows {
            events.push(row.map_err(|err| StoreError::new(format!("row decode failed: {err}")))?);
        }
        Ok(events)
    }

    fn search_events(&self, query: &str) -> Result<Vec<UnifiedEvent>, StoreError> {
        let Some(fts_query) = build_fts_prefix_query(query) else {
            return Ok(Vec::new());
        };

        let mut stmt = self
            .conn
            .prepare(
                "SELECT e.id, e.ical_uid, e.title, e.start_epoch_secs, e.end_epoch_secs,
                        e.source_accounts_json, e.meeting_links_json
                 FROM events_fts f
                 JOIN unified_events e ON e.id = f.event_id
                 WHERE events_fts MATCH ?1
                 ORDER BY e.start_epoch_secs ASC, e.title ASC",
            )
            .map_err(|err| StoreError::new(format!("prepare fts search failed: {err}")))?;

        let rows = stmt
            .query_map(params![fts_query], row_to_event)
            .map_err(|err| StoreError::new(format!("fts search failed: {err}")))?;

        let mut events = Vec::new();
        for row in rows {
            events.push(row.map_err(|err| StoreError::new(format!("row decode failed: {err}")))?);
        }
        Ok(events)
    }
}

fn build_fts_prefix_query(raw: &str) -> Option<String> {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .map(|tok| {
            tok.chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect::<String>()
        })
        .filter(|tok| !tok.is_empty())
        .map(|tok| format!("\"{tok}\"*"))
        .collect();

    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" "))
    }
}

fn row_to_event(row: &rusqlite::Row<'_>) -> rusqlite::Result<UnifiedEvent> {
    let accounts_json: String = row.get(5)?;
    let links_json: String = row.get(6)?;
    let source_accounts: Vec<AccountId> = serde_json::from_str(&accounts_json).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(5, rusqlite::types::Type::Text, Box::new(err))
    })?;
    let meeting_links: Vec<MeetingLink> = serde_json::from_str(&links_json).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(err))
    })?;

    Ok(UnifiedEvent {
        id: row.get(0)?,
        ical_uid: row.get(1)?,
        title: row.get(2)?,
        start_epoch_secs: row.get(3)?,
        end_epoch_secs: row.get(4)?,
        source_accounts,
        meeting_links,
    })
}
