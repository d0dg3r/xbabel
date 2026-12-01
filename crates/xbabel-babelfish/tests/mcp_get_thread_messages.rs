//! Seam: MCP get_thread_messages returns a limited page (no secrets).

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_store::{HubConfig, SqliteHubStore};

#[test]
fn get_thread_messages_returns_empty_page_without_secrets() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let result = server
        .call_tool(
            "get_thread_messages",
            &json!({ "conversation_id": "conv-1", "limit": 20 }),
        )
        .expect("get_thread_messages");

    let arr = result.as_array().expect("array");
    assert!(arr.is_empty());
    assert!(!result.to_string().contains("token"));
}
