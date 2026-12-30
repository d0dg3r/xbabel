//! Answering an **Invitation** event (account-calendars 08): Accept and Maybe change only the
//! owner's own `ATTENDEE` in the **InvitationCalendar**, Decline removes the event there.

use super::event_answer::answer_selected_event;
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
pub(super) struct Seen {
    request_line: String,
    if_match: Option<String>,
    pub(super) body: String,
}

/// A CalDAV server: GET answers `STORED_INVITATION` with ETag `"etag-1"`, PUT and DELETE
/// answer `204`. Every request is reported.
pub(super) fn spawn_caldav() -> (String, mpsc::Receiver<Seen>) {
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
            // Cursor probes every new local port with `HEAD /`; the Hub never sends one.
            if head.starts_with("HEAD ") {
                continue;
            }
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

pub(super) struct InvitationHub {
    pub(super) hub: HubController,
    pub(super) invitation_calendar_id: String,
}

/// A Hub with the IMAP **MailSource** owner@example.com whose **InvitationCalendar** is the
/// Nextcloud calendar «Einladungen» at `calendar_url`. The CalDAV login is `joe`, not the
/// mail address.
pub(super) fn hub_with_invitation_calendar(calendar_url: String) -> InvitationHub {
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
pub(super) fn invitation_event(source_id: &str, remote_href: String) -> UnifiedEvent {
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
pub(super) fn store_and_select(hub: &mut HubController, event: UnifiedEvent) {
    hub.store.upsert_unified_event(&event).expect("store event");
    hub.refresh_from_store().expect("refresh");
    hub.select_event(&event.id);
}

pub(super) fn next_request(seen: &mpsc::Receiver<Seen>) -> Seen {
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

    answer_selected_event(&mut setup.hub, RsvpStatus::Accepted).expect("accept");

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

#[test]
fn declining_an_invitation_deletes_it_from_the_invitation_calendar() {
    let (base, seen) = spawn_caldav();
    let mut setup = hub_with_invitation_calendar(format!("{base}/cal/einladungen/"));
    let href = format!("{base}/cal/einladungen/inv-1-example-com.ics");
    store_and_select(
        &mut setup.hub,
        invitation_event(&setup.invitation_calendar_id, href),
    );

    answer_selected_event(&mut setup.hub, RsvpStatus::Declined).expect("decline");

    let _get = next_request(&seen);
    let delete = next_request(&seen);
    assert_eq!(
        (delete.request_line.as_str(), delete.if_match.as_deref()),
        (
            "DELETE /cal/einladungen/inv-1-example-com.ics HTTP/1.1",
            Some("\"etag-1\"")
        )
    );
}

#[test]
fn a_declined_invitation_leaves_the_hubs_calendar() {
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_invitation_calendar(format!("{base}/cal/einladungen/"));
    let href = format!("{base}/cal/einladungen/inv-1-example-com.ics");
    store_and_select(
        &mut setup.hub,
        invitation_event(&setup.invitation_calendar_id, href),
    );

    answer_selected_event(&mut setup.hub, RsvpStatus::Declined).expect("decline");

    assert!(
        setup.hub.visible_events().is_empty(),
        "{:?}",
        setup.hub.visible_events()
    );
}

/// The owner organizes the event in the Org calendar «Team» at `org_calendar_url` and is
/// invited to it at owner@example.com: one **UnifiedEvent**, the Org copy met first.
fn merge_with_org_copy(setup: &mut InvitationHub, org_calendar_url: String) -> UnifiedEvent {
    let org_source_id = setup
        .hub
        .add_caldav_sources(
            "Firma",
            "owner@work.example.com",
            "work-password",
            ContextKind::Work,
            vec![crate::controller::DiscoveredCalendar {
                name: "Team".into(),
                url: org_calendar_url.clone(),
                color_hex: "#2DD4BF".into(),
                writable: true,
            }],
        )
        .expect("org caldav")
        .remove(0);
    UnifiedEvent {
        source_ids: vec![org_source_id, setup.invitation_calendar_id.clone()],
        remote_href: Some(format!("{org_calendar_url}planung.ics")),
        organizer_address: Some("owner@work.example.com".into()),
        attendee_addresses: vec!["owner@example.com".into(), "bob@example.com".into()],
        ..invitation_event("", String::new())
    }
}

#[test]
fn accepting_a_merged_invitation_answers_in_the_invitation_calendar_copy() {
    let (org_base, _org_seen) = spawn_caldav();
    let (base, seen) = spawn_caldav();
    let mut setup = hub_with_invitation_calendar(format!("{base}/cal/einladungen/"));
    let merged = merge_with_org_copy(&mut setup, format!("{org_base}/cal/team/"));
    store_and_select(&mut setup.hub, merged);

    answer_selected_event(&mut setup.hub, RsvpStatus::Accepted).expect("accept");

    let _get = next_request(&seen);
    assert_eq!(
        next_request(&seen).request_line,
        "PUT /cal/einladungen/inv-1-example-com.ics HTTP/1.1"
    );
}

#[test]
fn declining_a_merged_invitation_keeps_the_event_in_the_org_calendar_only() {
    let (org_base, _org_seen) = spawn_caldav();
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_invitation_calendar(format!("{base}/cal/einladungen/"));
    let merged = merge_with_org_copy(&mut setup, format!("{org_base}/cal/team/"));
    let org_source_id = merged.source_ids[0].clone();
    store_and_select(&mut setup.hub, merged);

    answer_selected_event(&mut setup.hub, RsvpStatus::Declined).expect("decline");

    let kept: Vec<Vec<String>> = setup
        .hub
        .visible_events()
        .iter()
        .map(|event| event.source_ids.clone())
        .collect();
    assert_eq!(kept, vec![vec![org_source_id]]);
}

/// A Google API: the token endpoint grants a token, every other request answers `204`.
fn spawn_google() -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind google mock");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (sender, seen) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let request_line = String::from_utf8_lossy(&buf[..n])
                .lines()
                .next()
                .unwrap_or("")
                .to_string();
            let reply = if request_line.contains("/token") {
                let body =
                    r#"{"access_token":"ya29.mock","expires_in":3600,"token_type":"Bearer"}"#;
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            } else {
                "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()
            };
            sender.send(request_line).ok();
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (base, seen)
}

#[test]
fn declining_an_invitation_in_a_google_invitation_calendar_deletes_the_event() {
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
    let (base, seen) = spawn_google();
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
    let calendar_id = hub
        .add_google_calendar_sources(
            "Google".into(),
            Some("owner.private@example.com".into()),
            ContextKind::Personal,
            &GoogleOAuthSecret {
                client_id: "cid".into(),
                client_secret: None,
                refresh_token: "rt".into(),
                token_endpoint: Some(format!("{base}/token")),
                granted_at_epoch_secs: None,
                scopes: Vec::new(),
            },
            &base,
            vec![GoogleCalendarInfo {
                id: "primary".into(),
                summary: "Privat".into(),
                primary: true,
                writable: true,
                background_color: None,
            }],
        )
        .expect("google")
        .remove(0)
        .id;
    hub.set_mail_invitation_calendar(&mail_source_id, Some(calendar_id.clone()))
        .expect("assign");
    store_and_select(
        &mut hub,
        invitation_event(
            &calendar_id,
            format!("{base}/calendars/primary/events/g-inv-1"),
        ),
    );

    answer_selected_event(&mut hub, RsvpStatus::Declined).expect("decline");

    let requests: Vec<String> = seen.try_iter().collect();
    assert!(
        requests
            .iter()
            .any(|line| line == "DELETE /calendars/primary/events/g-inv-1 HTTP/1.1"),
        "{requests:?}"
    );
}

/// An **Invitation** that reached the mailbox through an alias: no `ATTENDEE` is the login.
fn invitation_to_an_alias(source_id: &str) -> UnifiedEvent {
    UnifiedEvent {
        attendee_addresses: vec!["team@example.com".into(), "bob@example.com".into()],
        ..invitation_event(source_id, "https://dav.example.com/inv-1.ics".into())
    }
}

#[test]
fn an_invitation_that_does_not_name_the_owner_says_so_in_the_inspector() {
    let mut setup = hub_with_invitation_calendar("https://dav.example.com/cal/".into());
    setup.hub.resolve_interface_language("de");
    store_and_select(
        &mut setup.hub,
        invitation_to_an_alias(&setup.invitation_calendar_id),
    );

    assert_eq!(
        setup
            .hub
            .event_inspector()
            .expect("selected")
            .invitation_note,
        Some("Diese Einladung nennt dich nicht als Teilnehmer")
    );
}

#[test]
fn an_invitation_that_does_not_name_the_owner_offers_no_answer() {
    let mut setup = hub_with_invitation_calendar("https://dav.example.com/cal/".into());
    store_and_select(
        &mut setup.hub,
        invitation_to_an_alias(&setup.invitation_calendar_id),
    );

    assert_eq!(setup.hub.event_inspector().expect("selected").rsvp, vec![]);
}

#[test]
fn an_english_hub_says_the_invitation_does_not_name_you() {
    let mut setup = hub_with_invitation_calendar("https://dav.example.com/cal/".into());
    setup.hub.resolve_interface_language("en");
    store_and_select(
        &mut setup.hub,
        invitation_to_an_alias(&setup.invitation_calendar_id),
    );

    assert_eq!(
        setup
            .hub
            .event_inspector()
            .expect("selected")
            .invitation_note,
        Some("This invitation does not name you as an attendee")
    );
}

#[test]
fn an_event_the_owner_organizes_in_the_invitation_calendar_is_no_invitation() {
    let mut setup = hub_with_invitation_calendar("https://dav.example.com/cal/".into());
    store_and_select(
        &mut setup.hub,
        UnifiedEvent {
            organizer_address: Some("Owner@example.com".into()),
            ..invitation_to_an_alias(&setup.invitation_calendar_id)
        },
    );

    assert_eq!(
        setup
            .hub
            .event_inspector()
            .expect("selected")
            .invitation_note,
        None
    );
}
