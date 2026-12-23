use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::json;
use sha2::{Digest, Sha256};
use xbabel_calendar::google::{
    GoogleEventWrite, GoogleOAuthSecret, OAuthLoopbackListener, PkceSession,
    discover_google_calendars, exchange_pkce_code, fetch_google_events, google_calendar_source_url,
    is_refused_google_grant, parse_oauth_callback_request, refresh_access_token, rsvp_google_event,
    upsert_google_event,
};
use xbabel_calendar::{SourceEventRecord, merge_calendar_events};
use xbabel_core::{AccountId, CalendarSourceKind, MeetingPlatform, RsvpStatus};

#[test]
fn oauth_loopback_shows_the_connected_page_the_shell_set() {
    let mut listener = OAuthLoopbackListener::bind().expect("bind");
    listener.set_connected_page("Google Calendar is connected. This window can be closed.");
    let redirect = listener.redirect_uri();
    let state = "state-en";
    let body = Arc::new(Mutex::new(String::new()));
    let body_clone = Arc::clone(&body);
    let client = thread::spawn(move || {
        let client = reqwest::blocking::Client::new();
        let text = client
            .get(format!("{redirect}?code=auth-code&state={state}"))
            .send()
            .expect("callback")
            .text()
            .expect("body");
        *body_clone.lock().unwrap() = text;
    });
    listener
        .wait_for_code(state, std::time::Duration::from_secs(3))
        .expect("code");
    client.join().expect("client");
    let html = body.lock().unwrap().clone();
    assert_eq!(
        html,
        "<html><body><h3>xbabel</h3><p>Google Calendar is connected. This window can be closed.</p></body></html>"
    );
}

#[test]
fn oauth_loopback_failed_page_has_no_german_default() {
    let listener = OAuthLoopbackListener::bind().expect("bind");
    let redirect = listener.redirect_uri();
    let body = Arc::new(Mutex::new(String::new()));
    let body_clone = Arc::clone(&body);
    let client = thread::spawn(move || {
        let client = reqwest::blocking::Client::new();
        let text = client
            .get(format!("{redirect}?error=access_denied&state=state-en"))
            .send()
            .expect("callback")
            .text()
            .expect("body");
        *body_clone.lock().unwrap() = text;
    });
    let err = listener
        .wait_for_code("state-en", std::time::Duration::from_secs(3))
        .expect_err("failed callback");
    client.join().expect("client");
    let html = body.lock().unwrap().clone();
    assert!(html.contains("<h3>xbabel</h3>"), "{html} {err}");
    assert!(!html.contains("Google OAuth fehlgeschlagen."), "{html}");
}

#[test]
fn oauth_loopback_success_page_has_no_german_default() {
    let listener = OAuthLoopbackListener::bind().expect("bind");
    let redirect = listener.redirect_uri();
    let state = "state-en";
    let body = Arc::new(Mutex::new(String::new()));
    let body_clone = Arc::clone(&body);
    let client = thread::spawn(move || {
        let client = reqwest::blocking::Client::new();
        let text = client
            .get(format!("{redirect}?code=auth-code&state={state}"))
            .send()
            .expect("callback")
            .text()
            .expect("body");
        *body_clone.lock().unwrap() = text;
    });
    listener
        .wait_for_code(state, std::time::Duration::from_secs(3))
        .expect("code");
    client.join().expect("client");
    let html = body.lock().unwrap().clone();
    assert!(html.contains("<h3>xbabel</h3>"), "{html}");
    assert!(
        !html.contains("Google Calendar verbunden. Dieses Fenster kann geschlossen werden."),
        "{html}"
    );
}

