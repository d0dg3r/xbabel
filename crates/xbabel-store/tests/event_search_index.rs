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
