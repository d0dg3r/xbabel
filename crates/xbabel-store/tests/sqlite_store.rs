use xbabel_core::{AccountId, MeetingLink, MeetingPlatform, UnifiedEvent};
use xbabel_store::{HubStore, SqliteHubStore};

#[test]
fn persists_and_queries_unified_events_by_time_range() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");

    let in_range = UnifiedEvent {
        id: "ev-1".into(),
        ical_uid: Some("uid-1@example.com".into()),
        title: "Architecture Sync".into(),
        start_epoch_secs: 1_700_001_000,
        end_epoch_secs: 1_700_004_600,
        source_accounts: vec![
            AccountId("work-teams".into()),
            AccountId("work-google".into()),
        ],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/xbabel-arch".into(),
        }],
        ..UnifiedEvent::default()
    };
    let out_of_range = UnifiedEvent {
        id: "ev-2".into(),
        ical_uid: None,
        title: "Later Quarterly".into(),
        start_epoch_secs: 1_700_500_000,
        end_epoch_secs: 1_700_503_600,
        source_accounts: vec![AccountId("personal-icloud".into())],
        meeting_links: vec![],
        ..UnifiedEvent::default()
    };

    store.upsert_unified_event(&in_range).expect("upsert ev-1");
    store
        .upsert_unified_event(&out_of_range)
        .expect("upsert ev-2");

    let events = store
        .list_events_in_range(1_700_000_000, 1_700_100_000)
        .expect("query range");

    assert_eq!(events, vec![in_range]);
}

#[test]
fn searches_events_with_fts_and_updates_on_upsert() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");

    let mut arch = UnifiedEvent {
        id: "ev-arch".into(),
        ical_uid: Some("uid-arch".into()),
        title: "Architecture Sync".into(),
        start_epoch_secs: 1_700_001_000,
        end_epoch_secs: 1_700_004_600,
        source_accounts: vec![AccountId("work-teams".into())],
        meeting_links: vec![],
        ..UnifiedEvent::default()
    };
    let dentist = UnifiedEvent {
        id: "ev-dentist".into(),
        ical_uid: None,
        title: "Dentist Appointment".into(),
        start_epoch_secs: 1_700_010_000,
        end_epoch_secs: 1_700_013_600,
        source_accounts: vec![AccountId("personal-icloud".into())],
        meeting_links: vec![],
        ..UnifiedEvent::default()
    };

    store.upsert_unified_event(&arch).expect("upsert arch");
    store
        .upsert_unified_event(&dentist)
        .expect("upsert dentist");

    let arch_hits = store.search_events("arch").expect("search arch");
    assert_eq!(arch_hits, vec![arch.clone()]);

    arch.title = "Platform Review".into();
    store
        .upsert_unified_event(&arch)
        .expect("re-upsert updated title");

    assert!(
        store
            .search_events("arch")
            .expect("stale title gone")
            .is_empty()
    );
    assert_eq!(
        store.search_events("plat").expect("search updated title"),
        vec![arch]
    );
}
