//! Incremental Google consent: the permission set in the authorization URL, the
//! permissions Google reports at the code exchange, and the record on the stored grant.

use std::collections::HashMap;

use url::Url;
use xbabel_calendar::google::{
    GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE, PkceSession,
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
