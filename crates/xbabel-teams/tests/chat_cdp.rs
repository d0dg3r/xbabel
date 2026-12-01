use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use serde_json::json;
use xbabel_core::{AccountId, CallState, ContextKind, ConversationKind, PresenceStatus};
use xbabel_teams::chats::{
    drive_teams_call, mark_teams_read, read_latest_messages, read_teams_chat_list,
    read_teams_presence, send_teams_text,
};

fn serve_evaluations(
    values: Vec<serde_json::Value>,
    seen: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
) -> u16 {
    let ws_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let ws_addr = ws_listener.local_addr().unwrap();
    let http_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let http_port = http_listener.local_addr().unwrap().port();
    let count = values.len();

    thread::spawn(move || {
        for _ in 0..count {
            let (mut stream, _) = http_listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let body = json!([{
                "id": "teams-page-1",
                "type": "page",
                "title": "Chat | Microsoft Teams",
                "url": "https://teams.cloud.microsoft/",
                "webSocketDebuggerUrl": format!("ws://{ws_addr}/devtools/page/teams-page-1")
            }])
            .to_string();
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
                body.len()
            );
            stream.write_all(hdr.as_bytes()).unwrap();
            stream.write_all(body.as_bytes()).unwrap();
        }
    });

    thread::spawn(move || {
        for value in values {
            let (stream, _) = ws_listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            let msg = ws.read().unwrap();
            let req: serde_json::Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
            if let Some(expression) = req["params"]["expression"].as_str() {
                seen.lock().expect("seen").push(expression.to_string());
            }
            let id = req["id"].as_u64().unwrap();
            let reply = json!({
                "id": id,
                "result": { "result": { "type": "object", "value": value } }
            });
            ws.send(tungstenite::Message::Text(reply.to_string().into()))
                .unwrap();
            let _ = ws.close(None);
        }
    });

    http_port
}

#[test]
fn reads_chat_list_presence_thread_and_call_controls_over_loopback_cdp() {
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let port = serve_evaluations(
        vec![
            json!({
                "conversations": [
                    {"id": "ada", "kind": "direct", "title": "Ada", "unread": 2, "latest_line": "hi", "presence": "busy"},
                    {"id": "chan", "kind": "channel", "title": "General", "unread": 4, "latest_line": "no"}
                ]
            }),
            json!("available"),
            json!([{"id": "m1", "body": "latest page"}]),
            json!({"ok": true}),
            json!({"ok": true}),
            json!({"state": "dialing"}),
            json!({"state": "connected"}),
            json!({"state": "ended"}),
            json!({"state": "connected"}),
            json!({"state": "ended"}),
        ],
        std::sync::Arc::clone(&seen),
    );

    let account = AccountId("teams:org:1".into());
    let chats = read_teams_chat_list(port, &account, ContextKind::Work).expect("list");
    assert_eq!(chats.len(), 1);
    assert_eq!(chats[0].title, "Ada");
    assert_eq!(chats[0].kind, ConversationKind::Direct);
    assert_eq!(chats[0].presence, Some(PresenceStatus::Busy));
    assert_eq!(
        read_teams_presence(port).expect("presence"),
        PresenceStatus::Available
    );
    let lines = read_latest_messages(port, "ada").expect("messages");
    assert_eq!(lines[0].body, "latest page");
    send_teams_text(port, "ada", "hello").expect("send");
    mark_teams_read(port, "ada").expect("read");
    assert_eq!(
        drive_teams_call(port, "place", Some("ada")).expect("place"),
        CallState::Dialing
    );
    assert_eq!(
        drive_teams_call(port, "answer", None).expect("answer"),
        CallState::Connected
    );
    assert_eq!(
        drive_teams_call(port, "reject", None).expect("reject"),
        CallState::Ended
    );
    assert_eq!(
        drive_teams_call(port, "mute", None).expect("mute"),
        CallState::Connected
    );
    assert_eq!(
        drive_teams_call(port, "hangup", None).expect("hangup"),
        CallState::Ended
    );
    let expressions = seen.lock().expect("seen").clone();
    assert!(
        expressions
            .iter()
            .any(|expr| expr.contains("window.xbabel.call(\"place\",\"ada\")"))
    );
    assert!(expressions.iter().any(|expr| expr.contains("\"reject\"")));
    assert!(expressions.iter().any(|expr| expr.contains("\"mute\"")));
    assert!(expressions.iter().any(|expr| expr.contains("\"hangup\"")));
}