#[test]
fn pkce_generates_s256_challenge_and_validates_callback_state() {
    let pkce = PkceSession::generate();
    assert!(pkce.verifier.len() >= 43);
    assert!(!pkce.state.is_empty());

    let expected_challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(pkce.verifier.as_bytes()));
    assert_eq!(pkce.code_challenge, expected_challenge);

    let auth_url = pkce.authorize_url("client-123", "http://127.0.0.1:44444/callback");
    assert!(auth_url.contains("response_type=code"));
    assert!(auth_url.contains("code_challenge_method=S256"));
    assert!(auth_url.contains(&format!("code_challenge={expected_challenge}")));
    assert!(auth_url.contains(&format!("state={}", pkce.state)));

    let err_mismatch = parse_oauth_callback_request(
        "GET /callback?code=abc&state=wrong HTTP/1.1\r\n\r\n",
        &pkce.state,
    )
    .expect_err("mismatched state must be rejected");
    assert!(err_mismatch.to_lowercase().contains("state"));

    let err_oauth = parse_oauth_callback_request(
        "GET /callback?error=access_denied HTTP/1.1\r\n\r\n",
        &pkce.state,
    )
    .expect_err("oauth error must fail");
    assert!(err_oauth.contains("access_denied"));

    let listener = OAuthLoopbackListener::bind().expect("bind ephemeral loopback");
    let redirect = listener.redirect_uri();
    assert!(redirect.starts_with("http://127.0.0.1:"));

    let state_copy = pkce.state.clone();
    let redirect_copy = redirect.clone();
    thread::spawn(move || {
        let client = reqwest::blocking::Client::new();
        let _ = client
            .get(format!(
                "{redirect_copy}?code=auth-code-99&state={state_copy}"
            ))
            .send();
    });

    let code = listener
        .wait_for_code(&pkce.state, std::time::Duration::from_secs(3))
        .expect("capture oauth callback code");
    assert_eq!(code, "auth-code-99");

    // Verify token exchange hits local test server with code_verifier & redirect_uri.
    let token_listener = TcpListener::bind("127.0.0.1:0").expect("bind mock token srv");
    let token_port = token_listener.local_addr().unwrap().port();
    let captured_body = Arc::new(Mutex::new(String::new()));
    let captured_clone = Arc::clone(&captured_body);

    let srv = thread::spawn(move || {
        let (mut stream, _) = token_listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap();
        *captured_clone.lock().unwrap() = String::from_utf8_lossy(&buf[..n]).to_string();

        let body = json!({
            "access_token": "ya29.test-access",
            "refresh_token": "1//0g-refresh-token",
            "expires_in": 3600,
            "token_type": "Bearer"
        })
        .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(resp.as_bytes()).unwrap();
    });

    let tokens = exchange_pkce_code(
        &format!("http://127.0.0.1:{token_port}/token"),
        "client-123",
        Some("secret-456"),
        &code,
        &redirect,
        &pkce.verifier,
    )
    .expect("exchange code");
    srv.join().unwrap();

    assert_eq!(tokens.access_token, "ya29.test-access");
    assert_eq!(tokens.refresh_token.as_deref(), Some("1//0g-refresh-token"));
    let req_txt = captured_body.lock().unwrap();
    assert!(req_txt.contains("code=auth-code-99"));
    assert!(req_txt.contains(&format!("code_verifier={}", pkce.verifier)));
}

