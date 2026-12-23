//! An **Invitation** written into its **InvitationCalendar** (account-calendars 06).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;

use serde_json::json;
use xbabel_calendar::google::{GoogleOAuthSecret, google_calendar_source_url, google_secret_key};
use xbabel_calendar::ics::parse_invitation;
use xbabel_calendar::invitation_write::{
    cancel_invitation_in_source, invitation_calendar_object, write_invitation_to_source,
};
use xbabel_calendar::sync::caldav_secret_key;
use xbabel_core::{
    AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, InMemorySecretStore,
    SecretStore,
};

/// One HTTP request as the mock saw it.
struct SeenRequest {
    head: String,
    body: String,
}

/// Answers each of `answers` (status line, extra headers, body) to one request, in order, and
/// hands every request it saw to the returned receiver.
fn spawn_http(
    answers: Vec<(&'static str, &'static str, String)>,
) -> (String, mpsc::Receiver<SeenRequest>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (sender, seen) = mpsc::channel();
    std::thread::spawn(move || {
        for (status, headers, body) in answers {
            // Cursor probes every new local port with `HEAD /`; no calendar client sends one.
            let (mut stream, mut raw, head_end, head) = loop {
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
                if !head.starts_with("HEAD ") {
                    break (stream, raw, head_end, head);
                }
            };
            let mut chunk = [0u8; 4096];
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
                "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).ok();
        }
    });
    (base, seen)
}

fn caldav_calendar(url: String) -> (CalendarSourceConfig, InMemorySecretStore) {
    let source = CalendarSourceConfig {
        id: "src-caldav-1".into(),
        account_id: AccountId("caldav-1".into()),
        kind: CalendarSourceKind::CalDav,
        context: ContextKind::Work,
        name: "Arbeit".into(),
        color_hex: "#F5C542".into(),
        enabled: true,
        writable: true,
        url,
        username: Some("owner@example.com".into()),
    };
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&caldav_secret_key(&source.account_id), "app-password")
        .expect("secret");
    (source, secrets)
}

const REQUEST: &str = "BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:0\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE:mailto:owner@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn the_calendar_object_has_no_method_and_the_owner_needs_action() {
    let invitation = parse_invitation(REQUEST).expect("invitation");

    assert_eq!(
        invitation_calendar_object(&invitation, "owner@example.com"),
        "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:0\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    );
}

#[test]
fn an_invitation_that_does_not_name_the_owner_is_kept_apart_from_its_method() {
    let invitation = parse_invitation(REQUEST).expect("invitation");

    assert_eq!(
        invitation_calendar_object(&invitation, "alias@example.com"),
        "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:0\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE:mailto:owner@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    );
}

#[test]
fn a_caldav_invitation_calendar_receives_the_object_by_a_create_only_put() {
    let (base, seen) = spawn_http(vec![("201 Created", "ETag: \"e1\"\r\n", String::new())]);
    let (source, secrets) = caldav_calendar(format!("{base}/cal/work/"));
    let invitation = parse_invitation(REQUEST).expect("invitation");

    write_invitation_to_source(&source, &secrets, &invitation, "owner@example.com")
        .expect("written");

    let request = seen.recv().expect("one request");
    assert!(
        request
            .head
            .starts_with("PUT /cal/work/inv-1-example-com.ics HTTP/1.1"),
        "{}",
        request.head
    );
    assert!(
        request
            .head
            .to_ascii_lowercase()
            .contains("if-none-match: *"),
        "{}",
        request.head
    );
    assert_eq!(
        request.body,
        "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:0\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    );
}

/// A Teams invitation with text, a room and a join URL only in the Teams property.
const TEAMS_REQUEST: &str = "BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
BEGIN:VEVENT\r\n\
UID:inv-2@example.com\r\n\
SEQUENCE:3\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=TENTATIVE:mailto:owner@example.com\r\n\
ATTENDEE:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:Agenda\r\n\
LOCATION:Raum 1\r\n\
X-MICROSOFT-SKYPETEAMSMEETINGURL:https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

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
        username: Some("owner@example.com".into()),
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

#[test]
fn a_google_invitation_calendar_imports_the_event_with_its_people_and_link() {
    let token = json!({ "access_token": "ya29.mock", "expires_in": 3600, "token_type": "Bearer" });
    let imported = json!({ "id": "g-ev-1" });
    let (base, seen) = spawn_http(vec![
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            token.to_string(),
        ),
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            json!({ "items": [] }).to_string(),
        ),
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            imported.to_string(),
        ),
    ]);
    let (source, secrets) = google_calendar(&base);
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    write_invitation_to_source(&source, &secrets, &invitation, "owner@example.com")
        .expect("written");

    let _token_request = seen.recv().expect("token request");
    let _lookup = seen.recv().expect("lookup request");
    let import = seen.recv().expect("import request");
    assert!(
        import
            .head
            .starts_with("POST /calendars/primary/events/import HTTP/1.1"),
        "{}",
        import.head
    );
    let body: serde_json::Value = serde_json::from_str(&import.body).expect("json body");
    assert_eq!(
        body,
        json!({
            "iCalUID": "inv-2@example.com",
            "sequence": 3,
            "summary": "Planung",
            "description": "Agenda\n\nhttps://teams.microsoft.com/l/meetup-join/19%3ameeting_abc",
            "location": "Raum 1",
            "start": { "dateTime": "2026-12-15T09:00:00+00:00" },
            "end": { "dateTime": "2026-12-15T09:30:00+00:00" },
            "organizer": { "email": "organizer@example.com", "displayName": "Ada" },
            "attendees": [
                {
                    "email": "owner@example.com",
                    "displayName": "Owner",
                    "responseStatus": "needsAction"
                },
                { "email": "bob@example.com", "responseStatus": "needsAction" }
            ]
        })
    );
}

