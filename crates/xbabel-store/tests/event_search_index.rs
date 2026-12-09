//! Event search finds each **UnifiedEvent** by its current title, one hit per event.

use xbabel_core::{AccountId, UnifiedEvent};
use xbabel_store::{HubStore, SqliteHubStore};

fn event(id: &str, title: &str) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: title.into(),
        start_epoch_secs: 1_765_000_000,
        end_epoch_secs: 1_765_001_800,
        source_accounts: vec![AccountId("work-google".into())],
        source_ids: vec!["google-primary".into()],
        ..UnifiedEvent::default()
    }
}

#[test]
fn an_event_upserted_twice_is_found_by_its_new_title_only() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_events(&[event("ev-1", "Architecture Sync")])
        .expect("first upsert");
    let renamed = event("ev-1", "Platform Review");

    store
        .upsert_unified_events(std::slice::from_ref(&renamed))
        .expect("second upsert");

    assert_eq!(
        store.search_events("plat").expect("new title"),
        vec![renamed]
    );
    assert_eq!(
        store.search_events("arch").expect("old title"),
        Vec::<UnifiedEvent>::new()
    );
}

#[test]
fn an_event_whose_last_calendar_source_is_forgotten_is_no_longer_found() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_events(&[event("ev-1", "Architecture Sync")])
        .expect("upsert");

    store
        .forget_calendar_sources(&["google-primary".into()], &[])
        .expect("forget source");
    store
        .upsert_unified_events(&[event("ev-2", "Dentist Appointment")])
        .expect("a later event");

    assert_eq!(
        store.search_events("arch").expect("search"),
        Vec::<UnifiedEvent>::new()
    );
}

#[test]
fn an_event_whose_only_account_is_forgotten_is_no_longer_found() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_events(&[event("ev-1", "Architecture Sync")])
        .expect("upsert");

    store
        .forget_account(&AccountId("work-google".into()), &["google-primary".into()])
        .expect("forget account");
    store
        .upsert_unified_events(&[event("ev-2", "Dentist Appointment")])
        .expect("a later event");

    assert_eq!(
        store.search_events("arch").expect("search"),
        Vec::<UnifiedEvent>::new()
    );
}

/// A store as the app wrote it before the search rows were keyed to the event rows:
/// `events_fts` carries `event_id` as an unindexed column, and its rowids follow no event.
fn store_with_the_old_search_table(path: &std::path::Path) {
    let conn = rusqlite::Connection::open(path).expect("open old store");
    conn.execute_batch(
        "
        CREATE TABLE unified_events (
            id TEXT PRIMARY KEY,
            ical_uid TEXT,
            title TEXT NOT NULL,
            start_epoch_secs INTEGER NOT NULL,
            end_epoch_secs INTEGER NOT NULL,
            source_accounts_json TEXT NOT NULL,
            meeting_links_json TEXT NOT NULL
        );
        CREATE VIRTUAL TABLE events_fts USING fts5(event_id UNINDEXED, title);
        INSERT INTO unified_events VALUES
            ('ev-1', NULL, 'Architecture Sync', 1765000000, 1765001800, '[\"work-google\"]', '[]'),
            ('ev-2', NULL, 'Dentist Appointment', 1765000000, 1765001800, '[\"work-google\"]', '[]');
        INSERT INTO events_fts (rowid, event_id, title) VALUES
            (907, 'ev-2', 'Dentist Appointment'),
            (311, 'ev-1', 'Architecture Sync');
        ",
    )
    .expect("old schema");
}

#[test]
fn a_store_with_the_old_search_table_finds_its_events_after_reopen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    store_with_the_old_search_table(&path);

    let store = SqliteHubStore::open(&path).expect("reopen");

    let ids = |query: &str| -> Vec<String> {
        store
            .search_events(query)
            .expect("search")
            .into_iter()
            .map(|event| event.id)
            .collect()
    };
    assert_eq!(ids("arch"), vec!["ev-1".to_string()]);
    assert_eq!(ids("dent"), vec!["ev-2".to_string()]);
}

