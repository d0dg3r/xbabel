//! Seam: serve_stdio answers tools/list over Content-Length framing (no GPUI).

use serde_json::{Value, json};
use std::io::Cursor;
use xbabel_babelfish::mcp::{read_message, serve_stdio, write_framed};
use xbabel_store::{HubConfig, SqliteHubStore};

#[test]
fn serve_stdio_answers_tools_list() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let request = json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "tools/list",
        "params": {}
    });
    let mut stdin = Vec::new();
    write_framed(&mut stdin, &request).expect("frame request");

    let mut reader = Cursor::new(stdin);
    let mut stdout = Vec::new();
    serve_stdio(
        HubConfig::default(),
        store,
        xbabel_core::ContextKind::Work,
        &mut reader,
        &mut stdout,
    )
    .expect("serve");

    let mut out = Cursor::new(stdout);
    let response_text = read_message(&mut out)
        .expect("read response")
        .expect("response present");
    let response: Value = serde_json::from_str(&response_text).expect("json");
    let names: Vec<&str> = response["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(names, xbabel_babelfish::mcp::tool_names());
    assert!(names.iter().all(|n| !n.contains("send")));
}
