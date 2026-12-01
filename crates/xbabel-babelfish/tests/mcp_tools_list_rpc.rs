//! Seam: MCP JSON-RPC tools/list returns whitelist tool defs (no send/call).

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_store::{HubConfig, SqliteHubStore};

#[test]
fn tools_list_rpc_returns_whitelist_only() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let response = server
        .handle_rpc(
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/list",
                "params": {}
            }),
        )
        .expect("tools/list ok")
        .expect("response for request with id");

    let tools = response["result"]["tools"]
        .as_array()
        .expect("tools array");
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();

    assert_eq!(names, xbabel_babelfish::mcp::tool_names());
    assert!(names.iter().all(|n| !n.contains("send") && *n != "place_call"));
}