/// The Google token answer every Google test starts with.
fn google_token() -> (&'static str, &'static str, String) {
    let token = json!({ "access_token": "ya29.mock", "expires_in": 3600, "token_type": "Bearer" });
    (
        "200 OK",
        "Content-Type: application/json\r\n",
        token.to_string(),
    )
}

/// The `events.list?iCalUID=` answer for `inv-2@example.com`, stored with `SEQUENCE` 2 on
/// 2026-12-15 09:00–09:30 UTC, the owner having accepted.
fn google_holds_inv_2_accepted() -> (&'static str, &'static str, String) {
    let listed = json!({
        "items": [{
            "id": "g-ev-1",
            "iCalUID": "inv-2@example.com",
            "sequence": 2,
            "start": { "dateTime": "2026-12-15T10:00:00+01:00" },
            "end": { "dateTime": "2026-12-15T10:30:00+01:00" },
            "attendees": [
                { "email": "owner@example.com", "self": true, "responseStatus": "accepted" },
                { "email": "bob@example.com", "responseStatus": "needsAction" }
            ]
        }]
    });
    (
        "200 OK",
        "Content-Type: application/json\r\n",
        listed.to_string(),
    )
}

#[test]
fn a_google_invitation_calendar_holding_the_uid_updates_the_event_and_reopens_the_answer() {
    let updated = json!({ "id": "g-ev-1" });
    let (base, seen) = spawn_http(vec![
        google_token(),
        google_holds_inv_2_accepted(),
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            updated.to_string(),
        ),
    ]);
    let (source, secrets) = google_calendar(&base);
    let moved = TEAMS_REQUEST
        .replace("DTSTART:20261215T090000Z", "DTSTART:20261216T090000Z")
        .replace("DTEND:20261215T093000Z", "DTEND:20261216T093000Z");
    let invitation = parse_invitation(&moved).expect("invitation");

    write_invitation_to_source(&source, &secrets, &invitation, "owner@example.com")
        .expect("written");

    let _token_request = seen.recv().expect("token request");
    let _lookup = seen.recv().expect("lookup request");
    let update = seen
        .recv_timeout(Duration::from_secs(2))
        .expect("update request");
    assert!(
        update
            .head
            .starts_with("PUT /calendars/primary/events/g-ev-1 HTTP/1.1"),
        "{}",
        update.head
    );
    let body: serde_json::Value = serde_json::from_str(&update.body).expect("json body");
    assert_eq!(
        body,
        json!({
            "iCalUID": "inv-2@example.com",
            "sequence": 3,
            "summary": "Planung",
            "description": "Agenda\n\nhttps://teams.microsoft.com/l/meetup-join/19%3ameeting_abc",
            "location": "Raum 1",
            "start": { "dateTime": "2026-12-16T09:00:00+00:00" },
            "end": { "dateTime": "2026-12-16T09:30:00+00:00" },
            "organizer": { "email": "organizer@example.com", "displayName": "Ada" },
            "attendees": [
                {
                    "email": "owner@example.com",
                    "displayName": "Owner",
                    "responseStatus": "needsAction"
                },
                { "email": "bob@example.com", "responseStatus": "needsAction" }
            ]
        })
    );
}

