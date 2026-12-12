//! A Google or Outlook fetch reads every page of the window (account-calendars 15).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::{self, JoinHandle};

use chrono::{TimeZone, Utc};
use serde_json::{Value, json};
use xbabel_calendar::google::{
    GoogleOAuthSecret, fetch_google_events, google_calendar_source_url, google_secret_key,
};
use xbabel_calendar::outlook::{
    fetch_outlook_calendar_view, outlook_calendar_source_url, outlook_secret_key,
};
use xbabel_calendar::sync::fetch_all_enabled_sources;
use xbabel_core::{
    AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, InMemorySecretStore,
    SecretStore,
};

/// A local API that answers each request with the next `(status, body)` and hands back
/// every request it read.
struct MockApi {
    listener: TcpListener,
    base: String,
}

impl MockApi {
    fn bind() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock api");
        let port = listener.local_addr().unwrap().port();
        Self {
            listener,
            base: format!("http://127.0.0.1:{port}"),
        }
    }

    fn serve(self, answers: Vec<(u16, Value)>) -> JoinHandle<Vec<String>> {
        thread::spawn(move || {
            let mut requests = Vec::new();
            for (status, body) in answers {
                let (mut stream, _) = self.listener.accept().unwrap();
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap();
                requests.push(String::from_utf8_lossy(&buf[..n]).to_string());
                let body = body.to_string();
                let resp = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
            requests
        })
    }

    /// Answers every request with `body` until the test process ends.
    fn serve_forever(self, body: Value) {
        let body = body.to_string();
        thread::spawn(move || {
            for stream in self.listener.incoming() {
                let mut stream = stream.unwrap();
                let mut buf = [0u8; 8192];
                let _ = stream.read(&mut buf).unwrap();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });
    }
}

fn now() -> i64 {
    Utc.with_ymd_and_hms(2026, 12, 12, 8, 0, 0)
        .unwrap()
        .timestamp()
}

fn outlook_event(id: &str) -> Value {
    json!({
        "id": id,
        "subject": id,
        "isAllDay": false,
        "start": { "dateTime": "2026-12-14T09:00:00.0000000", "timeZone": "UTC" },
        "end": { "dateTime": "2026-12-14T10:00:00.0000000", "timeZone": "UTC" }
    })
}

fn outlook_source(api_base: &str) -> (CalendarSourceConfig, InMemorySecretStore) {
    let account = AccountId("teams:org:work".into());
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&outlook_secret_key(&account), "graph-tok")
        .unwrap();
    let source = CalendarSourceConfig {
        id: "src-outlook".into(),
        account_id: account,
        kind: CalendarSourceKind::OutlookTeams,
        context: ContextKind::Work,
        name: "Kalender".into(),
        color_hex: "#6264A7".into(),
        enabled: true,
        writable: true,
        url: outlook_calendar_source_url(api_base, "cal-1"),
        username: None,
    };
    (source, secrets)
}

#[test]
fn a_failing_second_outlook_page_leaves_the_source_out_of_the_fetched_sources() {
    let api = MockApi::bind();
    let api_base = format!("{}/v1.0/me", api.base);
    let next_link = format!("{api_base}/calendars/cal-1/calendarView?$skiptoken=page-2");
    let server = api.serve(vec![
        (
            200,
            json!({ "value": [outlook_event("evt-1")], "@odata.nextLink": next_link }),
        ),
        (503, json!({ "error": { "code": "ServiceUnavailable" } })),
    ]);
    let (source, secrets) = outlook_source(&api_base);

    let fetched = fetch_all_enabled_sources(&[source], &secrets, now());
    drop(server);

    assert!(fetched.synced_source_ids.is_empty());
}

#[test]
fn an_outlook_fetch_follows_the_next_link_and_returns_the_events_of_both_pages() {
    let api = MockApi::bind();
    let api_base = format!("{}/v1.0/me", api.base);
    let next_link = format!("{api_base}/calendars/cal-1/calendarView?$skiptoken=page-2");
    let server = api.serve(vec![
        (
            200,
            json!({ "value": [outlook_event("evt-1")], "@odata.nextLink": next_link }),
        ),
        (200, json!({ "value": [outlook_event("evt-2")] })),
    ]);

    let records = fetch_outlook_calendar_view(
        &api_base,
        "cal-1",
        "graph-tok",
        &AccountId("teams:org:work".into()),
        "src-outlook",
        1_796_000_000,
        1_797_000_000,
    )
    .expect("fetch both pages");
    let requests = server.join().unwrap();

    let ids: Vec<&str> = records.iter().map(|r| r.source_id.as_str()).collect();
    assert_eq!(ids, vec!["evt-1", "evt-2"]);
    assert!(
        requests[1].starts_with("GET /v1.0/me/calendars/cal-1/calendarView?$skiptoken=page-2 "),
        "{}",
        requests[1]
    );
    assert!(
        requests[1].contains("authorization: Bearer graph-tok"),
        "{}",
        requests[1]
    );
}

