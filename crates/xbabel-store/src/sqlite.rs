//! SQLite + FTS5 persistence backing `HubStore`.

use crate::CallHistoryRecord;
use crate::{DraftStore, HubStore, LocalPersonRecord, StoreError};
use rusqlite::{Connection, params};
use std::collections::HashSet;
use std::path::Path;
use xbabel_core::{
    AccountId, ChannelSummary, ContextKind, ConversationKind, ConversationSummary, DraftProposal,
    DraftProposalKind, MeetingLink, PresenceStatus, RsvpStatus, UnifiedEvent,
};

pub struct SqliteHubStore {
    pub(crate) conn: Connection,
}

impl SqliteHubStore {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            crate::private_files::private_dir_all(parent)
                .map_err(|err| StoreError::new(format!("create db dir failed: {err}")))?;
        }
        let conn = Connection::open(path)
            .map_err(|err| StoreError::new(format!("open sqlite failed: {err}")))?;
        // SQLite gives its -wal and -shm files the database file's mode.
        crate::private_files::private_file(path)
            .map_err(|err| StoreError::new(format!("restrict db file failed: {err}")))?;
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
                CREATE TABLE IF NOT EXISTS conversations (
                    id TEXT NOT NULL,
                    account_id TEXT NOT NULL,
                    context TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    title TEXT NOT NULL,
                    unread_count INTEGER NOT NULL,
                    latest_line TEXT NOT NULL,
                    presence TEXT,
                    direct_participant_email TEXT,
                    direct_participant_id TEXT,
                    PRIMARY KEY (account_id, id)
                );
                CREATE TABLE IF NOT EXISTS channels (
                    id TEXT PRIMARY KEY,
                    account_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    unread_count INTEGER NOT NULL,
                    latest_line TEXT NOT NULL,
                    team_id TEXT
                );
                CREATE TABLE IF NOT EXISTS draft_proposals (
                    id TEXT PRIMARY KEY,
                    kind TEXT NOT NULL,
                    context_id TEXT NOT NULL,
                    account_id TEXT NOT NULL,
                    conversation_id TEXT,
                    body TEXT NOT NULL,
                    event_id TEXT,
                    title TEXT,
                    start_epoch_secs INTEGER,
                    end_epoch_secs INTEGER,
                    description TEXT,
                    location TEXT
                );
                CREATE INDEX IF NOT EXISTS idx_draft_proposals_context
                    ON draft_proposals (context_id);
                CREATE TABLE IF NOT EXISTS conversation_archive_walk (
                    account_id TEXT PRIMARY KEY
                );
                CREATE TABLE IF NOT EXISTS call_history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    account_id TEXT NOT NULL,
                    context TEXT NOT NULL,
                    outgoing INTEGER NOT NULL,
                    missed INTEGER NOT NULL,
                    counterpart TEXT NOT NULL,
                    started_at_epoch_secs INTEGER NOT NULL,
                    duration_secs INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS local_people (
                    email TEXT PRIMARY KEY,
                    display_name TEXT NOT NULL,
                    context TEXT NOT NULL,
                    account_id TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS local_person_accounts (
                    email TEXT NOT NULL,
                    account_id TEXT NOT NULL,
                    PRIMARY KEY (email, account_id)
                );
                ",
            )
            .map_err(|err| StoreError::new(format!("init schema failed: {err}")))?;

        self.init_event_schema()?;
        self.ensure_columns()?;
        self.key_event_search_to_search_key()?;
        self.ensure_conversation_columns()?;
        self.ensure_channel_columns()?;
        self.clean_old_latest_lines()?;
        self.init_news_schema()?;
        self.init_transcript_schema()?;
        self.conn
            .execute(
                "INSERT INTO local_person_accounts (email, account_id)
                 SELECT email, account_id FROM local_people
                 WHERE account_id != ''
                 ON CONFLICT(email, account_id) DO NOTHING",
                [],
            )
            .map_err(|err| {
                StoreError::new(format!("backfill local person accounts failed: {err}"))
            })?;
        Ok(())
    }

    fn ensure_columns(&self) -> Result<(), StoreError> {
        let mut stmt = self
            .conn
            .prepare("PRAGMA table_info(unified_events)")
            .map_err(|err| StoreError::new(format!("pragma table_info failed: {err}")))?;
        let cols: HashSet<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(|err| StoreError::new(format!("query table_info failed: {err}")))?
            .collect::<Result<HashSet<_>, _>>()
            .map_err(|err| StoreError::new(format!("collect table_info failed: {err}")))?;

        let migrations = [
            (
                "all_day_date",
                "ALTER TABLE unified_events ADD COLUMN all_day_date TEXT",
            ),
            (
                "all_day_end_date",
                "ALTER TABLE unified_events ADD COLUMN all_day_end_date TEXT",
            ),
            (
                "description",
                "ALTER TABLE unified_events ADD COLUMN description TEXT",
            ),
            (
                "location",
                "ALTER TABLE unified_events ADD COLUMN location TEXT",
            ),
            (
                "source_ids_json",
                "ALTER TABLE unified_events ADD COLUMN source_ids_json TEXT NOT NULL DEFAULT '[]'",
            ),
            (
                "read_only",
                "ALTER TABLE unified_events ADD COLUMN read_only INTEGER NOT NULL DEFAULT 0",
            ),
            (
                "rsvp_status_json",
                "ALTER TABLE unified_events ADD COLUMN rsvp_status_json TEXT",
            ),
            (
                "remote_href",
                "ALTER TABLE unified_events ADD COLUMN remote_href TEXT",
            ),
            ("etag", "ALTER TABLE unified_events ADD COLUMN etag TEXT"),
            (
                "organizer_address",
                "ALTER TABLE unified_events ADD COLUMN organizer_address TEXT",
            ),
            (
                "attendee_addresses_json",
                "ALTER TABLE unified_events ADD COLUMN attendee_addresses_json TEXT NOT NULL DEFAULT '[]'",
            ),
        ];

        for (col, sql) in migrations {
            if !cols.contains(col) {
                self.conn.execute(sql, []).map_err(|err| {
                    StoreError::new(format!("migrate column {col} failed: {err}"))
                })?;
            }
        }
        Ok(())
    }

    /// Latest lines that older versions cached and this one no longer writes: the Slack file
    /// marker, and Teams attachment marks. The next list fills an emptied line again.
    fn clean_old_latest_lines(&self) -> Result<(), StoreError> {
        let failed = |err| StoreError::new(format!("migrate latest lines failed: {err}"));
        self.conn
            .execute(
                "UPDATE conversations SET latest_line = ?1 WHERE latest_line = 'slack:file'",
                [xbabel_core::LatestContent::File.latest_line()],
            )
            .map_err(failed)?;
        for table in ["conversations", "channels"] {
            self.conn
                .execute(
                    &format!(
                        "UPDATE {table} SET latest_line = ''
                         WHERE latest_line LIKE '%<attachment id=\"%\"></attachment>%'"
                    ),
                    [],
                )
                .map_err(failed)?;
        }
        Ok(())
    }

    fn ensure_channel_columns(&self) -> Result<(), StoreError> {
        let mut stmt = self
            .conn
            .prepare("PRAGMA table_info(channels)")
            .map_err(|err| StoreError::new(format!("pragma table_info failed: {err}")))?;
        let cols: HashSet<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(|err| StoreError::new(format!("query table_info failed: {err}")))?
            .collect::<Result<HashSet<_>, _>>()
            .map_err(|err| StoreError::new(format!("collect table_info failed: {err}")))?;
        if !cols.contains("team_id") {
            self.conn
                .execute("ALTER TABLE channels ADD COLUMN team_id TEXT", [])
                .map_err(|err| {
                    StoreError::new(format!("migrate channels.team_id failed: {err}"))
                })?;
        }
        Ok(())
    }

    fn ensure_conversation_columns(&self) -> Result<(), StoreError> {
        let mut stmt = self
            .conn
            .prepare("PRAGMA table_info(conversations)")
            .map_err(|err| StoreError::new(format!("pragma table_info failed: {err}")))?;
        let cols: HashSet<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(|err| StoreError::new(format!("query table_info failed: {err}")))?
            .collect::<Result<HashSet<_>, _>>()
            .map_err(|err| StoreError::new(format!("collect table_info failed: {err}")))?;
        if !cols.contains("presence") {
            self.conn
                .execute("ALTER TABLE conversations ADD COLUMN presence TEXT", [])
                .map_err(|err| StoreError::new(format!("migrate conversations failed: {err}")))?;
        }
        if !cols.contains("direct_participant_email") {
            self.conn
                .execute(
                    "ALTER TABLE conversations ADD COLUMN direct_participant_email TEXT",
                    [],
                )
                .map_err(|err| StoreError::new(format!("migrate conversations failed: {err}")))?;
        }
        if !cols.contains("direct_participant_id") {
            self.conn
                .execute(
                    "ALTER TABLE conversations ADD COLUMN direct_participant_id TEXT",
                    [],
                )
                .map_err(|err| StoreError::new(format!("migrate conversations failed: {err}")))?;
        }
        self.key_conversations_by_account()
    }

    fn key_conversations_by_account(&self) -> Result<(), StoreError> {
        let keyed_by_id_only: bool = self
            .conn
            .query_row(
                "SELECT COUNT(*) = 1 FROM pragma_table_info('conversations') WHERE pk > 0",
                [],
                |row| row.get(0),
            )
            .map_err(|err| StoreError::new(format!("pragma table_info failed: {err}")))?;
        if !keyed_by_id_only {
            return Ok(());
        }
        self.conn
            .execute_batch(
                "
                BEGIN;
                CREATE TABLE conversations_by_account (
                    id TEXT NOT NULL,
                    account_id TEXT NOT NULL,
                    context TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    title TEXT NOT NULL,
                    unread_count INTEGER NOT NULL,
                    latest_line TEXT NOT NULL,
                    presence TEXT,
                    direct_participant_email TEXT,
                    direct_participant_id TEXT,
                    PRIMARY KEY (account_id, id)
                );
                INSERT INTO conversations_by_account
                    SELECT id, account_id, context, kind, title, unread_count, latest_line,
                           presence, direct_participant_email, direct_participant_id
                    FROM conversations;
                DROP TABLE conversations;
                ALTER TABLE conversations_by_account RENAME TO conversations;
                COMMIT;
                ",
            )
            .map_err(|err| StoreError::new(format!("migrate conversations failed: {err}")))
    }

    /// Strip `removed_source_ids` from `events` and rebuild each one's `source_accounts` from
    /// `remaining_source_owners`. An event with no source left is deleted.
    fn strip_calendar_sources(
        &mut self,
        events: Vec<UnifiedEvent>,
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError> {
        let removed: std::collections::HashSet<&str> =
            removed_source_ids.iter().map(String::as_str).collect();
        let owners: std::collections::HashMap<&str, &AccountId> = remaining_source_owners
            .iter()
            .map(|(id, account)| (id.as_str(), account))
            .collect();
        for mut event in events {
            let before = event.source_ids.len();
            event.source_ids.retain(|id| !removed.contains(id.as_str()));
            if event.source_ids.len() == before {
                continue;
            }
            let mut accounts = Vec::new();
            for source_id in &event.source_ids {
                if let Some(account) = owners.get(source_id.as_str())
                    && !accounts.iter().any(|existing| existing == *account)
                {
                    accounts.push((*account).clone());
                }
            }
            event.source_accounts = accounts;
            if event.source_ids.is_empty() {
                delete_event_on(&self.conn, &event.id)?;
            } else {
                upsert_event_on(&self.conn, &event)?;
            }
        }
        Ok(())
    }
}

