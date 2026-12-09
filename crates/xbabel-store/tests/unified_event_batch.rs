//! A batch upsert writes all **UnifiedEvent**s of one calendar sync in one transaction.

use xbabel_core::{AccountId, UnifiedEvent};
use xbabel_store::{HubStore, SqliteHubStore};

fn event(id: &str, start_epoch_secs: i64) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: format!("Standup {id}"),
        start_epoch_secs,
        end_epoch_secs: start_epoch_secs + 1_800,
        source_accounts: vec![AccountId("work-google".into())],
        source_ids: vec!["google-primary".into()],
        ..UnifiedEvent::default()
    }
}

#[test]
fn batch_upsert_stores_every_unified_event() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let first = event("ev-1", 1_765_000_000);
    let second = event("ev-2", 1_765_003_600);

    store
        .upsert_unified_events(&[first.clone(), second.clone()])
        .expect("batch upsert");

    let stored = store
        .list_events_in_range(1_764_000_000, 1_766_000_000)
        .expect("list events");
    assert_eq!(stored, vec![first, second]);
}

#[test]
fn batch_upsert_that_fails_part_way_stores_none_of_its_events() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let mut store = SqliteHubStore::open(&path).expect("open store");
    rusqlite::Connection::open(&path)
        .expect("second connection")
        .execute_batch(
            "CREATE TRIGGER refuse_ev_2 BEFORE INSERT ON unified_events
             WHEN NEW.id = 'ev-2' BEGIN SELECT RAISE(ABORT, 'disk refused ev-2'); END;",
        )
        .expect("install refusing trigger");

    let result =
        store.upsert_unified_events(&[event("ev-1", 1_765_000_000), event("ev-2", 1_765_003_600)]);

    assert!(result.is_err());
    let stored = store
        .list_events_in_range(1_764_000_000, 1_766_000_000)
        .expect("list events");
    assert_eq!(stored, Vec::<UnifiedEvent>::new());
}