#[test]
fn discovers_google_calendars_and_maps_timed_utc_and_all_day_events_with_dedup() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal api");
    let port = listener.local_addr().unwrap().port();
    let api_base = format!("http://127.0.0.1:{port}");

    let srv = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line = req.lines().next().unwrap_or("");

            let body = if first_line.contains("/users/me/calendarList") {
                json!({
                    "items": [
                        {
                            "id": "primary",
                            "summary": "Arbeit Google",
                            "primary": true,
                            "accessRole": "owner",
                            "backgroundColor": "#4285F4"
                        },
                        {
                            "id": "holidays@group.v.calendar.google.com",
                            "summary": "Feiertage",
                            "accessRole": "reader"
                        }
                    ]
                })
                .to_string()
            } else {
                json!({
                    "items": [
                        {
                            "id": "evt-timed-1",
                            "iCalUID": "shared-uid-42@example.com",
                            "summary": "Architecture Sync",
                            "description": "Review docs",
                            "location": "Online",
                            "start": { "dateTime": "2026-12-03T10:00:00Z" },
                            "end": { "dateTime": "2026-12-03T11:00:00Z" },
                            "hangoutLink": "https://meet.google.com/abc-defg-hij",
                            "htmlLink": "https://calendar.google.com/event?eid=1",
                            "attendees": [
                                { "email": "joe@example.com", "self": true, "responseStatus": "accepted" }
                            ]
                        },
                        {
                            "id": "evt-allday-1",
                            "iCalUID": "allday-99@google.com",
                            "summary": "Offsite",
                            "start": { "date": "2026-12-05" },
                            "end": { "date": "2026-12-06" }
                        }
                    ]
                })
                .to_string()
            };

            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).unwrap();
        }
    });

    let calendars = discover_google_calendars(&api_base, "tok-1").expect("discover calendars");
    assert_eq!(calendars.len(), 2);
    assert!(calendars[0].primary);
    assert!(calendars[0].writable);
    assert!(!calendars[1].writable);

    let gcal_records = fetch_google_events(
        &api_base,
        "primary",
        "tok-1",
        &AccountId("google:work".into()),
        "src-google-1",
        0,
        2_000_000_000,
    )
    .expect("fetch events");
    srv.join().unwrap();

    assert_eq!(gcal_records.len(), 2);
    assert_eq!(gcal_records[0].title, "Architecture Sync");
    assert_eq!(gcal_records[0].start_epoch_secs, 1796292000);
    assert_eq!(gcal_records[0].end_epoch_secs, 1796295600);
    assert_eq!(gcal_records[0].rsvp_status, Some(RsvpStatus::Accepted));
    assert_eq!(gcal_records[1].all_day_date.as_deref(), Some("2026-12-05"));
    assert_eq!(
        gcal_records[1].all_day_end_date.as_deref(),
        Some("2026-12-06")
    );

    // Simulate matching CalDAV invite sharing the same iCalUID and verify dedup.
    let caldav_dup = SourceEventRecord {
        source_id: "caldav-1".into(),
        source_calendar_id: "src-caldav-1".into(),
        account_id: AccountId("icloud:1".into()),
        source_kind: CalendarSourceKind::CalDav,
        ical_uid: Some("SHARED-UID-42@EXAMPLE.COM".into()),
        title: "Architecture Sync".into(),
        start_epoch_secs: 1796292000,
        end_epoch_secs: 1796295600,
        ..SourceEventRecord::default()
    };

    let mut combined = vec![caldav_dup];
    combined.extend(gcal_records);
    let unified = merge_calendar_events(combined);
    assert_eq!(unified.len(), 2);
    assert_eq!(unified[0].source_accounts.len(), 2);
    assert_eq!(
        unified[0].meeting_links.first().map(|l| l.platform),
        Some(MeetingPlatform::GoogleMeet)
    );
    assert_eq!(
        google_calendar_source_url(&api_base, "primary"),
        format!("{api_base}/calendars/primary")
    );
}

#[test]
fn writes_google_event_with_meet_conference_data_and_updates_rsvp() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal write");
    let port = listener.local_addr().unwrap().port();
    let api_base = format!("http://127.0.0.1:{port}");
    let requests = Arc::new(Mutex::new(Vec::<String>::new()));
    let req_clone = Arc::clone(&requests);

    let srv = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let raw = String::from_utf8_lossy(&buf[..n]).to_string();
            let first = raw.lines().next().unwrap_or("").to_string();
            req_clone.lock().unwrap().push(raw.clone());

            let body = if first.starts_with("POST ") {
                json!({
                    "id": "g-ev-900",
                    "htmlLink": "https://calendar.google.com/event?eid=g-ev-900",
                    "hangoutLink": "https://meet.google.com/xyz-abcd-efg"
                })
                .to_string()
            } else {
                json!({
                    "id": "g-ev-900",
                    "status": "confirmed"
                })
                .to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).unwrap();
        }
    });

    let write_res = upsert_google_event(
        &api_base,
        "primary",
        "tok-1",
        &GoogleEventWrite {
            event_id: None,
            ical_uid: "uid-900@xbabel".into(),
            title: "Meet Planning".into(),
            start_epoch_secs: 1796292000,
            end_epoch_secs: 1796295600,
            description: Some("Notes".into()),
            location: None,
            create_meet_link: true,
        },
    )
    .expect("create meet event");

    assert_eq!(write_res.event_id, "g-ev-900");
    assert_eq!(
        write_res.meet_url.as_deref(),
        Some("https://meet.google.com/xyz-abcd-efg")
    );

    let rsvp_href = rsvp_google_event(
        &api_base,
        "primary",
        "tok-1",
        "g-ev-900",
        "joe@example.com",
        RsvpStatus::Accepted,
    )
    .expect("patch rsvp");
    assert!(rsvp_href.contains("g-ev-900"));

    srv.join().unwrap();
    let seen = requests.lock().unwrap();
    assert!(seen[0].contains("conferenceDataVersion=1"));
    assert!(seen[0].contains("hangoutsMeet"));
    assert!(seen[1].starts_with("PATCH "));
    assert!(seen[1].contains("\"responseStatus\":\"accepted\""));
}

