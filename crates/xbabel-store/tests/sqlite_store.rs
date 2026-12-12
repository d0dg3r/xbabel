use xbabel_core::{
    AccountId, ContextKind, ConversationKind, ConversationSummary, MeetingLink, MeetingPlatform,
    UnifiedEvent,
};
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

#[test]
fn cache_boot_returns_direct_participant_email() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let direct = ConversationSummary {
        id: "chat-ada".into(),
        account_id: AccountId("work-teams".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 1,
        latest_line: "Ship the hub".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@example.com".into()),
        direct_participant_id: None,
    };

    {
        let mut store = SqliteHubStore::open(&path).expect("open store");
        store.upsert_conversation(&direct).expect("upsert direct");
    }

    let store = SqliteHubStore::open(&path).expect("boot cache");
    let listed = store.list_conversations().expect("list conversations");
    assert_eq!(listed, vec![direct]);
}

#[test]
fn cache_boot_leaves_direct_participant_email_empty_without_the_column() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let conn = rusqlite::Connection::open(&path).expect("seed legacy db");
        conn.execute_batch(
            "
            CREATE TABLE conversations (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                context TEXT NOT NULL,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                unread_count INTEGER NOT NULL,
                latest_line TEXT NOT NULL,
                presence TEXT
            );
            INSERT INTO conversations (
                id, account_id, context, kind, title, unread_count, latest_line, presence
            ) VALUES (
                'chat-ada', 'work-teams', 'work', 'direct', 'Ada', 1, 'Ship the hub', NULL
            );
            ",
        )
        .expect("insert legacy conversation");
    }

    let store = SqliteHubStore::open(&path).expect("boot legacy cache");
    let listed = store.list_conversations().expect("list conversations");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "chat-ada");
    assert_eq!(listed[0].direct_participant_email, None);
}

#[test]
fn cache_keeps_a_meeting_chat() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");
    let meeting = ConversationSummary {
        id: "19:meet@thread.v2".into(),
        account_id: AccountId("teams-org".into()),
        context: ContextKind::Work,
        kind: ConversationKind::MeetingChat,
        title: "Sprint".into(),
        unread_count: 1,
        latest_line: "notes".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };

    store
        .upsert_conversation(&meeting)
        .expect("upsert meeting chat");
    let listed = store.list_conversations().expect("list conversations");
    assert_eq!(listed, vec![meeting]);
}

#[test]
fn cache_boot_leaves_group_participant_email_empty() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let group = ConversationSummary {
        id: "chat-family".into(),
        account_id: AccountId("work-teams".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Family".into(),
        unread_count: 0,
        latest_line: "Dinner?".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };

    {
        let mut store = SqliteHubStore::open(&path).expect("open store");
        store.upsert_conversation(&group).expect("upsert group");
    }

    let store = SqliteHubStore::open(&path).expect("boot cache");
    let listed = store.list_conversations().expect("list conversations");
    assert_eq!(listed, vec![group]);
}

#[test]
fn forget_calendar_sources_drops_account_when_its_source_leaves_a_merged_event() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");
    let work = AccountId("work-teams".into());
    let personal = AccountId("personal-google".into());
    let merged = UnifiedEvent {
        id: "ev-merged".into(),
        ical_uid: Some("uid-merged".into()),
        title: "Shared Sync".into(),
        start_epoch_secs: 1_700_001_000,
        end_epoch_secs: 1_700_004_600,
        source_accounts: vec![work.clone(), personal.clone()],
        source_ids: vec!["cal-work".into(), "cal-personal".into()],
        meeting_links: vec![],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&merged).expect("upsert merged");

    store
        .forget_calendar_sources(
            &["cal-work".into()],
            &[("cal-personal".into(), personal.clone())],
        )
        .expect("forget work source");

    let events = store
        .list_events_in_range(1_700_000_000, 1_700_100_000)
        .expect("query");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].source_ids, vec!["cal-personal".to_string()]);
    assert_eq!(events[0].source_accounts, vec![personal]);
}

#[test]
fn cache_keeps_the_same_conversation_id_for_two_accounts() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");
    let shared = |account: &str, context, title: &str| ConversationSummary {
        id: "48:notes".into(),
        account_id: AccountId(account.into()),
        context,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    store
        .upsert_conversation(&shared("teams:org:1", ContextKind::Work, "Arbeit"))
        .expect("org");
    store
        .upsert_conversation(&shared("teams:personal:1", ContextKind::Personal, "Privat"))
        .expect("personal");

    let listed = store.list_conversations().expect("list conversations");
    assert_eq!(listed.len(), 2);
}

#[test]
fn cache_from_before_account_keys_takes_the_same_id_for_a_second_account() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let conn = rusqlite::Connection::open(&path).expect("seed legacy db");
        conn.execute_batch(
            "
            CREATE TABLE conversations (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                context TEXT NOT NULL,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                unread_count INTEGER NOT NULL,
                latest_line TEXT NOT NULL,
                presence TEXT,
                direct_participant_email TEXT
            );
            INSERT INTO conversations VALUES (
                '48:notes', 'teams:org:1', 'work', 'direct', 'Arbeit', 0, '', NULL, NULL
            );
            ",
        )
        .expect("insert legacy conversation");
    }

    let mut store = SqliteHubStore::open(&path).expect("boot legacy cache");
    store
        .upsert_conversation(&ConversationSummary {
            id: "48:notes".into(),
            account_id: AccountId("teams:personal:1".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Privat".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("personal");

    assert_eq!(store.list_conversations().expect("list").len(), 2);
}

#[test]
fn a_stored_event_keeps_its_organizer_and_attendee_addresses() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");
    let invited = UnifiedEvent {
        id: "ev-inv".into(),
        title: "Planung".into(),
        start_epoch_secs: 1_797_325_200,
        end_epoch_secs: 1_797_327_000,
        organizer_address: Some("organizer@example.com".into()),
        attendee_addresses: vec!["owner@example.com".into(), "bob@example.com".into()],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&invited).expect("upsert");

    let stored = store
        .list_events_in_range(1_797_000_000, 1_798_000_000)
        .expect("list events");
    assert_eq!(
        (
            stored[0].organizer_address.as_deref(),
            stored[0].attendee_addresses.clone()
        ),
        (
            Some("organizer@example.com"),
            vec![
                "owner@example.com".to_string(),
                "bob@example.com".to_string()
            ]
        )
    );
}
