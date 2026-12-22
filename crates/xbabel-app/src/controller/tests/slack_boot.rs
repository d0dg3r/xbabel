//! Boot restore of a Slack **Account** whose stored secret is not a classic user **Session**.

use super::*;

fn boot_restored_slack_hub(token: &str) -> (HubController, AccountId) {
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
    let slack_id = hub
        .add_slack_account(
            "Homelab Slack",
            "T01234567",
            "example-team",
            "U0ABCDEF",
            token,
            ContextKind::Work,
        )
        .expect("add");
    let account_id = hub.config().slack_accounts[0].account_id.clone();
    let key = slack_secret_key(&account_id, &slack_id);
    let stored = hub
        .secrets()
        .get_secret(&key)
        .expect("secret")
        .expect("stored");
    let config = load_config(&cfg_path).expect("reload");
    drop(hub);

    let mut secrets = InMemorySecretStore::default();
    secrets.set_secret(&key, &stored).expect("restore secret");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot_with_secrets(
        config,
        Some(cfg_path),
        Box::new(store),
        Box::new(secrets),
    )
    .expect("reboot");
    drop(dir);
    (hub, account_id)
}

fn serve_slack_auth_test_loop(body: &str) -> String {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let payload = body.to_string();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    format!("http://127.0.0.1:{port}")
}

#[test]
fn boot_restore_of_slack_auth_test_without_user_id_keeps_account_offline_with_reconnect_sentence() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let api_base =
        serve_slack_auth_test_loop(r#"{"ok":true,"team":"Example Team","team_id":"T0AUTHTEST"}"#);
    hub.set_slack_api_base(&api_base);
    hub.add_slack_account(
        "Homelab Slack",
        "T0AUTHTEST",
        "Example Team",
        "U0ABCDEF",
        "xoxp-classic-user",
        ContextKind::Work,
    )
    .expect("add");
    hub.restore_persisted_slack_accounts()
        .expect("boot restore");
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    assert_eq!(hub.config().slack_accounts.len(), 1);
    assert_ne!(
        hub.chat_provider_health(&account_id),
        Some(SessionHealth::Connected)
    );
    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Slack-Session ist offline. Melde dich in den Einstellungen neu an.")
    );
}

#[test]
fn boot_restore_of_slack_auth_test_without_user_id_keeps_reconnect_sentence_after_inbox_refresh() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let api_base =
        serve_slack_auth_test_loop(r#"{"ok":true,"team":"Example Team","team_id":"T0AUTHTEST"}"#);
    hub.set_slack_api_base(&api_base);
    hub.add_slack_account(
        "Homelab Slack",
        "T0AUTHTEST",
        "Example Team",
        "U0ABCDEF",
        "xoxp-classic-user",
        ContextKind::Work,
    )
    .expect("add");
    hub.restore_persisted_slack_accounts()
        .expect("boot restore");
    hub.refresh_live_inbox();
    let account_id = hub.config().slack_accounts[0].account_id.clone();

    assert_eq!(hub.config().slack_accounts.len(), 1);
    assert_ne!(
        hub.chat_provider_health(&account_id),
        Some(SessionHealth::Connected)
    );
    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Slack-Session ist offline. Melde dich in den Einstellungen neu an.")
    );
}

#[test]
fn boot_restore_of_slack_xapp_secret_keeps_account_offline_with_reconnect_sentence() {
    let (hub, account_id) = boot_restored_slack_hub("xapp-level-secret");

    assert_eq!(hub.config().slack_accounts.len(), 1);
    assert_eq!(hub.config().slack_accounts[0].account_id, account_id);
    assert_ne!(
        hub.chat_provider_health(&account_id),
        Some(SessionHealth::Connected)
    );
    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Slack-Session ist offline. Melde dich in den Einstellungen neu an.")
    );
}

#[test]
fn boot_restore_of_slack_xapp_secret_keeps_reconnect_sentence_after_inbox_refresh() {
    let (mut hub, account_id) = boot_restored_slack_hub("xapp-level-secret");
    hub.refresh_live_inbox();

    assert_eq!(hub.config().slack_accounts.len(), 1);
    assert_eq!(hub.config().slack_accounts[0].account_id, account_id);
    assert_ne!(
        hub.chat_provider_health(&account_id),
        Some(SessionHealth::Connected)
    );
    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Slack-Session ist offline. Melde dich in den Einstellungen neu an.")
    );
}