#[test]
fn an_outlook_next_link_that_never_ends_fails_the_fetch() {
    let api = MockApi::bind();
    let api_base = format!("{}/v1.0/me", api.base);
    let next_link = format!("{api_base}/calendars/cal-1/calendarView?$skiptoken=again");
    api.serve_forever(json!({ "value": [outlook_event("evt-1")], "@odata.nextLink": next_link }));

    let fetched = fetch_outlook_calendar_view(
        &api_base,
        "cal-1",
        "graph-tok",
        &AccountId("teams:org:work".into()),
        "src-outlook",
        1_796_000_000,
        1_797_000_000,
    );

    assert!(fetched.is_err(), "{fetched:?}");
}

fn google_event(id: &str) -> Value {
    json!({
        "id": id,
        "summary": id,
        "start": { "dateTime": "2026-12-14T09:00:00Z" },
        "end": { "dateTime": "2026-12-14T10:00:00Z" }
    })
}

fn google_source(api: &MockApi) -> (CalendarSourceConfig, InMemorySecretStore) {
    let account = AccountId("google:me@example.com".into());
    let grant = GoogleOAuthSecret {
        client_id: "client-1".into(),
        client_secret: None,
        refresh_token: "refresh-1".into(),
        token_endpoint: Some(format!("{}/token", api.base)),
        granted_at_epoch_secs: None,
        scopes: Vec::new(),
    };
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(
            &google_secret_key(&account),
            &serde_json::to_string(&grant).unwrap(),
        )
        .unwrap();
    let source = CalendarSourceConfig {
        id: "src-google".into(),
        account_id: account,
        kind: CalendarSourceKind::GoogleCalendar,
        context: ContextKind::Personal,
        name: "me@example.com".into(),
        color_hex: "#4285F4".into(),
        enabled: true,
        writable: true,
        url: google_calendar_source_url(&format!("{}/calendar/v3", api.base), "cal-1"),
        username: None,
    };
    (source, secrets)
}

#[test]
fn a_failing_second_google_page_leaves_the_source_out_of_the_fetched_sources() {
    let api = MockApi::bind();
    let (source, secrets) = google_source(&api);
    let server = api.serve(vec![
        (
            200,
            json!({ "access_token": "google-tok", "expires_in": 3600 }),
        ),
        (
            200,
            json!({ "items": [google_event("evt-1")], "nextPageToken": "page-2" }),
        ),
        (503, json!({ "error": { "code": 503 } })),
    ]);

    let fetched = fetch_all_enabled_sources(&[source], &secrets, now());
    drop(server);

    assert!(fetched.synced_source_ids.is_empty());
}

#[test]
fn a_google_fetch_follows_the_next_page_token_and_returns_the_events_of_both_pages() {
    let api = MockApi::bind();
    let api_base = format!("{}/calendar/v3", api.base);
    let server = api.serve(vec![
        (
            200,
            json!({ "items": [google_event("evt-1")], "nextPageToken": "page-2" }),
        ),
        (200, json!({ "items": [google_event("evt-2")] })),
    ]);

    let records = fetch_google_events(
        &api_base,
        "cal-1",
        "google-tok",
        &AccountId("google:me@example.com".into()),
        "src-google",
        1_796_000_000,
        1_797_000_000,
    )
    .expect("fetch both pages");
    let requests = server.join().unwrap();

    let ids: Vec<&str> = records.iter().map(|r| r.source_id.as_str()).collect();
    assert_eq!(ids, vec!["evt-1", "evt-2"]);
    let first_line = |request: &str| request.lines().next().unwrap_or("").to_string();
    assert_eq!(
        first_line(&requests[1]),
        first_line(&requests[0]).replace(" HTTP/1.1", "&pageToken=page-2 HTTP/1.1")
    );
}

#[test]
fn a_google_page_token_that_never_ends_fails_the_fetch() {
    let api = MockApi::bind();
    let api_base = format!("{}/calendar/v3", api.base);
    api.serve_forever(json!({ "items": [google_event("evt-1")], "nextPageToken": "again" }));

    let fetched = fetch_google_events(
        &api_base,
        "cal-1",
        "google-tok",
        &AccountId("google:me@example.com".into()),
        "src-google",
        1_796_000_000,
        1_797_000_000,
    );

    assert!(fetched.is_err(), "{fetched:?}");
}
