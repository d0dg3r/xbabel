//! Seam: MCP list_contexts returns Hub Contexts without secrets.

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_store::{HubConfig, SqliteHubStore};

#[test]
fn list_contexts_returns_work_and_personal_without_secrets() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let result = server
        .call_tool("list_contexts", &json!({}))
        .expect("list_contexts");

    let arr = result.as_array().expect("array");
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["id"], "Work");
    assert_eq!(arr[1]["id"], "Personal");
    let dumped = result.to_string();
    assert!(!dumped.contains("token"));
    assert!(!dumped.contains("secret"));
    assert!(!dumped.contains("password"));
}
