//! Seam: Content-Length MCP framing round-trip on stdio buffers.

use serde_json::{Value, json};
use std::io::Cursor;
use xbabel_babelfish::mcp::{read_message, write_framed};

#[test]
fn content_length_round_trip() {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/list",
        "params": {}
    });
    let mut out = Vec::new();
    write_framed(&mut out, &body).expect("write framed");

    let mut reader = Cursor::new(out);
    let msg = read_message(&mut reader)
        .expect("read ok")
        .expect("message present");
    let parsed: Value = serde_json::from_str(&msg).expect("json");
    assert_eq!(parsed, body);
}