#[test]
fn a_google_update_that_keeps_the_times_keeps_the_owners_answer() {
    let (base, seen) = spawn_http(vec![
        google_token(),
        google_holds_inv_2_accepted(),
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            json!({ "id": "g-ev-1" }).to_string(),
        ),
    ]);
    let (source, secrets) = google_calendar(&base);
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    write_invitation_to_source(&source, &secrets, &invitation, "owner@example.com")
        .expect("written");

    let update = seen.iter().nth(2).expect("update request");
    let body: serde_json::Value = serde_json::from_str(&update.body).expect("json body");
    assert_eq!(
        body["attendees"][0],
        json!({
            "email": "owner@example.com",
            "displayName": "Owner",
            "responseStatus": "accepted"
        })
    );
}

#[test]
fn a_google_invitation_with_a_lower_sequence_writes_nothing() {
    let (base, seen) = spawn_http(vec![
        google_token(),
        google_holds_inv_2_accepted(),
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            json!({ "id": "g-ev-1" }).to_string(),
        ),
    ]);
    let (source, secrets) = google_calendar(&base);
    let outdated = TEAMS_REQUEST.replace("SEQUENCE:3", "SEQUENCE:1");
    let invitation = parse_invitation(&outdated).expect("invitation");

    write_invitation_to_source(&source, &secrets, &invitation, "owner@example.com")
        .expect("left alone");

    let _token_request = seen.recv().expect("token request");
    let lookup = seen.recv().expect("lookup request");
    assert!(lookup.head.starts_with("GET "), "{}", lookup.head);
    let later = seen.recv_timeout(Duration::from_millis(500));
    assert!(
        later.is_err(),
        "no write after the lookup: {:?}",
        later.map(|r| (r.head, r.body))
    );
}

#[test]
fn a_google_cancel_deletes_the_event_with_that_uid() {
    let (base, seen) = spawn_http(vec![
        google_token(),
        google_holds_inv_2_accepted(),
        ("204 No Content", "", String::new()),
    ]);
    let (source, secrets) = google_calendar(&base);
    let cancel = TEAMS_REQUEST.replace("METHOD:REQUEST", "METHOD:CANCEL");
    let invitation = parse_invitation(&cancel).expect("invitation");

    cancel_invitation_in_source(&source, &secrets, &invitation).expect("cancelled");

    let delete = seen.iter().nth(2).expect("delete request");
    assert!(
        delete
            .head
            .starts_with("DELETE /calendars/primary/events/g-ev-1 HTTP/1.1"),
        "{}",
        delete.head
    );
}

/// The `events.import` body Google receives for a new **Invitation** `raw` (account-calendars
/// 10): token, an empty `iCalUID` lookup, then the import.
fn google_import_body_of(raw: &str) -> serde_json::Value {
    let (base, seen) = spawn_http(vec![
        google_token(),
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            json!({ "items": [] }).to_string(),
        ),
        (
            "200 OK",
            "Content-Type: application/json\r\n",
            json!({ "id": "g-ev-1" }).to_string(),
        ),
    ]);
    let (source, secrets) = google_calendar(&base);
    let invitation = parse_invitation(raw).expect("invitation");

    write_invitation_to_source(&source, &secrets, &invitation, "owner@example.com")
        .expect("written");

    let import = seen.iter().nth(2).expect("import request");
    serde_json::from_str(&import.body).expect("json body")
}

#[test]
fn a_google_all_day_invitation_is_imported_with_start_and_end_dates() {
    let all_day = TEAMS_REQUEST
        .replace("DTSTART:20261215T090000Z", "DTSTART;VALUE=DATE:20261215")
        .replace("DTEND:20261215T093000Z", "DTEND;VALUE=DATE:20261216");

    let body = google_import_body_of(&all_day);

    assert_eq!(
        (&body["start"], &body["end"]),
        (
            &json!({ "date": "2026-12-15" }),
            &json!({ "date": "2026-12-16" })
        )
    );
}

#[test]
fn a_google_timed_invitation_carries_its_time_zone() {
    let zoned = TEAMS_REQUEST
        .replace(
            "DTSTART:20261215T090000Z",
            "DTSTART;TZID=W. Europe Standard Time:20261215T100000",
        )
        .replace(
            "DTEND:20261215T093000Z",
            "DTEND;TZID=W. Europe Standard Time:20261215T103000",
        );

    let body = google_import_body_of(&zoned);

    assert_eq!(
        (&body["start"], &body["end"]),
        (
            &json!({ "dateTime": "2026-12-15T09:00:00+00:00", "timeZone": "Europe/Berlin" }),
            &json!({ "dateTime": "2026-12-15T09:30:00+00:00", "timeZone": "Europe/Berlin" })
        )
    );
}