impl HubStore for SqliteHubStore {
    fn upsert_conversation(
        &mut self,
        conversation: &ConversationSummary,
    ) -> Result<(), StoreError> {
        if !conversation.kind.is_stored() {
            return Err(StoreError::new("channels and meeting chats are not stored"));
        }
        self.conn
            .execute(
                "INSERT INTO conversations (
                    id, account_id, context, kind, title, unread_count, latest_line, presence,
                    direct_participant_email, direct_participant_id
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(account_id, id) DO UPDATE SET
                    context = excluded.context,
                    kind = excluded.kind,
                    title = excluded.title,
                    unread_count = excluded.unread_count,
                    latest_line = excluded.latest_line,
                    presence = excluded.presence,
                    direct_participant_email = excluded.direct_participant_email,
                    direct_participant_id = excluded.direct_participant_id",
                params![
                    conversation.id,
                    conversation.account_id.0,
                    context_to_str(conversation.context),
                    conversation.kind.as_str(),
                    conversation.title,
                    conversation.unread_count,
                    conversation.latest_line,
                    conversation.presence.map(presence_to_str),
                    conversation.direct_participant_email,
                    conversation.direct_participant_id,
                ],
            )
            .map_err(|err| StoreError::new(format!("upsert conversation failed: {err}")))?;
        Ok(())
    }

