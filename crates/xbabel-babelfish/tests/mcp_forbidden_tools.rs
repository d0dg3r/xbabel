//! Seam: MCP tools/call rejects send/call tools (draft-only policy).

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_store::{HubConfig, SqliteHubStore};

#[test]
fn tools_call_rejects_send_text() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let err = server
        .call_tool("send_text", &json!({ "body": "nope" }))
        .expect_err("send_text must be forbidden");

    assert!(
        err.to_string().contains("forbidden"),
        "error should mention forbidden, got: {err}"
    );
}
