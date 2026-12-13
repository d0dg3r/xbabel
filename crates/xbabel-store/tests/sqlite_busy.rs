//! A cache write that meets another writer waits instead of failing at once.

use std::time::Duration;
use xbabel_core::UnifiedEvent;
use xbabel_store::{HubStore, SqliteHubStore};

#[test]
fn a_write_waits_for_another_connection_that_holds_the_write_lock() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("hub.sqlite");
    let mut store = SqliteHubStore::open(&path).expect("open store");
    let other = rusqlite::Connection::open(&path).expect("second connection");
    other
        .execute_batch("BEGIN IMMEDIATE;")
        .expect("hold the write lock");
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        other
            .execute_batch("COMMIT;")
            .expect("release the write lock");
    });

    let written = store.upsert_unified_event(&UnifiedEvent {
        id: "busy-1".into(),
        title: "Written after the other writer".into(),
        ..UnifiedEvent::default()
    });

    releaser.join().expect("releaser");
    assert!(written.is_ok(), "{written:?}");
}
