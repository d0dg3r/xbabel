use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::json;
use xbabel_core::{AccountId, ContextKind, MeetingPlatform};
use xbabel_stage::cdp::{cdp_navigate, cdp_toggle_mute, query_page_targets};
use xbabel_stage::chromium::{
    effective_stage_route, stage_partition_name, stage_profile_dir,
};
use xbabel_stage::StageRoute;

#[test]
fn reads_cdp_targets_on_keep_alive_socket_without_waiting_for_eof() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock cdp http");
    let port = listener.local_addr().unwrap().port();

    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 512];
        let _ = stream.read(&mut buf);

        let body = json!([
            {
                "id": "page-1",
                "type": "page",
                "title": "Teams Meeting",
                "url": "https://teams.microsoft.com/l/meetup-join/abc",
                "webSocketDebuggerUrl": format!("ws://127.0.0.1:{port}/devtools/page/page-1")
            },
            {
                "id": "worker-1",
                "type": "service_worker",
                "title": "sw.js",
                "url": "https://teams.microsoft.com/sw.js",
                "webSocketDebuggerUrl": format!("ws://127.0.0.1:{port}/devtools/worker/worker-1")
            }
        ])
        .to_string();

        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).unwrap();
        stream.write_all(body.as_bytes()).unwrap();
        stream.flush().unwrap();

        // Simulate Chrome DevTools holding the keep-alive TCP socket open after sending body.
        thread::sleep(std::time::Duration::from_millis(600));
    });

    let targets = query_page_targets(port).expect("should read Content-Length body before EOF");
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].id, "page-1");
    assert_eq!(targets[0].target_type, "page");

    server.join().unwrap();
}

#[test]
fn sends_cdp_navigate_and_toggle_mute_over_websocket() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock ws");
    let addr = listener.local_addr().unwrap();
    let seen_methods = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen_clone = Arc::clone(&seen_methods);

    let server = thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().expect("accept ws");
            let mut ws = tungstenite::accept(stream).expect("ws handshake");
            let msg = ws.read().expect("read cdp cmd");
            let val: serde_json::Value =
                serde_json::from_str(msg.to_text().unwrap()).expect("valid json");
            let id = val["id"].as_u64().unwrap();
            let method = val["method"].as_str().unwrap().to_string();
            seen_clone.lock().unwrap().push(method.clone());

            let reply = if method == "Runtime.evaluate" {
                json!({
                    "id": id,
                    "result": {
                        "result": {
                            "type": "string",
                            "value": "clicked:Micro"
                        }
                    }
                })
            } else {
                json!({
                    "id": id,
                    "result": { "frameId": "main" }
                })
            };
            ws.send(tungstenite::Message::Text(reply.to_string().into()))
                .unwrap();
            let _ = ws.close(None);
        }
    });

    let ws_url = format!("ws://{addr}/devtools/page/1");
    cdp_navigate(&ws_url, "https://meet.jit.si/xbabel-room").expect("navigate");
    let mute_status = cdp_toggle_mute(&ws_url).expect("toggle mute");

    server.join().unwrap();
    assert_eq!(mute_status, "clicked:Micro");
    let methods = seen_methods.lock().unwrap();
    assert_eq!(
        methods.as_slice(),
        &["Page.navigate".to_string(), "Runtime.evaluate".to_string()]
    );
}

#[test]
fn resolves_stage_profile_partition_per_context_and_teams_account() {
    let base = PathBuf::from("/tmp/xbabel-profiles");
    let org_account = AccountId("teams:org:contoso".to_string());
    let personal_account = AccountId("teams:personal:joe".to_string());
    let cal_account = AccountId("icloud:privat".to_string());

    assert_eq!(
        stage_partition_name(&org_account, ContextKind::Work),
        "teams-org-contoso"
    );
    assert_eq!(
        stage_partition_name(&personal_account, ContextKind::Personal),
        "teams-personal-joe"
    );
    assert_eq!(
        stage_partition_name(&cal_account, ContextKind::Work),
        "work"
    );
    assert_eq!(
        stage_partition_name(&cal_account, ContextKind::Personal),
        "personal"
    );

    assert_eq!(
        stage_profile_dir(&base, &org_account, ContextKind::Work),
        PathBuf::from("/tmp/xbabel-profiles/stage/teams-org-contoso")
    );
    assert_eq!(
        stage_profile_dir(&base, &cal_account, ContextKind::Personal),
        PathBuf::from("/tmp/xbabel-profiles/stage/personal")
    );

    assert_eq!(
        effective_stage_route(MeetingPlatform::Teams),
        StageRoute::EmbeddedChromium
    );
    assert_eq!(
        effective_stage_route(MeetingPlatform::Sip),
        StageRoute::NativeCall
    );
    assert_eq!(
        effective_stage_route(MeetingPlatform::Jitsi),
        StageRoute::EmbeddedChromium
    );
}
