//! Accept and Maybe on the Google **InvitationCalendar** copy of an **Invitation**
//! (account-calendars 12): only the owner's attendee entry changes, every other one goes back as
//! Google holds it. The owner is the IMAP login, not the Google login of the calendar.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;

use serde_json::json;
use xbabel_calendar::google::{GoogleOAuthSecret, google_calendar_source_url, google_secret_key};
use xbabel_calendar::sync::answer_invitation_on_source;
use xbabel_core::{
    AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, InMemorySecretStore,
    RsvpStatus, SecretStore,
};

/// One HTTP request as the mock saw it.
struct SeenRequest {
    head: String,
    body: String,
}

/// Answers each of `answers` (status line, body) to one request, in order, and hands every
/// request it saw to the returned receiver.
fn spawn_http(answers: Vec<(&'static str, String)>) -> (String, mpsc::Receiver<SeenRequest>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (sender, seen) = mpsc::channel();
    std::thread::spawn(move || {
        for (status, body) in answers {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut raw = Vec::new();
            let mut chunk = [0u8; 4096];
            let head_end = loop {
                let n = stream.read(&mut chunk).unwrap_or(0);
                raw.extend_from_slice(&chunk[..n]);
                if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    break at;
                }
                if n == 0 {
                    break raw.len();
                }
            };
            let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
            let length = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())?
                })
                .unwrap_or(0);
            while raw.len() < head_end + 4 + length {
                let n = stream.read(&mut chunk).unwrap_or(0);
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&chunk[..n]);
            }
            let request_body =
                String::from_utf8_lossy(&raw[(head_end + 4).min(raw.len())..]).to_string();
            sender
                .send(SeenRequest {
                    head,
                    body: request_body,
                })
                .ok();
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).ok();
        }
    });
    (base, seen)
}

/// The Google calendar «Privat» of the Google login owner.private@example.com.
fn google_calendar(base: &str) -> (CalendarSourceConfig, InMemorySecretStore) {
    let source = CalendarSourceConfig {
        id: "src-google-1".into(),
        account_id: AccountId("google-1".into()),
        kind: CalendarSourceKind::GoogleCalendar,
        context: ContextKind::Personal,
        name: "Privat".into(),
        color_hex: "#4285F4".into(),
        enabled: true,
        writable: true,
        url: google_calendar_source_url(base, "primary"),
        username: Some("owner.private@example.com".into()),
    };
    let grant = GoogleOAuthSecret {
        client_id: "client-1".into(),
        client_secret: None,
        refresh_token: "refresh-1".into(),
        token_endpoint: Some(format!("{base}/token")),
        granted_at_epoch_secs: None,
        scopes: Vec::new(),
    };
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(
            &google_secret_key(&source.account_id),
            &serde_json::to_string(&grant).expect("grant json"),
        )
        .expect("secret");
    (source, secrets)
}

fn google_token() -> (&'static str, String) {
    (
        "200 OK",
        json!({ "access_token": "ya29.mock", "expires_in": 3600, "token_type": "Bearer" })
            .to_string(),
    )
}

/// The **Invitation** as Google holds it: Ada organizes, the IMAP login (in another case), Bob
/// and the Google login are invited.
fn stored_google_invitation() -> serde_json::Value {
    json!({
        "id": "g-inv-1",
        "iCalUID": "inv-1@example.com",
        "sequence": 2,
        "summary": "Planung",
        "start": { "dateTime": "2026-12-15T10:00:00+01:00" },
        "end": { "dateTime": "2026-12-15T10:30:00+01:00" },
        "organizer": { "email": "organizer@example.com", "displayName": "Ada" },
        "attendees": [
            { "email": "Owner@Example.com", "displayName": "Owner", "responseStatus": "needsAction" },
            { "email": "bob@example.com", "responseStatus": "accepted" },
            { "email": "owner.private@example.com", "self": true, "responseStatus": "needsAction" }
        ]
    })
}

#[test]
fn a_google_answer_sends_every_attendee_back_with_only_the_imap_logins_answer_changed() {
    let (base, seen) = spawn_http(vec![
        google_token(),
        ("200 OK", stored_google_invitation().to_string()),
        ("200 OK", stored_google_invitation().to_string()),
    ]);
    let (source, secrets) = google_calendar(&base);
    let href = format!("{base}/calendars/primary/events/g-inv-1");

    answer_invitation_on_source(
        &source,
        &secrets,
        "inv-1@example.com",
        "owner@example.com",
        RsvpStatus::Accepted,
        Some(&href),
    )
    .expect("answered");

    let _token = seen.recv().expect("token request");
    let _get = seen.recv().expect("event request");
    let patch = seen
        .recv_timeout(Duration::from_secs(2))
        .expect("patch request");
    assert!(
        patch
            .head
            .starts_with("PATCH /calendars/primary/events/g-inv-1 HTTP/1.1"),
        "{}",
        patch.head
    );
    let body: serde_json::Value = serde_json::from_str(&patch.body).expect("json body");
    assert_eq!(
        body,
        json!({
            "attendees": [
                { "email": "Owner@Example.com", "displayName": "Owner", "responseStatus": "accepted" },
                { "email": "bob@example.com", "responseStatus": "accepted" },
                { "email": "owner.private@example.com", "self": true, "responseStatus": "needsAction" }
            ]
        })
    );
}
