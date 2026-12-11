use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::json;
use xbabel_core::{
    AccountId, ChromiumProfileLock, ContextKind, ProviderKind, RecordingProcessSpawner,
    SessionHealth, stage_partition_name,
};
use xbabel_core::{InMemorySecretStore, SecretStore};
use xbabel_teams::session::{
    TeamsLaunchMode, TeamsSessionManager, TeamsSessionState, classify_teams_session_state,
    install_runtime_graph_token, probe_teams_session, read_graph_access_token,
    teams_session_profile_dir,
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

/// Begins a windowless start and takes it. The test side waits for the background part; the
/// manager's take itself never waits.
fn start_and_take(
    manager: &mut TeamsSessionManager,
    spec: &TeamsSessionSpec,
) -> Result<u16, xbabel_core::ProviderError> {
    manager.begin_session_start(spec, TeamsLaunchMode::Headless, spec.entry_url())?;
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        if let Some((_, outcome)) = manager.take_session_starts().into_iter().next() {
            return outcome;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the start never finished"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_browser_that_never_opens_a_page_is_not_a_running_session() {
    let profiles = std::env::temp_dir().join(format!("xbabel-no-page-{}", std::process::id()));
    std::fs::create_dir_all(&profiles).expect("profiles");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test").already_exited();
    let mut manager = TeamsSessionManager::with_runtime(
        profiles.clone(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn),
        Duration::from_millis(0),
    );
    let account = AccountId("teams:personal:4".into());
    let spec = TeamsSessionSpec {
        account_id: account.clone(),
        context: ContextKind::Personal,
        kind: TeamsAccountKind::Personal,
        partition_name: stage_partition_name(&account, ContextKind::Personal),
    };

    let started = start_and_take(&mut manager, &spec);

    assert!(started.is_err());
    assert_eq!(manager.launch_mode(&account), None);
}

#[test]
fn a_browser_that_is_still_starting_stays_a_session_before_the_page_is_ready() {
    let profiles = std::env::temp_dir().join(format!("xbabel-starting-{}", std::process::id()));
    std::fs::create_dir_all(&profiles).expect("profiles");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut manager = TeamsSessionManager::with_runtime(
        profiles,
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn),
        Duration::from_millis(0),
    );
    let account = AccountId("teams:personal:4".into());
    let spec = TeamsSessionSpec {
        account_id: account.clone(),
        context: ContextKind::Personal,
        kind: TeamsAccountKind::Personal,
        partition_name: stage_partition_name(&account, ContextKind::Personal),
    };

    let started = start_and_take(&mut manager, &spec);

    assert!(started.is_ok());
    assert_eq!(
        manager.launch_mode(&account),
        Some(TeamsLaunchMode::Headless)
    );
}

struct KillOnDrop(Option<std::process::Child>);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        if let Some(child) = self.0.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[test]
fn a_leftover_chromium_on_the_profile_is_stopped_before_the_new_session() {
    let profiles = std::env::temp_dir().join(format!("xbabel-orphan-{}", std::process::id()));
    std::fs::create_dir_all(&profiles).expect("profiles");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut manager = TeamsSessionManager::with_runtime(
        profiles,
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn),
        Duration::from_millis(0),
    );
    let account = AccountId("teams:personal:4".into());
    let spec = TeamsSessionSpec {
        account_id: account.clone(),
        context: ContextKind::Personal,
        kind: TeamsAccountKind::Personal,
        partition_name: stage_partition_name(&account, ContextKind::Personal),
    };
    let profile = manager.profile_dir(&spec);
    std::fs::create_dir_all(&profile).expect("profile");
    let leftover = std::process::Command::new("sleep")
        .arg("60")
        .arg(profile.display().to_string())
        .arg("chromium")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("leftover chromium");
    let mut guard = KillOnDrop(Some(leftover));

    let _ = start_and_take(&mut manager, &spec);

    // The start waits until /proc no longer shows the leftover's command line. The kernel
    // drops it while the process is still exiting, a moment before waitpid can reap it,
    // so a single try_wait raced on slow CI runners.
    let child = guard.0.as_mut().expect("child");
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let mut status = child.try_wait().expect("try_wait");
    while status.is_none() && std::time::Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
        status = child.try_wait().expect("try_wait");
    }
    assert!(status.is_some());
}

#[test]
fn teams_session_enables_third_party_cookies_for_msal_silent_renewal() {
    let profiles = std::env::temp_dir().join(format!("xbabel-3pc-prefs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&profiles);
    std::fs::create_dir_all(&profiles).expect("profiles");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut manager = TeamsSessionManager::with_runtime(
        profiles.clone(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn),
        Duration::from_millis(0),
    );
    let account = AccountId("teams:org:4".into());
    let spec = TeamsSessionSpec {
        account_id: account.clone(),
        context: ContextKind::Work,
        kind: TeamsAccountKind::Org,
        partition_name: stage_partition_name(&account, ContextKind::Work),
    };
    let prefs_path = manager.profile_dir(&spec).join("Default/Preferences");
    std::fs::create_dir_all(prefs_path.parent().expect("default dir")).expect("default dir");
    std::fs::write(&prefs_path, r#"{"profile":{"name":"Work"},"custom":1}"#).expect("seed prefs");

    let _ = start_and_take(&mut manager, &spec);

    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&prefs_path).expect("read prefs"))
            .expect("valid json");
    assert_eq!(saved["profile"]["cookie_controls_mode"], 0);
    assert_eq!(saved["profile"]["block_third_party_cookies"], false);
    assert_eq!(saved["profile"]["name"], "Work");
    assert_eq!(saved["custom"], 1);
    let _ = std::fs::remove_dir_all(&profiles);
}