#[test]
fn an_upsert_after_reopening_an_old_store_leaves_one_search_hit_per_event() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    store_with_the_old_search_table(&path);
    let mut store = SqliteHubStore::open(&path).expect("reopen");
    let renamed = event("ev-1", "Architecture Review");

    store
        .upsert_unified_events(&[renamed.clone(), event("ev-2", "Dentist Appointment")])
        .expect("upsert after reopen");

    assert_eq!(store.search_events("arch").expect("search"), vec![renamed]);
    assert_eq!(store.search_events("dent").expect("search").len(), 1);
}

fn event_from_source(id: &str, title: &str, source_id: &str) -> UnifiedEvent {
    UnifiedEvent {
        source_ids: vec![source_id.into()],
        ..event(id, title)
    }
}

#[test]
fn a_search_after_vacuum_finds_exactly_the_matching_events() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let mut store = SqliteHubStore::open(&path).expect("open store");
        store
            .upsert_unified_events(&[
                event_from_source("ev-1", "Dentist Appointment", "gone-cal"),
                event_from_source("ev-2", "Budget Planning", "gone-cal"),
                event_from_source("ev-3", "Architecture Sync", "kept-cal"),
                event_from_source("ev-4", "Platform Review", "kept-cal"),
            ])
            .expect("upsert");
        store
            .forget_calendar_sources(&["gone-cal".into()], &[])
            .expect("forget the first two events");
    }
    rusqlite::Connection::open(&path)
        .expect("open for vacuum")
        .execute_batch("VACUUM;")
        .expect("vacuum");

    let store = SqliteHubStore::open(&path).expect("reopen");

    let ids = |query: &str| -> Vec<String> {
        store
            .search_events(query)
            .expect("search")
            .into_iter()
            .map(|event| event.id)
            .collect()
    };
    assert_eq!(ids("arch"), vec!["ev-3".to_string()]);
    assert_eq!(ids("plat"), vec!["ev-4".to_string()]);
}

/// Compacts `path` the way `sqlite3 hub.sqlite .dump | sqlite3 compacted.sqlite` does:
/// every ordinary table is reinserted row by row from its columns, so a table without an
/// explicit integer key gets fresh, gap-free rowids. Virtual tables keep their rowids, as
/// the dump writes their storage verbatim. SQLite documents that `VACUUM` may renumber the
/// same way; today's `VACUUM` happens to copy rowids, which the test above pins.
fn dump_and_reload(path: &std::path::Path) {
    let compacted = path.with_extension("compacted");
    let conn = rusqlite::Connection::open(path).expect("open for dump");
    conn.execute(
        "ATTACH DATABASE ?1 AS compacted",
        [compacted.to_str().expect("utf-8 path")],
    )
    .expect("attach");
    let tables: Vec<(String, String)> = conn
        .prepare("SELECT name, sql FROM main.sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY rowid")
        .expect("prepare schema")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("read schema")
        .map(|row| row.expect("schema row"))
        .collect();
    let virtual_tables: Vec<&str> = tables
        .iter()
        .filter(|(_, sql)| sql.starts_with("CREATE VIRTUAL"))
        .map(|(name, _)| name.as_str())
        .collect();
    let is_shadow = |name: &str| {
        virtual_tables
            .iter()
            .any(|v| name.starts_with(&format!("{v}_")))
    };
    for (name, sql) in tables.iter().filter(|(name, _)| !is_shadow(name)) {
        // `ALTER TABLE … RENAME` stores the new name quoted.
        let quoted = format!("\"{name}\"");
        let stored_name = if sql.contains(&quoted) {
            quoted.as_str()
        } else {
            name.as_str()
        };
        let create = sql.replacen(stored_name, &format!("compacted.\"{name}\""), 1);
        conn.execute_batch(&create).expect("create in compacted");
        let copy = if virtual_tables.contains(&name.as_str()) {
            format!(
                "INSERT INTO compacted.\"{name}\" (rowid, title) SELECT rowid, title FROM main.\"{name}\""
            )
        } else {
            format!("INSERT INTO compacted.\"{name}\" SELECT * FROM main.\"{name}\" ORDER BY 1")
        };
        conn.execute_batch(&copy).expect("copy rows");
    }
    drop(conn);
    std::fs::rename(&compacted, path).expect("replace with compacted store");
}

