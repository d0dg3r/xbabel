use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;

use serde_json::json;
use xbabel_core::{AccountId, ContextKind, ProviderKind, SessionHealth, stage_partition_name};
use xbabel_core::{InMemorySecretStore, SecretStore};
use xbabel_teams::session::{
    TeamsSessionState, classify_teams_session_state, install_runtime_graph_token,
    probe_teams_session, read_graph_access_token, teams_session_profile_dir,
};
use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

#[test]
fn probes_msal_hydration_and_encryption_cookie_over_keep_alive_cdp_without_persisting_tokens() {
    assert_eq!(
        classify_teams_session_state("https://teams.cloud.microsoft/v2/"),
        TeamsSessionState::SignedIn
    );
    assert_eq!(
        classify_teams_session_state("https://teams.live.com/v2/"),
        TeamsSessionState::SignedIn
    );
    assert_eq!(
        classify_teams_session_state("https://login.microsoftonline.com/common/oauth2/authorize"),
        TeamsSessionState::SignInRequired
    );

    let ws_listener = TcpListener::bind("127.0.0.1:0").expect("bind mock cdp ws");
    let ws_addr = ws_listener.local_addr().unwrap();

    let http_listener = TcpListener::bind("127.0.0.1:0").expect("bind mock cdp http");
    let http_port = http_listener.local_addr().unwrap().port();

    let http_srv = thread::spawn(move || {
        let (mut stream, _) = http_listener.accept().unwrap();
        let mut buf = [0u8; 512];
        let _ = stream.read(&mut buf);

        let body = json!([
            {
                "id": "teams-page-1",
                "type": "page",
                "title": "Chat | Microsoft Teams",
                "url": "https://teams.cloud.microsoft/",
                "webSocketDebuggerUrl": format!("ws://{ws_addr}/devtools/page/teams-page-1")
            }
        ])
        .to_string();
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
            body.len()
        );
        stream.write_all(hdr.as_bytes()).unwrap();
        stream.write_all(body.as_bytes()).unwrap();
        stream.flush().unwrap();
        thread::sleep(std::time::Duration::from_millis(500));
    });

    let ws_srv = thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = ws_listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            let msg = ws.read().unwrap();
            let req: serde_json::Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
            let id = req["id"].as_u64().unwrap();
            let method = req["method"].as_str().unwrap();

            let reply = if method == "Runtime.evaluate" {
                json!({
                    "id": id,
                    "result": {
                        "result": {
                            "type": "object",
                            "value": {
                                "msalKeys": 6,
                                "tmpAuthKeys": 1,
                                "tsKeys": 4,
                                "localTotal": 14,
                                "sessionTotal": 3
                            }
                        }
                    }
                })
            } else {
                // Cookie values are never returned to callers by probe_teams_session; only presence/count.
                json!({
                    "id": id,
                    "result": {
                        "cookies": [
                            { "name": "msal.cache.encryption", "value": "DO_NOT_PERSIST" },
                            { "name": "ESTSAUTH", "value": "DO_NOT_PERSIST" }
                        ]
                    }
                })
            };
            ws.send(tungstenite::Message::Text(reply.to_string().into()))
                .unwrap();
            let _ = ws.close(None);
        }
    });

    let probe = probe_teams_session(http_port).expect("probe teams session");
    http_srv.join().unwrap();
    ws_srv.join().unwrap();

    assert_eq!(probe.session_state, TeamsSessionState::SignedIn);
    assert_eq!(probe.session_health(), SessionHealth::Connected);
    assert_eq!(probe.storage.msal_keys, 6);
    assert!(probe.has_msal_encryption_cookie);
    assert!(probe.hydrated);
    assert_eq!(probe.cookie_count, 2);
}

#[test]
fn manages_concurrent_org_and_personal_specs_with_distinct_partitions() {
    let profiles_root = PathBuf::from("/tmp/xbabel-teams-test");
    let org_id = AccountId("teams:org:1".into());
    let pers_id = AccountId("teams:personal:2".into());

    let org_spec = TeamsSessionSpec {
        account_id: org_id.clone(),
        context: ContextKind::Work,
        kind: TeamsAccountKind::Org,
        partition_name: stage_partition_name(&org_id, ContextKind::Work),
    };
    let pers_spec = TeamsSessionSpec {
        account_id: pers_id.clone(),
        context: ContextKind::Personal,
        kind: TeamsAccountKind::Personal,
        partition_name: stage_partition_name(&pers_id, ContextKind::Personal),
    };

    assert_eq!(org_spec.provider_kind(), ProviderKind::TeamsOrg);
    assert_eq!(pers_spec.provider_kind(), ProviderKind::TeamsPersonal);
    assert_eq!(org_spec.entry_url(), "https://teams.cloud.microsoft/");
    assert_eq!(pers_spec.entry_url(), "https://teams.live.com/v2/");

    let org_dir = teams_session_profile_dir(&profiles_root, &org_spec);
    let pers_dir = teams_session_profile_dir(&profiles_root, &pers_spec);
    assert_ne!(org_dir, pers_dir);
    assert_eq!(
        org_dir,
        PathBuf::from("/tmp/xbabel-teams-test/stage/teams-org-1")
    );
    assert_eq!(
        pers_dir,
        PathBuf::from("/tmp/xbabel-teams-test/stage/teams-personal-2")
    );
}

#[test]
fn reads_a_graph_token_from_cdp_into_the_secret_store_only() {
    let ws_listener = TcpListener::bind("127.0.0.1:0").expect("bind mock cdp ws");
    let ws_addr = ws_listener.local_addr().unwrap();
    let http_listener = TcpListener::bind("127.0.0.1:0").expect("bind mock cdp http");
    let http_port = http_listener.local_addr().unwrap().port();

    let http_srv = thread::spawn(move || {
        let (mut stream, _) = http_listener.accept().unwrap();
        let mut buf = [0u8; 512];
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
        thread::sleep(std::time::Duration::from_millis(300));
    });

    let ws_srv = thread::spawn(move || {
        let (stream, _) = ws_listener.accept().unwrap();
        let mut ws = tungstenite::accept(stream).unwrap();
        let msg = ws.read().unwrap();
        let req: serde_json::Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
        let id = req["id"].as_u64().unwrap();
        let reply = json!({
            "id": id,
            "result": { "result": { "type": "string", "value": "ey.graph-token-test" } }
        });
        ws.send(tungstenite::Message::Text(reply.to_string().into()))
            .unwrap();
        let _ = ws.close(None);
    });

    let token = read_graph_access_token(http_port)
        .expect("read")
        .expect("token present");
    http_srv.join().unwrap();
    ws_srv.join().unwrap();
    assert_eq!(token, "ey.graph-token-test");

    let account = AccountId("teams:org:1".into());
    let mut secrets = InMemorySecretStore::default();
    install_runtime_graph_token(&mut secrets, &account, &token).expect("store");
    assert_eq!(
        secrets
            .get_secret("outlook:graph:teams:org:1")
            .expect("get")
            .as_deref(),
        Some("ey.graph-token-test")
    );
}
