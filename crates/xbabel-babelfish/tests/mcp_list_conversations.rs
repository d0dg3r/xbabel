//! Seam: MCP list_conversations returns cached Conversation summaries (no secrets).

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_core::{AccountId, ContextKind, ConversationKind, ConversationSummary, PresenceStatus};
use xbabel_store::{HubConfig, HubStore, SqliteHubStore};

#[test]
fn list_conversations_filters_by_context_without_secrets() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "conv-work".into(),
            account_id: AccountId("acc-work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::Available),
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("upsert work");
    store
        .upsert_conversation(&ConversationSummary {
            id: "conv-personal".into(),
            account_id: AccountId("acc-personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Bob".into(),
            unread_count: 0,
            latest_line: "yo".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("upsert personal");

    let mut server = McpServer::new(HubConfig::default(), store);
    let result = server
        .call_tool("list_conversations", &json!({ "context_id": "Work" }))
        .expect("list_conversations");

    let arr = result.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "conv-work");
    assert_eq!(arr[0]["title"], "Ada");
    assert_eq!(arr[0]["context_id"], "Work");
    let dumped = result.to_string();
    assert!(!dumped.contains("token"));
    assert!(!dumped.contains("secret"));
}