    fn delete_conversation(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), StoreError> {
        self.conn
            .execute(
                "DELETE FROM conversations WHERE account_id = ?1 AND id = ?2",
                params![account_id.0, conversation_id],
            )
            .map_err(|err| StoreError::new(format!("delete conversation failed: {err}")))?;
        Ok(())
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, account_id, context, kind, title, unread_count, latest_line, presence,
                        direct_participant_email, direct_participant_id
                 FROM conversations
                 ORDER BY title ASC",
            )
            .map_err(|err| StoreError::new(format!("prepare conversation list failed: {err}")))?;
        let rows = stmt
            .query_map([], row_to_conversation)
            .map_err(|err| StoreError::new(format!("query conversations failed: {err}")))?;
        let mut conversations = Vec::new();
        for row in rows {
            conversations
                .push(row.map_err(|err| StoreError::new(format!("row decode failed: {err}")))?);
        }
        Ok(conversations)
    }

    fn search_conversations(&self, _query: &str) -> Result<Vec<ConversationSummary>, StoreError> {
        Ok(Vec::new())
    }

    fn upsert_channel(&mut self, channel: &ChannelSummary) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO channels (
                    id, account_id, title, unread_count, latest_line, team_id
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                    account_id = excluded.account_id,
                    title = excluded.title,
                    unread_count = excluded.unread_count,
                    latest_line = excluded.latest_line,
                    team_id = COALESCE(excluded.team_id, channels.team_id)",
                params![
                    channel.id,
                    channel.account_id.0,
                    channel.title,
                    channel.unread_count,
                    channel.latest_line,
                    channel.team_id,
                ],
            )
            .map_err(|err| StoreError::new(format!("upsert channel failed: {err}")))?;
        Ok(())
    }

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, account_id, title, unread_count, latest_line, team_id
                 FROM channels
                 ORDER BY title ASC",
            )
            .map_err(|err| StoreError::new(format!("prepare channel list failed: {err}")))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(ChannelSummary {
                    id: row.get(0)?,
                    account_id: AccountId(row.get(1)?),
                    title: row.get(2)?,
                    unread_count: row.get::<_, i64>(3)? as u32,
                    latest_line: row.get(4)?,
                    team_id: row.get(5)?,
                    image: None,
                })
            })
            .map_err(|err| StoreError::new(format!("query channels failed: {err}")))?;
        let mut channels = Vec::new();
        for row in rows {
            channels.push(
                row.map_err(|err| StoreError::new(format!("channel row decode failed: {err}")))?,
            );
        }
        Ok(channels)
    }

    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), StoreError> {
        upsert_event_on(&self.conn, event)
    }

    fn upsert_unified_events(&mut self, events: &[UnifiedEvent]) -> Result<(), StoreError> {
        let tx = self
            .conn
            .transaction()
            .map_err(|err| StoreError::new(format!("begin event batch tx failed: {err}")))?;
        for event in events {
            upsert_event_on(&tx, event)?;
        }
        tx.commit()
            .map_err(|err| StoreError::new(format!("commit event batch failed: {err}")))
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
                        source_accounts_json, meeting_links_json,
                        all_day_date, all_day_end_date, description, location,
                        source_ids_json, read_only, rsvp_status_json, remote_href, etag,
                        organizer_address, attendee_addresses_json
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
                        e.source_accounts_json, e.meeting_links_json,
                        e.all_day_date, e.all_day_end_date, e.description, e.location,
                        e.source_ids_json, e.read_only, e.rsvp_status_json, e.remote_href, e.etag,
                        e.organizer_address, e.attendee_addresses_json
                 FROM events_fts f
                 JOIN unified_events e ON e.search_key = f.rowid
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

    fn forget_account(
        &mut self,
        account_id: &AccountId,
        removed_source_ids: &[String],
    ) -> Result<(), StoreError> {
        self.conn
            .execute(
                "DELETE FROM conversations WHERE account_id = ?1",
                params![account_id.0],
            )
            .map_err(|err| StoreError::new(format!("delete conversations failed: {err}")))?;
        self.conn
            .execute(
                "DELETE FROM channels WHERE account_id = ?1",
                params![account_id.0],
            )
            .map_err(|err| StoreError::new(format!("delete channels failed: {err}")))?;
        self.conn
            .execute(
                "DELETE FROM draft_proposals WHERE account_id = ?1",
                params![account_id.0],
            )
            .map_err(|err| StoreError::new(format!("delete drafts failed: {err}")))?;
        let events = self.list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        for mut event in events {
            if !event.source_accounts.iter().any(|id| id == account_id) {
                continue;
            }
            event.source_accounts.retain(|id| id != account_id);
            event
                .source_ids
                .retain(|id| !removed_source_ids.iter().any(|removed| removed == id));
            if event.source_accounts.is_empty() {
                delete_event_on(&self.conn, &event.id)?;
            } else {
                self.upsert_unified_event(&event)?;
            }
        }
        Ok(())
    }

    fn delete_unified_event(&mut self, event_id: &str) -> Result<(), StoreError> {
        delete_event_on(&self.conn, event_id)
    }

    fn forget_calendar_sources(
        &mut self,
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError> {
        if removed_source_ids.is_empty() {
            return Ok(());
        }
        let events = self.list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        self.strip_calendar_sources(events, removed_source_ids, remaining_source_owners)
    }

    fn forget_calendar_sources_of_events(
        &mut self,
        event_ids: &[String],
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError> {
        if event_ids.is_empty() || removed_source_ids.is_empty() {
            return Ok(());
        }
        let named: std::collections::HashSet<&str> = event_ids.iter().map(String::as_str).collect();
        let events = self
            .list_events_in_range(i64::MIN / 2, i64::MAX / 2)?
            .into_iter()
            .filter(|event| named.contains(event.id.as_str()))
            .collect();
        self.strip_calendar_sources(events, removed_source_ids, remaining_source_owners)
    }

    fn set_account_history_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
    ) -> Result<(), StoreError> {
        let context = context_to_str(context);
        self.conn
            .execute(
                "UPDATE conversations SET context = ?1 WHERE account_id = ?2",
                params![context, account_id.0],
            )
            .map_err(|err| StoreError::new(format!("update conversation context failed: {err}")))?;
        self.conn
            .execute(
                "UPDATE draft_proposals SET context_id = ?1 WHERE account_id = ?2",
                params![context, account_id.0],
            )
            .map_err(|err| StoreError::new(format!("update draft context failed: {err}")))?;
        Ok(())
    }

    fn replace_call_history(&mut self, rows: &[CallHistoryRecord]) -> Result<(), StoreError> {
        let tx = self
            .conn
            .transaction()
            .map_err(|err| StoreError::new(format!("call history transaction failed: {err}")))?;
        tx.execute("DELETE FROM call_history", [])
            .map_err(|err| StoreError::new(format!("clear call history failed: {err}")))?;
        for row in rows {
            tx.execute(
                "INSERT INTO call_history (
                    account_id, context, outgoing, missed, counterpart,
                    started_at_epoch_secs, duration_secs
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    row.account_id.0,
                    context_to_str(row.context),
                    i64::from(row.outgoing),
                    i64::from(row.missed),
                    row.counterpart,
                    row.started_at_epoch_secs,
                    i64::try_from(row.duration_secs).unwrap_or(i64::MAX),
                ],
            )
            .map_err(|err| StoreError::new(format!("insert call history failed: {err}")))?;
        }
        tx.commit()
            .map_err(|err| StoreError::new(format!("commit call history failed: {err}")))?;
        Ok(())
    }

    fn list_call_history(&self) -> Result<Vec<CallHistoryRecord>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT account_id, context, outgoing, missed, counterpart,
                        started_at_epoch_secs, duration_secs
                 FROM call_history ORDER BY id ASC",
            )
            .map_err(|err| StoreError::new(format!("prepare call history failed: {err}")))?;
        let rows = stmt
            .query_map([], |row| {
                let context: String = row.get(1)?;
                let duration: i64 = row.get(6)?;
                Ok(CallHistoryRecord {
                    account_id: AccountId(row.get(0)?),
                    context: context_from_str(&context).map_err(|err| {
                        rusqlite::Error::FromSqlConversionFailure(
                            1,
                            rusqlite::types::Type::Text,
                            Box::new(err),
                        )
                    })?,
                    outgoing: row.get::<_, i64>(2)? != 0,
                    missed: row.get::<_, i64>(3)? != 0,
                    counterpart: row.get(4)?,
                    started_at_epoch_secs: row.get(5)?,
                    duration_secs: u64::try_from(duration).unwrap_or(0),
                })
            })
            .map_err(|err| StoreError::new(format!("query call history failed: {err}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|err| StoreError::new(format!("read call history failed: {err}")))
    }

    fn mark_conversation_archive_walk_finished(
        &mut self,
        account_id: &AccountId,
    ) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO conversation_archive_walk (account_id) VALUES (?1)
                 ON CONFLICT(account_id) DO NOTHING",
                params![account_id.0],
            )
            .map_err(|err| StoreError::new(format!("mark archive walk failed: {err}")))?;
        Ok(())
    }

    fn list_finished_conversation_archive_walks(&self) -> Result<Vec<AccountId>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT account_id FROM conversation_archive_walk ORDER BY account_id ASC")
            .map_err(|err| StoreError::new(format!("prepare archive walks failed: {err}")))?;
        let rows = stmt
            .query_map([], |row| Ok(AccountId(row.get(0)?)))
            .map_err(|err| StoreError::new(format!("query archive walks failed: {err}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|err| StoreError::new(format!("read archive walks failed: {err}")))
    }

    fn upsert_local_person(&mut self, record: &LocalPersonRecord) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO local_people (email, display_name, context, account_id)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(email) DO UPDATE SET
                    display_name = excluded.display_name,
                    context = excluded.context",
                params![
                    record.email,
                    record.display_name,
                    context_to_str(record.context),
                    record.account_id.0,
                ],
            )
            .map_err(|err| StoreError::new(format!("upsert local person failed: {err}")))?;
        self.conn
            .execute(
                "INSERT INTO local_person_accounts (email, account_id)
                 VALUES (?1, ?2)
                 ON CONFLICT(email, account_id) DO NOTHING",
                params![record.email, record.account_id.0],
            )
            .map_err(|err| StoreError::new(format!("upsert local person account failed: {err}")))?;
        Ok(())
    }

    fn list_local_people(&self) -> Result<Vec<LocalPersonRecord>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT p.display_name, p.email, p.context, a.account_id
                 FROM local_people p
                 JOIN local_person_accounts a ON a.email = p.email
                 ORDER BY p.email ASC, a.account_id ASC",
            )
            .map_err(|err| StoreError::new(format!("prepare local people failed: {err}")))?;
        let rows = stmt
            .query_map([], |row| {
                let context: String = row.get(2)?;
                Ok(LocalPersonRecord {
                    display_name: row.get(0)?,
                    email: row.get(1)?,
                    context: context_from_str(&context).map_err(|err| {
                        rusqlite::Error::FromSqlConversionFailure(
                            2,
                            rusqlite::types::Type::Text,
                            Box::new(err),
                        )
                    })?,
                    account_id: AccountId(row.get(3)?),
                })
            })
            .map_err(|err| StoreError::new(format!("query local people failed: {err}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|err| StoreError::new(format!("read local people failed: {err}")))
    }
}

impl DraftStore for SqliteHubStore {
    fn create_draft(&mut self, draft: &DraftProposal) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO draft_proposals (
                    id, kind, context_id, account_id, conversation_id, body,
                    event_id, title, start_epoch_secs, end_epoch_secs, description, location
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    draft.id,
                    draft_kind_to_str(draft.kind),
                    context_to_str(draft.context_id),
                    draft.account_id.0,
                    draft.conversation_id,
                    draft.body,
                    draft.event_id,
                    draft.title,
                    draft.start_epoch_secs,
                    draft.end_epoch_secs,
                    draft.description,
                    draft.location,
                ],
            )
            .map_err(|err| StoreError::new(format!("create draft failed: {err}")))?;
        Ok(())
    }

    fn list_drafts_by_context(
        &self,
        context_id: ContextKind,
    ) -> Result<Vec<DraftProposal>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, context_id, account_id, conversation_id, body,
                        event_id, title, start_epoch_secs, end_epoch_secs, description, location
                 FROM draft_proposals
                 WHERE context_id = ?1
                 ORDER BY id ASC",
            )
            .map_err(|err| StoreError::new(format!("prepare draft list failed: {err}")))?;
        let rows = stmt
            .query_map(params![context_to_str(context_id)], row_to_draft)
            .map_err(|err| StoreError::new(format!("query drafts failed: {err}")))?;
        let mut drafts = Vec::new();
        for row in rows {
            drafts.push(row.map_err(|err| StoreError::new(format!("row decode failed: {err}")))?);
        }
        Ok(drafts)
    }

    fn discard_draft(&mut self, id: &str) -> Result<(), StoreError> {
        self.conn
            .execute("DELETE FROM draft_proposals WHERE id = ?1", params![id])
            .map_err(|err| StoreError::new(format!("discard draft failed: {err}")))?;
        Ok(())
    }
}

