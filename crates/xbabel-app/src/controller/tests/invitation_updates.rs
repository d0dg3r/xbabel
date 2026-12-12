//! A later **Invitation** for an event already in the **InvitationCalendar** updates it, and a
//! `METHOD:CANCEL` removes it (account-calendars 07). Same three sync steps as
//! `invitations.rs`, against a CalDAV server that keeps what it stores.

use super::invitations::{InvitationHub, hub_with_inbox_and_caldav, inbox_with, sync_invitations};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// The object URL path of `UID:inv-1@example.com` in the calendar «Arbeit».
const OBJECT_PATH: &str = "/cal/arbeit/inv-1-example-com.ics";

/// What the CalDAV server holds: path → (ETag, iCalendar text).
type CalDavObjects = Arc<Mutex<HashMap<String, (String, String)>>>;

/// A CalDAV server that keeps its objects: `GET` answers the object with its ETag,
/// `PUT` honours `If-None-Match: *` and `If-Match`, `DELETE` removes.
fn spawn_caldav_store(objects: CalDavObjects) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind caldav mock");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    std::thread::spawn(move || {
        let mut next_etag = 100;
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (head, body) = read_request(&mut stream);
            let mut words = head.split_whitespace();
            let method = words.next().unwrap_or("").to_string();
            let path = words.next().unwrap_or("").to_string();
            let header = |name: &str| {
                head.lines().skip(1).find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    key.trim()
                        .eq_ignore_ascii_case(name)
                        .then(|| value.trim().to_string())
                })
            };
            let mut objects = objects.lock().expect("objects");
            let stored_etag = objects.get(&path).map(|(etag, _)| etag.clone());
            let if_match_fails =
                header("If-Match").is_some_and(|wanted| Some(wanted) != stored_etag);
            let (status, etag, reply_body) = match method.as_str() {
                "GET" => match objects.get(&path) {
                    Some((etag, text)) => ("200 OK", Some(etag.clone()), text.clone()),
                    None => ("404 Not Found", None, String::new()),
                },
                "PUT" if header("If-None-Match").is_some() && stored_etag.is_some() => {
                    ("412 Precondition Failed", None, String::new())
                }
                "PUT" if if_match_fails => ("412 Precondition Failed", None, String::new()),
                "PUT" => {
                    next_etag += 1;
                    let etag = format!("\"e{next_etag}\"");
                    objects.insert(path, (etag.clone(), body));
                    ("201 Created", Some(etag), String::new())
                }
                "DELETE" if stored_etag.is_none() => ("404 Not Found", None, String::new()),
                "DELETE" if if_match_fails => ("412 Precondition Failed", None, String::new()),
                "DELETE" => {
                    objects.remove(&path);
                    ("204 No Content", None, String::new())
                }
                _ => ("405 Method Not Allowed", None, String::new()),
            };
            drop(objects);
            let etag_line = etag
                .map(|etag| format!("ETag: {etag}\r\n"))
                .unwrap_or_default();
            let reply = format!(
                "HTTP/1.1 {status}\r\n{etag_line}Content-Length: {}\r\nConnection: close\r\n\r\n{reply_body}",
                reply_body.len()
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    base
}

/// The request head (request line and headers) and body.
fn read_request(stream: &mut std::net::TcpStream) -> (String, String) {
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
    let body = String::from_utf8_lossy(&raw[(head_end + 4).min(raw.len())..]).to_string();
    (head, body)
}

/// The event as the **InvitationCalendar** holds it after the owner accepted: `SEQUENCE:1`,
/// 2026-12-15 09:00–09:30 UTC.
const STORED_ACCEPTED: &str = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:1\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:Agenda\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

