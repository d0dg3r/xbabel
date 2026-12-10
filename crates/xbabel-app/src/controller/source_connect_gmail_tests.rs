//! «Mail verbinden» on a Google **Account**: consent for Gmail read-only, the new Gmail
//! **MailSource**, and the grant's permission record.

use super::google_tests::{google_hub, google_hub_at, serve_json, stored_grant};
use super::*;
use xbabel_calendar::google::{
    GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE, GOOGLE_GMAIL_READONLY_SCOPE,
};

#[test]
fn a_calendar_only_google_account_needs_consent_for_exactly_gmail_readonly() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    let Some(SourceConnectStep::GoogleConsent(consent)) =
        hub.source_connect_step(&account_id, SourceConnectKind::Gmail)
    else {
        panic!("consent needed");
    };
    assert_eq!(consent.scopes, vec![GOOGLE_GMAIL_READONLY_SCOPE.to_string()]);
}

#[test]
fn a_google_grant_that_covers_gmail_readonly_creates_the_source_now() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE, GOOGLE_GMAIL_READONLY_SCOPE]);
    assert_eq!(
        hub.source_connect_step(&account_id, SourceConnectKind::Gmail),
        Some(SourceConnectStep::CreateNow)
    );
}

#[test]
fn a_google_account_without_gmail_offers_it() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    assert!(
        hub.source_connect_offers(&account_id)
            .contains(&SourceConnectKind::Gmail)
    );
}

/// What the shell hands back after Google granted Gmail read-only on top of the calendar.
fn gmail_granted() -> Result<GoogleConsentGrant, String> {
    Ok(GoogleConsentGrant {
        refresh_token: "1//gmail-refresh".into(),
        scopes: vec![
            GOOGLE_CALENDAR_SCOPE.to_string(),
            GOOGLE_GMAIL_READONLY_SCOPE.to_string(),
        ],
        granted_at_epoch_secs: 1_765_100_000,
    })
}

/// The one Gmail **MailSource** of the **Account**.
fn gmail_source(hub: &HubController, account_id: &AccountId) -> MailSourceConfig {
    let sources: Vec<_> = hub
        .config()
        .mail_sources
        .iter()
        .filter(|source| &source.account_id == account_id && source.kind == MailSourceKind::Gmail)
        .cloned()
        .collect();
    assert_eq!(sources.len(), 1, "one Gmail MailSource on the Account");
    sources[0].clone()
}

#[test]
fn a_successful_consent_creates_switched_on_gmail_in_the_account_context() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("de");

    hub.finish_source_connect_consent(&account_id, SourceConnectKind::Gmail, gmail_granted())
        .expect("connect");

    let source = gmail_source(&hub, &account_id);
    assert!(source.enabled);
    assert_eq!(source.context, ContextKind::Work);
    assert_eq!(source.name, "Gmail");
}

#[test]
fn english_names_the_connected_mail_source_gmail() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("en");

    hub.finish_source_connect_consent(&account_id, SourceConnectKind::Gmail, gmail_granted())
        .expect("connect");

    assert_eq!(gmail_source(&hub, &account_id).name, "Gmail");
}

/// A Gmail double on localhost: one mail from Ada, answered only for `Bearer ya29.gmail`.
fn fake_gmail_mailbox() -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    std::thread::spawn(move || {
        for _ in 0..2 {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let (status, body) = if !request.contains("Bearer ya29.gmail") {
                ("401 Unauthorized", "{}".to_string())
            } else if request.contains("/messages/g1") {
                let meta = serde_json::json!({
                    "id": "g1",
                    "snippet": "Notes",
                    "internalDate": "1705312800000",
                    "payload": { "headers": [
                        { "name": "From", "value": "Ada <ada@example.com>" },
                        { "name": "To", "value": "joe@work.example" },
                        { "name": "Subject", "value": "Engine" }
                    ]}
                });
                ("200 OK", meta.to_string())
            } else {
                let list = serde_json::json!({ "messages": [{ "id": "g1" }] });
                ("200 OK", list.to_string())
            };
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    format!("http://{addr}")
}

#[test]
fn connected_gmail_reaches_the_person_sheet_before_the_next_sync() {
    let token_endpoint = serve_json(
        serde_json::json!({ "access_token": "ya29.gmail", "expires_in": 3600 }).to_string(),
    );
    let (mut hub, account_id) = google_hub_at(
        &[GOOGLE_CALENDAR_SCOPE],
        Some(format!("{token_endpoint}/token")),
    );
    hub.person_mail_index_mut()
        .ingest_address_book(vec![xbabel_core::AddressBookEntry {
            source_id: "ab".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.finish_source_connect_consent(&account_id, SourceConnectKind::Gmail, gmail_granted())
        .expect("connect");

    let now = 1_705_320_000;
    let mut start = hub.take_source_fetch(now).expect("fetch due");
    start.mail_sources[0].url = fake_gmail_mailbox();
    let fetched = xbabel_mail::fetch_person_mail(
        &start.address_book_sources,
        &start.mail_sources,
        hub.secrets_mut(),
        start.now_epoch_secs,
        None,
        None,
    );
    hub.apply_source_fetch(fetched);

    hub.open_person_sheet_for_participant("Ada", Some("ada@example.com"), now);
    let ids: Vec<_> = hub
        .person_sheet()
        .expect("sheet")
        .messages
        .iter()
        .map(|message| message.id.clone())
        .collect();
    assert_eq!(ids, vec!["g1".to_string()]);
}

#[test]
fn connecting_gmail_keeps_the_calendar_and_contacts_in_the_permission_record() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE]);

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::Gmail,
        Ok(GoogleConsentGrant {
            refresh_token: "1//gmail-refresh".into(),
            scopes: vec![GOOGLE_GMAIL_READONLY_SCOPE.to_string()],
            granted_at_epoch_secs: 1_765_100_000,
        }),
    )
    .expect("connect");

    let grant = stored_grant(&hub, &account_id);
    assert_eq!(
        grant.scopes,
        vec![
            "https://www.googleapis.com/auth/calendar".to_string(),
            "https://www.googleapis.com/auth/contacts".to_string(),
            "https://www.googleapis.com/auth/gmail.readonly".to_string(),
        ]
    );
}