fn draft_kind_to_str(kind: DraftProposalKind) -> &'static str {
    match kind {
        DraftProposalKind::ChatReply => "ChatReply",
        DraftProposalKind::CalendarCreate => "CalendarCreate",
        DraftProposalKind::CalendarUpdate => "CalendarUpdate",
    }
}

fn draft_kind_from_str(raw: &str) -> Result<DraftProposalKind, StoreError> {
    match raw {
        "ChatReply" => Ok(DraftProposalKind::ChatReply),
        "CalendarCreate" => Ok(DraftProposalKind::CalendarCreate),
        "CalendarUpdate" => Ok(DraftProposalKind::CalendarUpdate),
        other => Err(StoreError::new(format!("unknown draft kind {other}"))),
    }
}

fn row_to_draft(row: &rusqlite::Row<'_>) -> rusqlite::Result<DraftProposal> {
    let kind: String = row.get(1)?;
    let context: String = row.get(2)?;
    Ok(DraftProposal {
        id: row.get(0)?,
        kind: draft_kind_from_str(&kind).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(err))
        })?,
        context_id: context_from_str(&context).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(err))
        })?,
        account_id: AccountId(row.get(3)?),
        conversation_id: row.get(4)?,
        body: row.get(5)?,
        event_id: row.get(6)?,
        title: row.get(7)?,
        start_epoch_secs: row.get(8)?,
        end_epoch_secs: row.get(9)?,
        description: row.get(10)?,
        location: row.get(11)?,
    })
}