/// An **Invitation** mail for `UID:inv-1@example.com`; the owner's `ATTENDEE` carries no answer.
fn invitation_mail(
    method: &str,
    sequence: u32,
    description: &str,
    start: &str,
    end: &str,
) -> String {
    format!(
        "Content-Type: text/calendar; method={method}\r\n\r\n\
BEGIN:VCALENDAR\r\n\
METHOD:{method}\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:{sequence}\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner:mailto:owner@example.com\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:{description}\r\n\
DTSTART:{start}\r\n\
DTEND:{end}\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    )
}

/// A Hub whose **InvitationCalendar** «Arbeit» lives on a CalDAV server holding `stored` at
/// `OBJECT_PATH`.
fn hub_with_stored_event(stored: &str) -> (InvitationHub, CalDavObjects) {
    let objects: CalDavObjects = Arc::new(Mutex::new(HashMap::from([(
        OBJECT_PATH.to_string(),
        ("\"e1\"".to_string(), stored.to_string()),
    )])));
    let base = spawn_caldav_store(objects.clone());
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");
    (setup, objects)
}

fn stored_text(objects: &CalDavObjects) -> Option<String> {
    objects
        .lock()
        .expect("objects")
        .get(OBJECT_PATH)
        .map(|(_, text)| text.clone())
}

#[test]
fn a_higher_sequence_with_a_new_start_time_updates_the_event_and_reopens_the_answer() {
    let (mut setup, objects) = hub_with_stored_event(STORED_ACCEPTED);
    let update = invitation_mail(
        "REQUEST",
        2,
        "Agenda",
        "20261215T100000Z",
        "20261215T103000Z",
    );

    sync_invitations(&mut setup.hub, &inbox_with(&[(7, &update)]));

    assert_eq!(
        stored_text(&objects).as_deref(),
        Some(
            "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:2\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:Agenda\r\n\
DTSTART:20261215T100000Z\r\n\
DTEND:20261215T103000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
        )
    );
}

#[test]
fn a_change_to_the_description_alone_keeps_the_owners_answer() {
    let (mut setup, objects) = hub_with_stored_event(STORED_ACCEPTED);
    let update = invitation_mail(
        "REQUEST",
        2,
        "Agenda mit Budget",
        "20261215T090000Z",
        "20261215T093000Z",
    );

    sync_invitations(&mut setup.hub, &inbox_with(&[(7, &update)]));

    assert_eq!(
        stored_text(&objects).as_deref(),
        Some(
            "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:2\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:Agenda mit Budget\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
        )
    );
}

#[test]
fn an_invitation_with_a_lower_sequence_changes_nothing() {
    let (mut setup, objects) = hub_with_stored_event(STORED_ACCEPTED);
    let outdated = invitation_mail(
        "REQUEST",
        0,
        "Alte Agenda",
        "20261215T080000Z",
        "20261215T083000Z",
    );

    sync_invitations(&mut setup.hub, &inbox_with(&[(7, &outdated)]));

    assert_eq!(stored_text(&objects).as_deref(), Some(STORED_ACCEPTED));
}

#[test]
fn a_cancel_with_that_uid_removes_the_event_from_the_invitation_calendar() {
    let (mut setup, objects) = hub_with_stored_event(STORED_ACCEPTED);
    let cancel = invitation_mail(
        "CANCEL",
        2,
        "Agenda",
        "20261215T090000Z",
        "20261215T093000Z",
    );

    sync_invitations(&mut setup.hub, &inbox_with(&[(7, &cancel)]));

    assert_eq!(stored_text(&objects), None);
}

#[test]
fn a_cancel_for_a_uid_the_calendar_does_not_hold_does_nothing() {
    let objects: CalDavObjects = Arc::new(Mutex::new(HashMap::new()));
    let base = spawn_caldav_store(objects.clone());
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");
    let cancel = invitation_mail(
        "CANCEL",
        2,
        "Agenda",
        "20261215T090000Z",
        "20261215T093000Z",
    );

    sync_invitations(&mut setup.hub, &inbox_with(&[(7, &cancel)]));

    assert_eq!(
        setup.hub.settings_mail_source_status(&setup.mail_source_id),
        None
    );
}
