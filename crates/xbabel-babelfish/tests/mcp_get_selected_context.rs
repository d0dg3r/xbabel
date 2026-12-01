//! Seam: MCP get_selected_context returns the active Context id.

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_store::{HubConfig, SqliteHubStore};

#[test]
fn get_selected_context_defaults_to_work() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let result = server
        .call_tool("get_selected_context", &json!({}))
        .expect("get_selected_context");

    assert_eq!(result["context_id"], "Work");
}