fn presence_to_str(presence: PresenceStatus) -> &'static str {
    match presence {
        PresenceStatus::Available => "available",
        PresenceStatus::Busy => "busy",
        PresenceStatus::InCall => "in_call",
        PresenceStatus::Away => "away",
        PresenceStatus::Offline => "offline",
    }
}

fn presence_from_str(raw: &str) -> Option<PresenceStatus> {
    match raw {
        "available" => Some(PresenceStatus::Available),
        "busy" => Some(PresenceStatus::Busy),
        "in_call" => Some(PresenceStatus::InCall),
        "away" => Some(PresenceStatus::Away),
        "offline" => Some(PresenceStatus::Offline),
        _ => None,
    }
}

fn context_to_str(context: ContextKind) -> &'static str {
    match context {
        ContextKind::Work => "work",
        ContextKind::Personal => "personal",
    }
}

fn context_from_str(raw: &str) -> Result<ContextKind, StoreError> {
    match raw {
        "work" => Ok(ContextKind::Work),
        "personal" => Ok(ContextKind::Personal),
        other => Err(StoreError::new(format!("unknown context {other}"))),
    }
}

fn row_to_conversation(row: &rusqlite::Row<'_>) -> rusqlite::Result<ConversationSummary> {
    let context: String = row.get(2)?;
    let kind: String = row.get(3)?;
    Ok(ConversationSummary {
        id: row.get(0)?,
        account_id: AccountId(row.get(1)?),
        context: context_from_str(&context).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(err))
        })?,
        kind: ConversationKind::parse(&kind).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                Box::new(StoreError::new(format!("unknown conversation kind {kind}"))),
            )
        })?,
        title: row.get(4)?,
        unread_count: row.get(5)?,
        latest_line: row.get(6)?,
        latest_from_self: false,
        presence: row
            .get::<_, Option<String>>(7)?
            .as_deref()
            .and_then(presence_from_str),
        direct_participant_email: row.get(8)?,
        direct_participant_id: row.get(9)?,
    })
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
    let source_ids_json: String = row.get(11)?;
    let read_only_int: i64 = row.get(12)?;
    let rsvp_json: Option<String> = row.get(13)?;
    let attendee_addresses_json: String = row.get(17)?;
    let attendee_addresses: Vec<String> =
        serde_json::from_str(&attendee_addresses_json).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(
                17,
                rusqlite::types::Type::Text,
                Box::new(err),
            )
        })?;

    let source_accounts: Vec<AccountId> = serde_json::from_str(&accounts_json).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(5, rusqlite::types::Type::Text, Box::new(err))
    })?;
    let meeting_links: Vec<MeetingLink> = serde_json::from_str(&links_json).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(err))
    })?;
    let source_ids: Vec<String> = serde_json::from_str(&source_ids_json).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(11, rusqlite::types::Type::Text, Box::new(err))
    })?;
    let rsvp_status: Option<RsvpStatus> = rsvp_json
        .map(|raw| {
            serde_json::from_str(&raw).map_err(|err| {
                rusqlite::Error::FromSqlConversionFailure(
                    13,
                    rusqlite::types::Type::Text,
                    Box::new(err),
                )
            })
        })
        .transpose()?;

    Ok(UnifiedEvent {
        id: row.get(0)?,
        ical_uid: row.get(1)?,
        title: row.get(2)?,
        start_epoch_secs: row.get(3)?,
        end_epoch_secs: row.get(4)?,
        source_accounts,
        meeting_links,
        all_day_date: row.get(7)?,
        all_day_end_date: row.get(8)?,
        description: row.get(9)?,
        location: row.get(10)?,
        source_ids,
        read_only: read_only_int != 0,
        rsvp_status,
        remote_href: row.get(14)?,
        etag: row.get(15)?,
        organizer_address: row.get(16)?,
        attendee_addresses,
    })
}

