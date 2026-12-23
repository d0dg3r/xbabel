//! Slack **Account** reauth in **Settings**: classic user token, identity from `auth.test`.

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

struct SlackReauthFixture {
    base: String,
    last_authorization: Arc<Mutex<String>>,
    list_requests: Arc<Mutex<u32>>,
}

fn serve_slack_reauth_fixture() -> SlackReauthFixture {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let last_authorization = Arc::new(Mutex::new(String::new()));
    let list_requests = Arc::new(Mutex::new(0));
    let auth_slot = Arc::clone(&last_authorization);
    let list_slot = Arc::clone(&list_requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            if let Some(line) = request
                .lines()
                .find(|line| line.to_ascii_lowercase().starts_with("authorization:"))
            {
                *auth_slot.lock().expect("auth") = line.to_string();
            }
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Reauth Team","team_id":"T0REAUTH","user_id":"U0REAUTH"}"#
                    .to_string()
            } else if request.contains("/users.conversations")
                || request.contains("/conversations.list")
            {
                *list_slot.lock().expect("list") += 1;
                r#"{"ok":true,"channels":[]}"#.to_string()
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[]}"#.to_string()
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#.to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    SlackReauthFixture {
        base: format!("http://127.0.0.1:{port}"),
        last_authorization,
        list_requests,
    }
}

fn finish_slack_reauthentication(hub: &mut HubController) -> Result<(), xbabel_store::StoreError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some(result) = hub.take_slack_reauthentication() {
            return result;
        }
        if std::time::Instant::now() > deadline {
            panic!("Slack reauth did not finish");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn slack_reauth_with_classic_user_token_replaces_secret_identity_and_provider() {
    use xbabel_slack::slack_secret_key;
    use xbabel_store::{InMemorySecretStore, load_config};

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let fixture = serve_slack_reauth_fixture();
    hub.set_slack_api_base(&fixture.base);
    let slack_id = hub
        .add_slack_account(
            "Homelab Slack",
            "T0OLDTEAM",
            "Old Team",
            "U0OLDUSER",
            "xoxp-previous-user-token",
            ContextKind::Work,
        )
        .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    hub.commit_settings_account_reauthentication(&account_id, "xoxp-fresh-user-token")
        .expect("reauth");
    finish_slack_reauthentication(&mut hub).expect("reauth apply");

    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-fresh-user-token")
    );
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.slack_accounts[0].team_id, "T0REAUTH");
    assert_eq!(reloaded.slack_accounts[0].team_name, "Reauth Team");
    assert_eq!(reloaded.slack_accounts[0].user_id, "U0REAUTH");
    assert!(
        hub.has_chat_provider(&account_id),
        "attach_chat_provider must attach a fresh live Slack Provider"
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while *fixture.list_requests.lock().expect("list") == 0 && std::time::Instant::now() < deadline
    {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        *fixture.list_requests.lock().expect("list") > 0,
        "reauth must start background list refresh"
    );
    let authorization = fixture.last_authorization.lock().expect("auth").clone();
    assert!(
        authorization.contains("xoxp-fresh-user-token"),
        "previous in-memory token must not stay attached: {authorization}"
    );
    assert!(!authorization.contains("xoxp-previous-user-token"));
}

#[test]
fn slack_reauth_with_xapp_token_keeps_previous_secret_and_shows_token_type_sentence() {
    use xbabel_slack::slack_secret_key;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let fixture = serve_slack_reauth_fixture();
    hub.set_slack_api_base(&fixture.base);
    let slack_id = hub
        .add_slack_account(
            "Homelab Slack",
            "T0OLDTEAM",
            "Old Team",
            "U0OLDUSER",
            "xoxp-previous-user-token",
            ContextKind::Work,
        )
        .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    let err = hub
        .commit_settings_account_reauthentication(&account_id, "xapp-level-token")
        .expect_err("app-level token must be refused");

    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-previous-user-token")
    );
    assert!(hub.has_chat_provider(&account_id));
    assert_eq!(
        hub.settings_shown_message(&err.to_string()),
        "Slack braucht ein klassisches Benutzer-Token."
    );
}

#[test]
fn slack_reauth_with_xoxb_token_keeps_previous_secret_and_shows_token_type_sentence() {
    use xbabel_slack::slack_secret_key;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let fixture = serve_slack_reauth_fixture();
    hub.set_slack_api_base(&fixture.base);
    let slack_id = hub
        .add_slack_account(
            "Homelab Slack",
            "T0OLDTEAM",
            "Old Team",
            "U0OLDUSER",
            "xoxp-previous-user-token",
            ContextKind::Work,
        )
        .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    let err = hub
        .commit_settings_account_reauthentication(&account_id, "xoxb-bot-token")
        .expect_err("bot token must be refused");

    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-previous-user-token")
    );
    assert!(hub.has_chat_provider(&account_id));
    assert_eq!(
        hub.settings_shown_message(&err.to_string()),
        "Slack braucht ein klassisches Benutzer-Token."
    );
}

