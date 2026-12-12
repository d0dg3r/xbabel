//! Answering an **Invitation** event (account-calendars 08): Accept and Maybe change only the
//! owner's own `ATTENDEE` in the **InvitationCalendar**, Decline removes the event there.

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;
use xbabel_core::RsvpStatus;
use xbabel_store::InMemorySecretStore;

/// The **Invitation** as the **InvitationCalendar** stores it: the owner's answer still open.
const STORED_INVITATION: &str = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:0\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

/// One request the CalDAV mock saw.
struct Seen {
    request_line: String,
    if_match: Option<String>,
    body: String,
}

/// A CalDAV server: GET answers `STORED_INVITATION` with ETag `"etag-1"`, PUT and DELETE
/// answer `204`. Every request is reported.
fn spawn_caldav() -> (String, mpsc::Receiver<Seen>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind caldav mock");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (sender, seen) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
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
            let header = |wanted: &str| {
                head.lines().skip(1).find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.trim()
                        .eq_ignore_ascii_case(wanted)
                        .then(|| value.trim().to_string())
                })
            };
            let length = header("content-length")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0);
            while raw.len() < head_end + 4 + length {
                let n = stream.read(&mut chunk).unwrap_or(0);
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&chunk[..n]);
            }
            let body = String::from_utf8_lossy(&raw[(head_end + 4).min(raw.len())..]).to_string();
            let request_line = head.lines().next().unwrap_or("").to_string();
            let reply = if request_line.starts_with("GET ") {
                format!(
                    "HTTP/1.1 200 OK\r\nETag: \"etag-1\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{STORED_INVITATION}",
                    STORED_INVITATION.len()
                )
            } else {
                "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()
            };
            sender
                .send(Seen {
                    request_line,
                    if_match: header("if-match"),
                    body,
                })
                .ok();
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (base, seen)
}

struct InvitationHub {
    hub: HubController,
    invitation_calendar_id: String,
}

/// A Hub with the IMAP **MailSource** owner@example.com whose **InvitationCalendar** is the
/// Nextcloud calendar «Einladungen» at `calendar_url`. The CalDAV login is `joe`, not the
/// mail address.
fn hub_with_invitation_calendar(calendar_url: String) -> InvitationHub {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let mail_source_id = hub
        .add_imap_mail_source(
            "Postfach",
            "imap.example.com",
            "owner@example.com",
            "s3cret",
            ContextKind::Personal,
            Some(993),
        )
        .expect("imap");
    let invitation_calendar_id = hub
        .add_caldav_sources(
            "Nextcloud",
            "joe",
            "app-password",
            ContextKind::Personal,
            vec![crate::controller::DiscoveredCalendar {
                name: "Einladungen".into(),
                url: calendar_url,
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav")
        .remove(0);
    hub.set_mail_invitation_calendar(&mail_source_id, Some(invitation_calendar_id.clone()))
        .expect("assign");
    InvitationHub {
        hub,
        invitation_calendar_id,
    }
}

/// The **Invitation** event as the calendar fetch of the **InvitationCalendar** stores it.
fn invitation_event(source_id: &str, remote_href: String) -> UnifiedEvent {
    UnifiedEvent {
        id: "ev-inv-1".into(),
        ical_uid: Some("inv-1@example.com".into()),
        title: "Planung".into(),
        start_epoch_secs: 1_797_325_200,
        end_epoch_secs: 1_797_327_000,
        source_ids: vec![source_id.to_string()],
        remote_href: Some(remote_href),
        etag: Some("\"etag-1\"".into()),
        organizer_address: Some("organizer@example.com".into()),
        attendee_addresses: vec!["owner@example.com".into(), "bob@example.com".into()],
        ..UnifiedEvent::default()
    }
}

/// Stores `event` as a sync would and selects it in the inspector.
fn store_and_select(hub: &mut HubController, event: UnifiedEvent) {
    hub.store.upsert_unified_event(&event).expect("store event");
    hub.refresh_from_store().expect("refresh");
    hub.select_event(&event.id);
}

fn next_request(seen: &mpsc::Receiver<Seen>) -> Seen {
    seen.recv_timeout(Duration::from_secs(5))
        .expect("a CalDAV request")
}

#[test]
fn accepting_an_invitation_sets_the_owners_partstat_in_the_invitation_calendar() {
    let (base, seen) = spawn_caldav();
    let mut setup = hub_with_invitation_calendar(format!("{base}/cal/einladungen/"));
    let href = format!("{base}/cal/einladungen/inv-1-example-com.ics");
    store_and_select(
        &mut setup.hub,
        invitation_event(&setup.invitation_calendar_id, href),
    );

    setup
        .hub
        .rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    let _get = next_request(&seen);
    let put = next_request(&seen);
    assert_eq!(
        put.request_line,
        "PUT /cal/einladungen/inv-1-example-com.ics HTTP/1.1"
    );
    assert!(
        put.body
            .contains("ATTENDEE;CN=Owner;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n"),
        "{}",
        put.body
    );
}