/// Write one **UnifiedEvent** row and its FTS row on `conn` (a connection or an open transaction).
fn upsert_event_on(conn: &Connection, event: &UnifiedEvent) -> Result<(), StoreError> {
    let accounts_json = serde_json::to_string(&event.source_accounts)
        .map_err(|err| StoreError::new(format!("serialize accounts failed: {err}")))?;
    let links_json = serde_json::to_string(&event.meeting_links)
        .map_err(|err| StoreError::new(format!("serialize links failed: {err}")))?;
    let source_ids_json = serde_json::to_string(&event.source_ids)
        .map_err(|err| StoreError::new(format!("serialize source_ids failed: {err}")))?;
    let attendee_addresses_json = serde_json::to_string(&event.attendee_addresses)
        .map_err(|err| StoreError::new(format!("serialize attendee addresses failed: {err}")))?;
    let rsvp_status_json = event
        .rsvp_status
        .map(|r| serde_json::to_string(&r))
        .transpose()
        .map_err(|err| StoreError::new(format!("serialize rsvp failed: {err}")))?;

    conn.execute(
        "INSERT INTO unified_events (
                id, ical_uid, title, start_epoch_secs, end_epoch_secs,
                source_accounts_json, meeting_links_json,
                all_day_date, all_day_end_date, description, location,
                source_ids_json, read_only, rsvp_status_json, remote_href, etag,
                organizer_address, attendee_addresses_json
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                ?17, ?18)
             ON CONFLICT(id) DO UPDATE SET
                ical_uid = excluded.ical_uid,
                title = excluded.title,
                start_epoch_secs = excluded.start_epoch_secs,
                end_epoch_secs = excluded.end_epoch_secs,
                source_accounts_json = excluded.source_accounts_json,
                meeting_links_json = excluded.meeting_links_json,
                all_day_date = excluded.all_day_date,
                all_day_end_date = excluded.all_day_end_date,
                description = excluded.description,
                location = excluded.location,
                source_ids_json = excluded.source_ids_json,
                read_only = excluded.read_only,
                rsvp_status_json = excluded.rsvp_status_json,
                remote_href = excluded.remote_href,
                etag = excluded.etag,
                organizer_address = excluded.organizer_address,
                attendee_addresses_json = excluded.attendee_addresses_json",
        params![
            event.id,
            event.ical_uid,
            event.title,
            event.start_epoch_secs,
            event.end_epoch_secs,
            accounts_json,
            links_json,
            event.all_day_date,
            event.all_day_end_date,
            event.description,
            event.location,
            source_ids_json,
            i64::from(event.read_only),
            rsvp_status_json,
            event.remote_href,
            event.etag,
            event.organizer_address,
            attendee_addresses_json,
        ],
    )
    .map_err(|err| StoreError::new(format!("upsert event failed: {err}")))?;

    // The search row's rowid is the event's `search_key`, so replacing it is a key lookup,
    // not a scan of the whole FTS table. An upsert keeps the event's `search_key`.
    let rowid: i64 = conn
        .query_row(
            "SELECT search_key FROM unified_events WHERE id = ?1",
            params![event.id],
            |row| row.get(0),
        )
        .map_err(|err| StoreError::new(format!("read event rowid failed: {err}")))?;
    conn.execute("DELETE FROM events_fts WHERE rowid = ?1", params![rowid])
        .map_err(|err| StoreError::new(format!("delete stale fts row failed: {err}")))?;
    conn.execute(
        "INSERT INTO events_fts (rowid, title) VALUES (?1, ?2)",
        params![rowid, event.title],
    )
    .map_err(|err| StoreError::new(format!("insert fts row failed: {err}")))?;

    Ok(())
}

/// Deletes an event and its search row. The search row goes first: once the event row
/// is gone its `search_key` can be handed to the next new event.
fn delete_event_on(conn: &Connection, event_id: &str) -> Result<(), StoreError> {
    conn.execute(
        "DELETE FROM events_fts WHERE rowid = (SELECT search_key FROM unified_events WHERE id = ?1)",
        params![event_id],
    )
    .map_err(|err| StoreError::new(format!("delete event search failed: {err}")))?;
    conn.execute(
        "DELETE FROM unified_events WHERE id = ?1",
        params![event_id],
    )
    .map_err(|err| StoreError::new(format!("delete event failed: {err}")))?;
    Ok(())
}