#[test]
fn a_search_after_a_dump_and_reload_finds_exactly_the_matching_events() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let mut store = SqliteHubStore::open(&path).expect("open store");
        store
            .upsert_unified_events(&[
                event_from_source("ev-1", "Dentist Appointment", "gone-cal"),
                event_from_source("ev-2", "Budget Planning", "gone-cal"),
                event_from_source("ev-3", "Architecture Sync", "kept-cal"),
                event_from_source("ev-4", "Platform Review", "kept-cal"),
            ])
            .expect("upsert");
        store
            .forget_calendar_sources(&["gone-cal".into()], &[])
            .expect("forget the first two events");
    }
    dump_and_reload(&path);

    let store = SqliteHubStore::open(&path).expect("reopen");

    let ids = |query: &str| -> Vec<String> {
        store
            .search_events(query)
            .expect("search")
            .into_iter()
            .map(|event| event.id)
            .collect()
    };
    assert_eq!(ids("arch"), vec!["ev-3".to_string()]);
    assert_eq!(ids("plat"), vec!["ev-4".to_string()]);
}

/// A store as ticket 07 of `network-off-the-ui-callbacks` left it: each search row shares
/// the implicit rowid of its event, and two forgotten events left gaps in those rowids.
fn store_with_search_keyed_to_the_implicit_rowid(path: &std::path::Path) {
    let conn = rusqlite::Connection::open(path).expect("open ticket-07 store");
    conn.execute_batch(
        "
        CREATE TABLE unified_events (
            id TEXT PRIMARY KEY,
            ical_uid TEXT,
            title TEXT NOT NULL,
            start_epoch_secs INTEGER NOT NULL,
            end_epoch_secs INTEGER NOT NULL,
            source_accounts_json TEXT NOT NULL,
            meeting_links_json TEXT NOT NULL
        );
        CREATE INDEX idx_unified_events_range
            ON unified_events (start_epoch_secs, end_epoch_secs);
        CREATE VIRTUAL TABLE events_fts USING fts5(title);
        INSERT INTO unified_events (rowid, id, title, start_epoch_secs, end_epoch_secs,
                                    source_accounts_json, meeting_links_json) VALUES
            (3, 'ev-3', 'Architecture Sync', 1765000000, 1765001800, '[\"work-google\"]', '[]'),
            (4, 'ev-4', 'Platform Review', 1765000000, 1765001800, '[\"work-google\"]', '[]');
        INSERT INTO events_fts (rowid, title) VALUES
            (3, 'Architecture Sync'),
            (4, 'Platform Review');
        ",
    )
    .expect("ticket-07 schema");
}

#[test]
fn a_store_with_search_keyed_to_the_implicit_rowid_still_finds_its_events_after_a_dump_and_reload()
{
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    store_with_search_keyed_to_the_implicit_rowid(&path);
    drop(SqliteHubStore::open(&path).expect("open migrates"));
    dump_and_reload(&path);

    let store = SqliteHubStore::open(&path).expect("reopen");

    let ids = |query: &str| -> Vec<String> {
        store
            .search_events(query)
            .expect("search")
            .into_iter()
            .map(|event| event.id)
            .collect()
    };
    assert_eq!(ids("arch"), vec!["ev-3".to_string()]);
    assert_eq!(ids("plat"), vec!["ev-4".to_string()]);
}
