//! Google grants print without their secrets (local-attack-surface 04, audit B10).

use xbabel_calendar::google::{GoogleOAuthSecret, GoogleTokenResponse};

#[test]
fn a_google_grant_prints_without_its_client_secret_or_refresh_token() {
    let grant = GoogleOAuthSecret {
        client_id: "client-123".into(),
        client_secret: Some("client-secret-xyz".into()),
        refresh_token: "refresh-abc".into(),
        token_endpoint: None,
        granted_at_epoch_secs: None,
        scopes: Vec::new(),
    };
    let shown = format!("{grant:?}");
    assert!(!shown.contains("client-secret-xyz"), "{shown}");
    assert!(!shown.contains("refresh-abc"), "{shown}");
    assert!(shown.contains("client-123"), "{shown}");
}

#[test]
fn a_google_token_response_prints_without_its_tokens() {
    let response = GoogleTokenResponse {
        access_token: "access-def".into(),
        refresh_token: Some("refresh-ghi".into()),
        expires_in: 3600,
        token_type: "Bearer".into(),
        scope: None,
    };
    let shown = format!("{response:?}");
    assert!(!shown.contains("access-def"), "{shown}");
    assert!(!shown.contains("refresh-ghi"), "{shown}");
}
