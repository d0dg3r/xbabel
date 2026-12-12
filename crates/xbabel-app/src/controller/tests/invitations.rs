//! A sync writes new **Invitation**s of an IMAP **MailSource** into its **InvitationCalendar**
//! (account-calendars 06). The shell runs the same three steps: `begin_hub_sync`, then
//! `run_invitation_scans` in the background, then `apply_invitation_scans`.

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;
use xbabel_mail::{FakeCalendarMail, FakeImapMailbox, InvitationScanOutcome};
use xbabel_store::InMemorySecretStore;

/// 2026-12-12 08:00 UTC. The invitation below starts 2026-12-15 09:00 UTC.
const NOW: i64 = 1_797_062_400;

/// A Teams invitation mail: one `text/calendar` part, 7bit.
const INVITATION_MAIL: &str = "From: organizer@example.com\r\n\
To: owner@example.com\r\n\
Subject: Planung\r\n\
MIME-Version: 1.0\r\n\
Content-Type: text/calendar; charset=utf-8; method=REQUEST\r\n\
Content-Transfer-Encoding: 7bit\r\n\
\r\n\
BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:0\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE:mailto:owner@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:Agenda\r\n\
LOCATION:Raum 1\r\n\
X-MICROSOFT-SKYPETEAMSMEETINGURL:https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

/// One HTTP request the CalDAV mock saw: request line and body.
struct SeenPut {
    request_line: String,
    body: String,
}

/// A CalDAV server that answers `201 Created` to every request and reports each one.
fn spawn_caldav() -> (String, mpsc::Receiver<SeenPut>) {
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
            let request_line = head.lines().next().unwrap_or("").to_string();
            sender.send(SeenPut { request_line, body }).ok();
            let _ = stream.write_all(
                b"HTTP/1.1 201 Created\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });
    (base, seen)
}

struct InvitationHub {
    hub: HubController,
    mail_source_id: String,
    calendar_source_id: String,
}

/// A Hub with the IMAP **MailSource** owner@example.com and an iCloud CalDAV **Account** with
/// the calendar «Arbeit» at `calendar_url`.
fn hub_with_inbox_and_caldav(calendar_url: String) -> InvitationHub {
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
    let calendar_source_id = hub
        .add_caldav_sources(
            "iCloud",
            "owner@example.com",
            "app-password",
            ContextKind::Personal,
            vec![crate::controller::DiscoveredCalendar {
                name: "Arbeit".into(),
                url: calendar_url,
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav")
        .remove(0);
    InvitationHub {
        hub,
        mail_source_id,
        calendar_source_id,
    }
}

fn inbox_with(mails: &[(u32, &str)]) -> FakeImapMailbox {
    FakeImapMailbox {
        calendar_mails: mails
            .iter()
            .map(|(uid, raw_mime)| FakeCalendarMail {
                uid: *uid,
                sent_at_epoch_secs: NOW - 3_600,
                raw_mime: (*raw_mime).to_string(),
            })
            .collect(),
        ..FakeImapMailbox::default()
    }
}

/// One sync as the shell runs it, with `inbox` standing in for the IMAP server.
fn sync_invitations(
    hub: &mut HubController,
    inbox: &FakeImapMailbox,
) -> Vec<InvitationScanOutcome> {
    let start = hub.begin_hub_sync(NOW).expect("sync starts");
    let outcomes = xbabel_mail::run_invitation_scans(
        &start.invitation_scans,
        hub.secrets_mut(),
        start.now_epoch_secs,
        Some(inbox),
    );
    hub.apply_invitation_scans(outcomes.clone());
    outcomes
}

#[test]
fn a_sync_writes_a_new_invitation_into_the_invitation_calendar() {
    let (base, seen) = spawn_caldav();
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");

    sync_invitations(&mut setup.hub, &inbox_with(&[(7, INVITATION_MAIL)]));

    let put = seen.recv_timeout(Duration::from_secs(5)).expect("one PUT");
    assert_eq!(
        put.request_line,
        "PUT /cal/arbeit/inv-1-example-com.ics HTTP/1.1"
    );
    assert_eq!(
        put.body,
        "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:0\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:Agenda\r\n\
LOCATION:Raum 1\r\n\
X-MICROSOFT-SKYPETEAMSMEETINGURL:https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    );
}

#[test]
fn a_mail_source_without_an_invitation_calendar_writes_nothing() {
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));

    let outcomes = sync_invitations(&mut setup.hub, &inbox_with(&[(7, INVITATION_MAIL)]));

    assert_eq!(outcomes, Vec::new());
}

/// An invitation to 2026-12-01 09:00–09:30 UTC: over before `NOW`.
const ENDED_INVITATION_MAIL: &str = "Subject: Rückblick\r\n\
Content-Type: text/calendar; charset=utf-8; method=REQUEST\r\n\
\r\n\
BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
BEGIN:VEVENT\r\n\
UID:inv-old@example.com\r\n\
ORGANIZER:mailto:organizer@example.com\r\n\
ATTENDEE:mailto:owner@example.com\r\n\
SUMMARY:Rückblick\r\n\
DTSTART:20261201T090000Z\r\n\
DTEND:20261201T093000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn an_invitation_whose_event_has_ended_is_skipped() {
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");

    let outcomes = sync_invitations(&mut setup.hub, &inbox_with(&[(8, ENDED_INVITATION_MAIL)]));

    assert_eq!(outcomes[0].written, Vec::new());
}
