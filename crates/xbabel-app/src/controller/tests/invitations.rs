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
    spawn_caldav_answering(|_| "201 Created")
}

/// A CalDAV server that answers request `n` (from 0) with `status(n)` and reports each one.
fn spawn_caldav_answering(status: fn(usize) -> &'static str) -> (String, mpsc::Receiver<SeenPut>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind caldav mock");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (sender, seen) = mpsc::channel();
    std::thread::spawn(move || {
        for (index, stream) in listener.incoming().enumerate() {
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
            let reply = format!(
                "HTTP/1.1 {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                status(index)
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (base, seen)
}

pub(super) struct InvitationHub {
    pub(super) hub: HubController,
    pub(super) mail_source_id: String,
    pub(super) calendar_source_id: String,
}

/// A Hub with the IMAP **MailSource** owner@example.com and an iCloud CalDAV **Account** with
/// the calendar «Arbeit» at `calendar_url`.
pub(super) fn hub_with_inbox_and_caldav(calendar_url: String) -> InvitationHub {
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

pub(super) fn inbox_with(mails: &[(u32, &str)]) -> FakeImapMailbox {
    let sent: Vec<(u32, i64, String)> = mails
        .iter()
        .map(|(uid, raw_mime)| (*uid, NOW - 3_600, (*raw_mime).to_string()))
        .collect();
    inbox_sent(&sent)
}

/// An INBOX whose mails were sent at the given times.
fn inbox_sent(mails: &[(u32, i64, String)]) -> FakeImapMailbox {
    FakeImapMailbox {
        calendar_mails: mails
            .iter()
            .map(|(uid, sent_at_epoch_secs, raw_mime)| FakeCalendarMail {
                uid: *uid,
                sent_at_epoch_secs: *sent_at_epoch_secs,
                raw_mime: raw_mime.clone(),
            })
            .collect(),
        ..FakeImapMailbox::default()
    }
}

/// A mail inviting to a 30-minute event on 2026-12-15 09:00 UTC with iCal UID `uid`.
fn future_invitation_mail(uid: &str) -> String {
    format!(
        "Content-Type: text/calendar; method=REQUEST\r\n\r\n\
BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:{uid}\r\n\
ATTENDEE:mailto:owner@example.com\r\nSUMMARY:Termin\r\n\
DTSTART:20261215T090000Z\r\nDTEND:20261215T093000Z\r\n\
END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

fn written_uids(outcomes: &[InvitationScanOutcome]) -> Vec<String> {
    outcomes
        .iter()
        .flat_map(|outcome| outcome.written.iter().map(|write| write.uid.clone()))
        .collect()
}

/// One sync as the shell runs it, with `inbox` standing in for the IMAP server.
pub(super) fn sync_invitations(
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
    hub.apply_mail_sync(xbabel_mail::FetchedPersonMail::default(), NOW);
    hub.apply_invitation_scans(outcomes.clone());
    hub.apply_calendar_sync(Default::default(), NOW)
        .expect("calendar half");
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

#[test]
fn a_series_whose_later_occurrences_are_ahead_is_written() {
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");
    // Weekly from 2026-12-01, ten times: the first is over, nine are ahead of `NOW`.
    let series_mail = ENDED_INVITATION_MAIL.replace(
        "DTEND:20261201T093000Z\r\n",
        "DTEND:20261201T093000Z\r\nRRULE:FREQ=WEEKLY;COUNT=10\r\n",
    );

    let outcomes = sync_invitations(&mut setup.hub, &inbox_with(&[(8, &series_mail)]));

    assert_eq!(
        written_uids(&outcomes),
        vec!["inv-old@example.com".to_string()]
    );
}

#[test]
fn turning_the_assignment_on_searches_the_last_thirty_days() {
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");
    let inbox = inbox_sent(&[
        (
            5,
            NOW - 31 * 86_400,
            future_invitation_mail("inv-31-days@example.com"),
        ),
        (
            6,
            NOW - 29 * 86_400,
            future_invitation_mail("inv-29-days@example.com"),
        ),
    ]);

    let outcomes = sync_invitations(&mut setup.hub, &inbox);

    assert_eq!(written_uids(&outcomes), vec!["inv-29-days@example.com"]);
}

#[test]
fn a_later_sync_reads_only_mail_that_arrived_since() {
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");
    let first = inbox_sent(&[(7, NOW - 3_600, future_invitation_mail("inv-a@example.com"))]);
    sync_invitations(&mut setup.hub, &first);
    let later = inbox_sent(&[
        (7, NOW - 3_600, future_invitation_mail("inv-a@example.com")),
        (9, NOW - 60, future_invitation_mail("inv-b@example.com")),
    ]);

    let outcomes = sync_invitations(&mut setup.hub, &later);

    assert_eq!(written_uids(&outcomes), vec!["inv-b@example.com"]);
}

#[test]
fn turning_the_assignment_on_again_searches_the_last_thirty_days_again() {
    let (base, _seen) = spawn_caldav();
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    let calendar = Some(setup.calendar_source_id.clone());
    setup
        .hub
        .set_mail_invitation_calendar(&setup.mail_source_id, calendar.clone())
        .expect("assign");
    let inbox = inbox_sent(&[(7, NOW - 3_600, future_invitation_mail("inv-a@example.com"))]);
    sync_invitations(&mut setup.hub, &inbox);
    setup
        .hub
        .set_mail_invitation_calendar(&setup.mail_source_id, None)
        .expect("off");
    setup
        .hub
        .set_mail_invitation_calendar(&setup.mail_source_id, calendar)
        .expect("on again");

    let outcomes = sync_invitations(&mut setup.hub, &inbox);

    assert_eq!(written_uids(&outcomes), vec!["inv-a@example.com"]);
}

#[test]
fn an_invitation_whose_write_failed_is_read_again_by_the_next_sync() {
    let (base, _seen) = spawn_caldav_answering(|index| {
        if index == 0 {
            "500 Internal Server Error"
        } else {
            "201 Created"
        }
    });
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");
    let inbox = inbox_sent(&[(7, NOW - 3_600, future_invitation_mail("inv-a@example.com"))]);
    sync_invitations(&mut setup.hub, &inbox);

    let outcomes = sync_invitations(&mut setup.hub, &inbox);

    assert_eq!(written_uids(&outcomes), vec!["inv-a@example.com"]);
}

#[test]
fn a_failed_invitation_write_shows_on_the_mail_source_row() {
    let (base, _seen) = spawn_caldav_answering(|_| "500 Internal Server Error");
    let mut setup = hub_with_inbox_and_caldav(format!("{base}/cal/arbeit/"));
    setup
        .hub
        .set_mail_invitation_calendar(
            &setup.mail_source_id,
            Some(setup.calendar_source_id.clone()),
        )
        .expect("assign");
    let inbox = inbox_sent(&[(7, NOW - 3_600, future_invitation_mail("inv-a@example.com"))]);

    sync_invitations(&mut setup.hub, &inbox);

    assert_eq!(
        setup.hub.settings_mail_source_status(&setup.mail_source_id),
        Some("CalDAV PUT HTTP 500".to_string())
    );
}
