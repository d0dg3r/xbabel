//! Rows an older version cached with a latest line this version no longer writes.

use xbabel_core::{AccountId, ContextKind, ConversationKind, ConversationSummary, LatestContent};
use xbabel_store::{HubStore, SqliteHubStore};

fn row(id: &str, latest_line: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: id.into(),
        unread_count: 0,
        latest_line: latest_line.into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

#[test]
fn old_file_markers_and_raw_attachment_marks_are_gone_after_opening() {
    let dir = std::env::temp_dir().join(format!("xbabel-latest-line-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("hub.sqlite");
    let mut store = SqliteHubStore::open(&path).expect("open");
    for (id, line) in [
        ("a-file", "slack:file"),
        ("b-mark", "see you<attachment id=\"17\"></attachment>"),
        ("c-words", "if a <b> c"),
    ] {
        store.upsert_conversation(&row(id, line)).expect("upsert");
    }
    drop(store);

    let store = SqliteHubStore::open(&path).expect("open again");
    let mut rows = store.list_conversations().expect("list");
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    let lines: Vec<_> = rows.iter().map(|row| row.latest_line.as_str()).collect();
    // The words beside a mark come back with the next list or archive walk.
    assert_eq!(lines, [LatestContent::File.latest_line(), "", "if a <b> c"]);
    drop(store);
    let _ = std::fs::remove_dir_all(dir);
}
