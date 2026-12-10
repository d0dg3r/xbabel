//! Incremental Google consent: the permission set in the authorization URL, the
//! permissions Google reports at the code exchange, and the record on the stored grant.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use url::Url;
use xbabel_calendar::google::{
    GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE, GoogleOAuthSecret, PkceSession,
    exchange_pkce_code,
};

fn query(url: &str) -> HashMap<String, String> {
    Url::parse(url)
        .expect("url")
        .query_pairs()
        .into_owned()
        .collect()
}

#[test]
fn the_consent_url_asks_for_the_requested_permissions_and_keeps_granted_ones() {
    let pkce = PkceSession::generate();
    let url = pkce.consent_url(
        "client-123",
        "http://127.0.0.1:44444/callback",
        &[GOOGLE_CONTACTS_SCOPE],
    );
    let params = query(&url);
    assert_eq!(
        params.get("scope").map(String::as_str),
        Some("https://www.googleapis.com/auth/contacts")
    );
    assert_eq!(
        params.get("include_granted_scopes").map(String::as_str),
        Some("true")
    );
}

#[test]
fn the_onboarding_url_still_asks_for_the_calendar_only() {
    let pkce = PkceSession::generate();
    let url = pkce.authorize_url("client-123", "http://127.0.0.1:44444/callback");
    assert_eq!(
        query(&url).get("scope").map(String::as_str),
        Some(GOOGLE_CALENDAR_SCOPE)
    );
}

/// A one-shot token endpoint that answers the code exchange with `scope`.
fn token_endpoint_granting(scope: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf);
        let body = serde_json::json!({
            "access_token": "ya29.access",
            "refresh_token": "1//refresh",
            "expires_in": 3600,
            "token_type": "Bearer",
            "scope": scope,
        })
        .to_string();
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
    });
    format!("http://{addr}/token")
}

#[test]
fn the_code_exchange_returns_the_permissions_google_reported() {
    let token_url = token_endpoint_granting(
        "https://www.googleapis.com/auth/calendar https://www.googleapis.com/auth/contacts",
    );
    let tokens = exchange_pkce_code(
        &token_url,
        "client-123",
        None,
        "code",
        "http://127.0.0.1:44444/callback",
        "verifier",
    )
    .expect("exchange");
    assert_eq!(
        tokens.granted_scopes(),
        vec![
            "https://www.googleapis.com/auth/calendar".to_string(),
            "https://www.googleapis.com/auth/contacts".to_string(),
        ]
    );
}

#[test]
fn a_grant_stored_before_the_permission_record_reads_as_calendar_only() {
    let grant: GoogleOAuthSecret = serde_json::from_str(
        r#"{"client_id":"client-123","client_secret":null,"refresh_token":"1//old","token_endpoint":null}"#,
    )
    .expect("old grant parses");
    assert_eq!(
        grant.granted_scopes(),
        vec![GOOGLE_CALENDAR_SCOPE.to_string()]
    );
}

#[test]
fn a_stored_grant_keeps_the_permissions_google_reported() {
    let grant = GoogleOAuthSecret {
        client_id: "client-123".into(),
        client_secret: None,
        refresh_token: "1//new".into(),
        token_endpoint: None,
        granted_at_epoch_secs: Some(1_765_000_000),
        scopes: vec![
            GOOGLE_CALENDAR_SCOPE.to_string(),
            GOOGLE_CONTACTS_SCOPE.to_string(),
        ],
    };
    let stored = serde_json::to_string(&grant).expect("serialize");
    let parsed: GoogleOAuthSecret = serde_json::from_str(&stored).expect("parse");
    assert!(parsed.covers(GOOGLE_CONTACTS_SCOPE));
}
