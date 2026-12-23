//! Slack connect form on the **Hub**: paste without a URL field.

use super::*;

fn serve_slack_auth_test(body: &str) -> String {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let payload = body.to_string();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    format!("http://127.0.0.1:{port}")
}

fn wait_slack_paste(hub: &mut HubController) -> Result<String, StoreError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some(result) = hub.take_slack_user_token_paste() {
            return result;
        }
        if std::time::Instant::now() > deadline {
            panic!("paste identity did not finish");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn slack_connect_with_classic_user_token_and_empty_url_stores_auth_test_identity() {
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
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);
    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url),
        ""
    );
    let api_base = serve_slack_auth_test(
        r#"{"ok":true,"url":"https://example.slack.com/","team":"Example Team","user":"joe","team_id":"T0AUTHTEST","user_id":"U0AUTHUSER"}"#,
    );
    hub.set_slack_api_base(&api_base);

    hub.begin_slack_user_token_paste(
        "Homelab Slack",
        "xoxp-paste-user-token-secret",
        ContextKind::Work,
    )
    .expect("begin paste");
    let slack_id = wait_slack_paste(&mut hub).expect("paste");

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("xoxp-paste-user-token-secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.slack_accounts.len(), 1);
    assert_eq!(reloaded.slack_accounts[0].id, slack_id);
    assert_eq!(reloaded.slack_accounts[0].team_id, "T0AUTHTEST");
    assert_eq!(reloaded.slack_accounts[0].team_name, "Example Team");
    assert_eq!(reloaded.slack_accounts[0].user_id, "U0AUTHUSER");
    let account_id = reloaded.slack_accounts[0].account_id.clone();
    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-paste-user-token-secret")
    );
    assert!(
        hub.has_chat_provider(&account_id),
        "live Slack Provider must attach after paste"
    );
}

#[test]
fn slack_browser_sign_in_stays_hidden_without_client_credentials() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_slack_oauth_client_credentials("", "");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    assert!(!hub.slack_browser_sign_in_offered());
    assert!(
        !hub.settings_onboarding_form()
            .fields
            .iter()
            .any(|field| field.id == OnboardingConnectFieldId::Url)
    );
}

#[test]
fn slack_browser_sign_in_is_offered_when_client_credentials_are_available() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_slack_oauth_client_credentials("slack-client-id", "slack-client-secret");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    assert!(hub.slack_browser_sign_in_offered());
}

#[test]
fn apple_icloud_form_does_not_offer_slack_browser_sign_in() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_slack_oauth_client_credentials("slack-client-id", "slack-client-secret");
    hub.select_onboarding_provider(OnboardingProviderKind::AppleIcloud);

    assert!(!hub.settings_onboarding_slack_browser_sign_in_offered());
}

#[test]
fn slack_form_does_not_start_oauth_without_client_credentials() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_slack_oauth_client_credentials("", "");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    let err = hub
        .begin_slack_browser_sign_in("http://127.0.0.1:9/callback")
        .expect_err("missing Slack client credentials must not start OAuth");
    assert!(!err.message.contains("oauth"));
}

#[test]
fn english_missing_slack_token_names_the_user_oauth_token() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    let sentence = hub.settings_slack_need_secret();
    assert_eq!(sentence, "Slack user OAuth token is missing.");
    assert!(!sentence.starts_with("Error:"));
}

#[test]
fn german_missing_slack_token_names_the_user_oauth_token() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    let sentence = hub.settings_slack_need_secret();
    assert_eq!(sentence, "Das Slack-Benutzer-OAuth-Token fehlt.");
    assert!(!sentence.starts_with("Fehler:"));
    assert!(!sentence.contains('ß'));
}

#[test]
fn english_slack_hint_names_oauth_permissions_classic_token_and_rotation() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.contains("OAuth & Permissions"), "{hint}");
    assert!(hint.contains("xoxp-"), "{hint}");
    assert!(hint.contains("token rotation stays off"), "{hint}");
    assert!(hint.contains("xoxe."), "{hint}");
    for scope in [
        "groups:read",
        "groups:history",
        "groups:write",
        "im:read",
        "im:history",
        "im:write",
        "mpim:read",
        "mpim:history",
        "mpim:write",
        "chat:write",
        "users:read",
    ] {
        assert!(hint.contains(scope), "hint missing {scope}: {hint}");
    }
}

#[test]
fn german_slack_hint_names_oauth_permissions_classic_token_and_rotation() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.contains("OAuth & Permissions"), "{hint}");
    assert!(hint.contains("xoxp-"), "{hint}");
    assert!(hint.contains("Token-Rotation bleibt aus"), "{hint}");
    assert!(hint.contains("xoxe."), "{hint}");
    assert!(!hint.contains('ß'));
}
