//! Seam: MCP get_thread_messages returns a limited page (no secrets).

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_core::{AccountId, ContextKind, ConversationKind, ConversationSummary};
use xbabel_store::{HubConfig, HubStore, SqliteHubStore};

#[test]
fn get_thread_messages_returns_empty_page_without_secrets_when_unknown() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let result = server
        .call_tool(
            "get_thread_messages",
            &json!({ "conversation_id": "missing", "limit": 20 }),
        )
        .expect("get_thread_messages");

    let arr = result.as_array().expect("array");
    assert!(arr.is_empty());
    assert!(!result.to_string().contains("token"));
}

#[test]
fn get_thread_messages_returns_latest_line_from_conversation_cache() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "conv-1".into(),
            account_id: AccountId("acc-work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 1,
            latest_line: "Ship on Friday".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("upsert");

    let mut server = McpServer::new(HubConfig::default(), store);
    let result = server
        .call_tool(
            "get_thread_messages",
            &json!({ "conversation_id": "conv-1", "limit": 20 }),
        )
        .expect("get_thread_messages");

    let arr = result.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["body"], "Ship on Friday");
    assert!(!result.to_string().contains("token"));
}

/// A picture without words is a marker in the cache; the tools give a word for it.
#[test]
fn a_latest_message_without_words_is_named_in_words() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "conv-1".into(),
            account_id: AccountId("acc-work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 1,
            latest_line: xbabel_core::LatestContent::Picture.latest_line().into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("upsert");
    let mut server = McpServer::new(HubConfig::default(), store);
    let page = server
        .call_tool(
            "get_thread_messages",
            &json!({ "conversation_id": "conv-1" }),
        )
        .expect("get_thread_messages");
    assert_eq!(page[0]["body"], "Image");
    let list = server
        .call_tool("list_conversations", &json!({ "context_id": "work" }))
        .expect("list_conversations");
    assert_eq!(list[0]["latest_line"], "Image");
}