#[test]
fn slack_reauth_with_xoxe_token_keeps_previous_secret_and_shows_token_type_sentence() {
    use xbabel_slack::slack_secret_key;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let fixture = serve_slack_reauth_fixture();
    hub.set_slack_api_base(&fixture.base);
    let slack_id = hub
        .add_slack_account(
            "Homelab Slack",
            "T0OLDTEAM",
            "Old Team",
            "U0OLDUSER",
            "xoxp-previous-user-token",
            ContextKind::Work,
        )
        .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    let err = hub
        .commit_settings_account_reauthentication(&account_id, "xoxe.xoxp-rotated-token")
        .expect_err("rotated token must be refused");

    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-previous-user-token")
    );
    assert!(hub.has_chat_provider(&account_id));
    assert_eq!(
        hub.settings_shown_message(&err.to_string()),
        "Slack braucht ein klassisches Benutzer-Token."
    );
}

#[test]
fn slack_reauth_missing_scope_shows_the_catalog_sentence() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use xbabel_store::InMemorySecretStore;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let payload = r#"{"ok":false,"error":"missing_scope"}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_slack_api_base(&format!("http://127.0.0.1:{port}"));
    hub.add_slack_account(
        "Homelab Slack",
        "T0OLDTEAM",
        "Old Team",
        "U0OLDUSER",
        "xoxp-previous-user-token",
        ContextKind::Work,
    )
    .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    hub.commit_settings_account_reauthentication(&account_id, "xoxp-fresh-user-token")
        .expect("reauth begin");
    let err =
        finish_slack_reauthentication(&mut hub).expect_err("missing_scope must refuse reauth");
    let shown = hub.settings_shown_message(&err.to_string());
    assert_eq!(
        shown,
        "Slack fehlen Berechtigungen. Ergänze die Benutzerrechte und melde dich neu an."
    );
    assert!(!shown.contains("missing_scope"));
    assert!(!shown.contains("auth.test failed"));
}

#[test]
fn slack_reauth_commit_returns_before_auth_test_finishes() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};
    use xbabel_slack::slack_secret_key;
    use xbabel_store::InMemorySecretStore;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            if request.contains("/auth.test") {
                thread::sleep(Duration::from_millis(1500));
            }
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Reauth Team","team_id":"T0REAUTH","user_id":"U0REAUTH"}"#
            } else if request.contains("/users.conversations")
                || request.contains("/conversations.list")
            {
                r#"{"ok":true,"channels":[]}"#
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[]}"#
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_slack_api_base(&format!("http://127.0.0.1:{port}"));
    let slack_id = hub
        .add_slack_account(
            "Homelab Slack",
            "T0OLDTEAM",
            "Old Team",
            "U0OLDUSER",
            "xoxp-previous-user-token",
            ContextKind::Work,
        )
        .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    let started = Instant::now();
    hub.commit_settings_account_reauthentication(&account_id, "xoxp-fresh-user-token")
        .expect("reauth begin");
    assert!(
        started.elapsed() < Duration::from_millis(800),
        "Settings reauth must not wait on auth.test"
    );
    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-previous-user-token")
    );
}

#[test]
fn slack_reauth_list_refresh_uses_the_hub_tick_hour_for_quiet_hours() {
    use xbabel_store::InMemorySecretStore;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let list_requests = Arc::new(Mutex::new(0u32));
    let list_slot = Arc::clone(&list_requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Reauth Team","team_id":"T0REAUTH","user_id":"U0REAUTH"}"#
            } else if request.contains("/users.conversations") {
                *list_slot.lock().expect("list") += 1;
                r#"{"ok":true,"channels":[{"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000}],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[{"id":"UADA","profile":{"display_name":"Ada"}}],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/conversations.info") {
                r#"{"ok":true,"channel":{"id":"D1","unread_count_display":2,"latest":{"ts":"1700000002.000100","text":"hi","user":"UADA"}}}"#
            } else if request.contains("/conversations.history") {
                r#"{"ok":true,"messages":[{"ts":"1700000002.000100","user":"UADA","text":"hi"}]}"#
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let mut config = HubConfig::default();
    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 11;
    config.work_quiet_hours.active_end_hour = 13;
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        config,
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_slack_api_base(&format!("http://127.0.0.1:{port}"));
    let _ = hub
        .add_slack_account(
            "Homelab Slack",
            "T0OLDTEAM",
            "Old Team",
            "U0OLDUSER",
            "xoxp-previous-user-token",
            ContextKind::Work,
        )
        .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();
    hub.refresh_stream(5);
    let _ = hub.take_message_alerts();

    hub.commit_settings_account_reauthentication(&account_id, "xoxp-fresh-user-token")
        .expect("reauth");
    finish_slack_reauthentication(&mut hub).expect("reauth apply");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        hub.refresh_stream(5);
        if hub
            .visible_conversations()
            .iter()
            .any(|chat| chat.id == "D1" && chat.unread_count == 2)
        {
            break;
        }
        if std::time::Instant::now() > deadline {
            panic!("reauth list refresh did not apply");
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    let alerts = hub.take_message_alerts();
    assert!(
        alerts.iter().any(|alert| alert.badge),
        "new Slack unread must raise a badge"
    );
    assert!(
        alerts.iter().all(|alert| !alert.desktop),
        "reauth list refresh must use the Hub tick hour, not noon"
    );
}
