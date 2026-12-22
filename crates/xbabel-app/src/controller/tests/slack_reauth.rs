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
