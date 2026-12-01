use serde_json::json;
use xbabel_plugin::{decode_response, encode_request};

#[test]
fn encode_request_writes_single_ndjson_line_with_id_method_params() {
    let line = encode_request(7, "session.health", json!({}));
    assert!(line.ends_with('\n'), "NDJSON needs a trailing newline");
    let value: serde_json::Value = serde_json::from_str(line.trim_end()).expect("json");
    assert_eq!(value["jsonrpc"], "2.0");
    assert_eq!(value["id"], 7);
    assert_eq!(value["method"], "session.health");
    assert_eq!(value["params"], json!({}));
}

#[test]
fn decode_response_returns_result_for_matching_id() {
    let line = r#"{"jsonrpc":"2.0","id":3,"result":{"status":"connected"}}"#;
    let value = decode_response(line, 3).expect("ok");
    assert_eq!(value, json!({ "status": "connected" }));
}

#[test]
fn decode_response_maps_rpc_error_to_provider_error() {
    let line = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"boom"}}"#;
    let err = decode_response(line, 1).expect_err("rpc error");
    assert_eq!(err.message, "boom");
}

#[test]
fn stdio_transport_call_round_trips_over_duplex() {
    use std::io::{BufRead, BufReader, Write, pipe};
    use std::thread;
    use xbabel_plugin::{PluginTransport, StdioPluginTransport};

    let (client_read, mut server_write) = pipe().expect("pipe");
    let (mut server_read, client_write) = pipe().expect("pipe");

    thread::spawn(move || {
        let mut line = String::new();
        BufReader::new(&mut server_read)
            .read_line(&mut line)
            .expect("read req");
        let req: serde_json::Value = serde_json::from_str(line.trim()).expect("req json");
        let id = req["id"].as_u64().expect("id");
        assert_eq!(req["method"], "session.health");
        let resp = json!({ "jsonrpc": "2.0", "id": id, "result": { "status": "connected" } });
        writeln!(server_write, "{resp}").expect("write resp");
    });

    let mut transport = StdioPluginTransport::new(client_read, client_write);
    let value = transport
        .call("session.health", json!({}))
        .expect("call");
    assert_eq!(value, json!({ "status": "connected" }));
}

#[test]
fn spawn_stdio_transport_round_trips_with_echo_plugin() {
    use xbabel_plugin::{PluginTransport, spawn_stdio_transport};

    // Tiny JSON-RPC echo: one request line → result { "echo": method }.
    let script = r#"
import json, sys
line = sys.stdin.readline()
req = json.loads(line)
sys.stdout.write(json.dumps({"jsonrpc":"2.0","id":req["id"],"result":{"echo":req["method"]}})+"\n")
sys.stdout.flush()
"#;
    let mut transport = spawn_stdio_transport(
        "python3",
        &["-c".to_string(), script.to_string()],
    )
    .expect("spawn");
    let value = transport
        .call("chat.list_conversations", json!({}))
        .expect("call");
    assert_eq!(value, json!({ "echo": "chat.list_conversations" }));
}