/// The error `refresh_access_token` returns when the token endpoint answers `status` with `body`.
fn refresh_error_from_token_endpoint(status: &str, body: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock token srv");
    let port = listener.local_addr().unwrap().port();
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let srv = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf).unwrap();
        stream.write_all(response.as_bytes()).unwrap();
    });
    let err = refresh_access_token(&expiring_grant(format!("http://127.0.0.1:{port}/token")))
        .expect_err("refresh must fail");
    srv.join().unwrap();
    err
}

fn expiring_grant(token_endpoint: String) -> GoogleOAuthSecret {
    GoogleOAuthSecret {
        client_id: "client-123".into(),
        client_secret: Some("secret-456".into()),
        refresh_token: "1//0g-refresh-token".into(),
        token_endpoint: Some(token_endpoint),
        granted_at_epoch_secs: None,
        scopes: Vec::new(),
    }
}

#[test]
fn refresh_400_invalid_grant_is_a_refused_grant() {
    let err = refresh_error_from_token_endpoint(
        "400 Bad Request",
        r#"{"error":"invalid_grant","error_description":"Token has been expired or revoked."}"#,
    );
    assert!(is_refused_google_grant(&err), "{err}");
}

#[test]
fn refresh_401_is_not_a_refused_grant() {
    let err = refresh_error_from_token_endpoint(
        "401 Unauthorized",
        r#"{"error":"invalid_client","error_description":"Unauthorized"}"#,
    );
    assert!(!is_refused_google_grant(&err), "{err}");
}

#[test]
fn refresh_500_is_not_a_refused_grant() {
    let err = refresh_error_from_token_endpoint(
        "500 Internal Server Error",
        r#"{"error":"internal_failure"}"#,
    );
    assert!(!is_refused_google_grant(&err), "{err}");
}

#[test]
fn refused_connection_is_not_a_refused_grant() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind closed port");
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let err = refresh_access_token(&expiring_grant(format!("http://127.0.0.1:{port}/token")))
        .expect_err("refresh must fail");
    assert!(!is_refused_google_grant(&err), "{err}");
}

#[test]
fn stored_grant_without_a_grant_time_still_parses() {
    let stored = r#"{"client_id":"client-123","client_secret":"secret-456","refresh_token":"1//0g-refresh-token"}"#;
    let grant: GoogleOAuthSecret = serde_json::from_str(stored).expect("stored grant parses");
    assert_eq!(grant.granted_at_epoch_secs, None);
}

#[test]
fn stored_grant_with_a_grant_time_round_trips() {
    let grant = GoogleOAuthSecret {
        granted_at_epoch_secs: Some(1_764_550_000),
        ..expiring_grant("https://oauth2.example.test/token".into())
    };
    let stored = serde_json::to_string(&grant).expect("serialize");
    let parsed: GoogleOAuthSecret = serde_json::from_str(&stored).expect("parse");
    assert_eq!(parsed, grant);
}

/// A Google Calendar API that answers one `events.list` with `items`.
fn serve_google_events(items: serde_json::Value) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal events");
    let api_base = format!("http://{}", listener.local_addr().expect("addr"));
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf);
        let body = json!({ "items": items }).to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).expect("write");
    });
    (api_base, handle)
}

#[test]
fn a_google_event_carries_its_organizer_and_attendee_addresses() {
    let (api_base, handle) = serve_google_events(json!([{
        "id": "evt-inv-1",
        "iCalUID": "plan@example.com",
        "summary": "Planung",
        "start": { "dateTime": "2026-12-15T09:00:00Z" },
        "end": { "dateTime": "2026-12-15T09:30:00Z" },
        "organizer": { "email": "organizer@example.com" },
        "attendees": [
            { "email": "owner@example.com", "responseStatus": "needsAction" },
            { "email": "bob@example.com", "responseStatus": "accepted" }
        ]
    }]));

    let records = fetch_google_events(
        &api_base,
        "primary",
        "tok-1",
        &AccountId("google:personal:1".into()),
        "src-google-1",
        0,
        2_000_000_000,
    )
    .expect("fetch events");
    handle.join().expect("mock join");

    assert_eq!(
        (
            records[0].organizer_address.as_deref(),
            records[0].attendee_addresses.clone()
        ),
        (
            Some("organizer@example.com"),
            vec![
                "owner@example.com".to_string(),
                "bob@example.com".to_string()
            ]
        )
    );
}
