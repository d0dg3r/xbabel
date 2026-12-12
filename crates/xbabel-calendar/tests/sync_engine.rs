use chrono::{TimeZone, Utc};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use xbabel_calendar::caldav::CalDavEventWrite;
use xbabel_calendar::sync::{
    SYNC_INTERVAL_SECS, calendar_provider, rsvp_on_source, sync_calendar_sources,
    write_event_to_source,
};
use xbabel_core::{
    AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, EventCache,
    InMemorySecretStore, ProviderError, RsvpStatus, SecretStore, UnifiedEvent,
};

struct RecordingEventCache {
    events: Vec<UnifiedEvent>,
}

impl EventCache for RecordingEventCache {
    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), ProviderError> {
        self.events.push(event.clone());
        Ok(())
    }
}

fn spawn_sync_mock(max_requests: usize) -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let addr = listener.local_addr().expect("local addr");
    let count = Arc::new(AtomicUsize::new(0));

    let handle = std::thread::spawn(move || {
        while count.load(Ordering::SeqCst) < max_requests {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            count.fetch_add(1, Ordering::SeqCst);

            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let first = req.lines().next().unwrap_or("");
            let path = first.split_whitespace().nth(1).unwrap_or("/");

            let (status, line, body) = if path == "/caldav/work/" {
                (
                    207,
                    "Multi-Status",
                    r#"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:response>
    <d:href>/caldav/work/ev-shared.ics</d:href>
    <d:propstat><d:prop><d:getetag>"e1"</d:getetag>
      <c:calendar-data>BEGIN:VCALENDAR
VERSION:2.0
BEGIN:VEVENT
UID:shared-uid@xbabel
SUMMARY:Cross-Calendar Sync
DTSTART:20261202T140000Z
DTEND:20261202T150000Z
LOCATION:https://meet.jit.si/xbabel-sync
END:VEVENT
END:VCALENDAR</c:calendar-data>
    </d:prop></d:propstat>
  </d:response>
</d:multistatus>"#,
                )
            } else if path == "/holidays.ics" {
                (
                    200,
                    "OK",
                    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:shared-uid@xbabel\r\nSUMMARY:Cross-Calendar Sync\r\nDTSTART:20261202T140000Z\r\nDTEND:20261202T150000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
                )
            } else {
                (500, "Internal Server Error", "upstream error")
            };

            let resp = format!(
                "HTTP/1.1 {status} {line}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    (format!("http://{addr}"), handle)
}

#[test]
fn lists_ics_feed_events_through_calendar_provider() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let addr = listener.local_addr().expect("local addr");
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        let body = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:holiday-1\r\nSUMMARY:Holiday\r\nDTSTART:20261202T140000Z\r\nDTEND:20261202T150000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    });

    let source = CalendarSourceConfig {
        id: "src-ics".into(),
        account_id: AccountId("acc-holidays".into()),
        kind: CalendarSourceKind::IcsFeed,
        context: ContextKind::Personal,
        name: "Holidays".into(),
        color_hex: "#2DD4BF".into(),
        enabled: true,
        writable: false,
        url: format!("http://{addr}/holidays.ics"),
        username: None,
    };
    let secrets = InMemorySecretStore::default();
    let provider = calendar_provider(&source, &secrets);
    assert_eq!(provider.account_id().0, "acc-holidays");

    let from = Utc
        .with_ymd_and_hms(2026, 11, 1, 0, 0, 0)
        .unwrap()
        .timestamp();
    let to = Utc
        .with_ymd_and_hms(2027, 1, 1, 0, 0, 0)
        .unwrap()
        .timestamp();
    let events = provider.list_events(from, to).expect("list events");
    handle.join().expect("mock join");

    assert_eq!(events.len(), 1);
    assert_eq!(events[0].title, "Holiday");
    assert!(events[0].read_only);
}

#[test]
fn syncs_enabled_sources_into_event_cache_skips_disabled_and_guards_read_only() {
    assert_eq!(SYNC_INTERVAL_SECS, 300);

    let (base, handle) = spawn_sync_mock(3);
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret("caldav:acc-work", "pw")
        .expect("set secret");

    let caldav_src = CalendarSourceConfig {
        id: "src-caldav".into(),
        account_id: AccountId("acc-work".into()),
        kind: CalendarSourceKind::CalDav,
        context: ContextKind::Work,
        name: "Work CalDAV".into(),
        color_hex: "#F5C542".into(),
        enabled: true,
        writable: true,
        url: format!("{base}/caldav/work/"),
        username: Some("joe".into()),
    };
    let ics_src = CalendarSourceConfig {
        id: "src-ics".into(),
        account_id: AccountId("acc-holidays".into()),
        kind: CalendarSourceKind::IcsFeed,
        context: ContextKind::Personal,
        name: "Holidays ICS".into(),
        color_hex: "#2DD4BF".into(),
        enabled: true,
        writable: false,
        url: format!("{base}/holidays.ics"),
        username: None,
    };
    let disabled_src = CalendarSourceConfig {
        id: "src-disabled".into(),
        account_id: AccountId("acc-disabled".into()),
        kind: CalendarSourceKind::IcsFeed,
        context: ContextKind::Personal,
        name: "Disabled ICS".into(),
        color_hex: "#94A3B8".into(),
        enabled: false,
        writable: false,
        url: format!("{base}/disabled.ics"),
        username: None,
    };
    let broken_src = CalendarSourceConfig {
        id: "src-broken".into(),
        account_id: AccountId("acc-broken".into()),
        kind: CalendarSourceKind::IcsFeed,
        context: ContextKind::Work,
        name: "Broken ICS".into(),
        color_hex: "#EF4444".into(),
        enabled: true,
        writable: false,
        url: format!("{base}/broken.ics"),
        username: None,
    };

    let sources = vec![caldav_src, ics_src.clone(), disabled_src, broken_src];
    let mut cache = RecordingEventCache { events: Vec::new() };
    let now = Utc
        .with_ymd_and_hms(2026, 11, 30, 12, 0, 0)
        .unwrap()
        .timestamp();

    let report = sync_calendar_sources(&sources, &secrets, &mut cache, now).expect("run sync");
    handle.join().expect("mock join");

    assert_eq!(report.synced_sources, 2);
    assert_eq!(report.upserted_events, 1);
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].source_id, "src-broken");

    assert_eq!(cache.events.len(), 1);
    assert_eq!(cache.events[0].title, "Cross-Calendar Sync");
    assert_eq!(cache.events[0].source_accounts.len(), 2);
    assert!(!cache.events[0].read_only);

    // Read-only guard rejects writes/RSVPs to ICS sources cleanly.
    let err = write_event_to_source(
        &ics_src,
        &secrets,
        &CalDavEventWrite {
            uid: "x".into(),
            title: "Blocked".into(),
            start_epoch_secs: now,
            end_epoch_secs: now + 3600,
            description: None,
            location: None,
            attendee_email: None,
            rsvp_status: None,
            remote_href: None,
            rrule: None,
            recurrence_id_epoch_secs: None,
        },
    )
    .expect_err("ics write must fail");
    assert!(err.to_lowercase().contains("read-only"));

    let rsvp_err = rsvp_on_source(
        &ics_src,
        &secrets,
        "uid",
        "joe@example.com",
        RsvpStatus::Accepted,
        None,
    )
    .expect_err("ics rsvp must fail");
    assert!(rsvp_err.to_lowercase().contains("read-only"));
}

/// One ICS feed source served once from a local socket with `body`.
fn feed_source_serving(body: &'static str) -> (CalendarSourceConfig, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let addr = listener.local_addr().expect("local addr");
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    });
    let source = CalendarSourceConfig {
        id: "src-ics".into(),
        account_id: AccountId("acc-feed".into()),
        kind: CalendarSourceKind::IcsFeed,
        context: ContextKind::Personal,
        name: "Feed".into(),
        color_hex: "#2DD4BF".into(),
        enabled: true,
        writable: false,
        url: format!("http://{addr}/feed.ics"),
        username: None,
    };
    (source, handle)
}

const INVITED_FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:plan@example.com\r\nSUMMARY:Planung\r\nDTSTART:20261215T090000Z\r\nDTEND:20261215T093000Z\r\nORGANIZER:mailto:organizer@example.com\r\nATTENDEE:mailto:owner@example.com\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn a_fetched_event_keeps_its_attendee_addresses_through_the_sync() {
    let (source, handle) = feed_source_serving(INVITED_FEED);
    let now = Utc
        .with_ymd_and_hms(2026, 12, 12, 8, 0, 0)
        .unwrap()
        .timestamp();
    let fetched = xbabel_calendar::sync::fetch_all_enabled_sources(
        &[source],
        &InMemorySecretStore::default(),
        now,
    );
    handle.join().expect("mock join");

    assert_eq!(
        fetched.events[0].attendee_addresses,
        vec!["owner@example.com".to_string()]
    );
}

#[test]
fn a_fetched_event_keeps_its_organizer_address_through_the_sync() {
    let (source, handle) = feed_source_serving(INVITED_FEED);
    let now = Utc
        .with_ymd_and_hms(2026, 12, 12, 8, 0, 0)
        .unwrap()
        .timestamp();
    let fetched = xbabel_calendar::sync::fetch_all_enabled_sources(
        &[source],
        &InMemorySecretStore::default(),
        now,
    );
    handle.join().expect("mock join");

    assert_eq!(
        fetched.events[0].organizer_address.as_deref(),
        Some("organizer@example.com")
    );
}

#[test]
fn the_fetch_names_only_the_sources_it_fetched_without_error() {
    let (feed, handle) = feed_source_serving(INVITED_FEED);
    let broken = CalendarSourceConfig {
        id: "src-broken".into(),
        url: "http://127.0.0.1:9/broken.ics".into(),
        ..feed.clone()
    };
    let switched_off = CalendarSourceConfig {
        id: "src-off".into(),
        enabled: false,
        ..feed.clone()
    };
    let now = Utc
        .with_ymd_and_hms(2026, 12, 12, 8, 0, 0)
        .unwrap()
        .timestamp();
    let fetched = xbabel_calendar::sync::fetch_all_enabled_sources(
        &[feed, broken, switched_off],
        &InMemorySecretStore::default(),
        now,
    );
    handle.join().expect("mock join");

    assert_eq!(fetched.synced_source_ids, vec!["src-ics".to_string()]);
}

#[test]
fn the_fetch_carries_the_window_it_asked_its_sources_for() {
    let now = Utc
        .with_ymd_and_hms(2026, 12, 12, 8, 0, 0)
        .unwrap()
        .timestamp();
    let fetched =
        xbabel_calendar::sync::fetch_all_enabled_sources(&[], &InMemorySecretStore::default(), now);

    let thirty_days_before = Utc
        .with_ymd_and_hms(2026, 11, 12, 8, 0, 0)
        .unwrap()
        .timestamp();
    let ninety_days_after = Utc
        .with_ymd_and_hms(2027, 3, 12, 8, 0, 0)
        .unwrap()
        .timestamp();
    assert_eq!(fetched.window, (thirty_days_before, ninety_days_after));
}

#[test]
fn an_outlook_source_without_a_graph_token_is_not_named_as_fetched() {
    let outlook = CalendarSourceConfig {
        id: "src-outlook".into(),
        account_id: AccountId("teams-1".into()),
        kind: CalendarSourceKind::OutlookTeams,
        context: ContextKind::Work,
        name: "Kalender".into(),
        color_hex: "#6264A7".into(),
        enabled: true,
        writable: true,
        url: "http://127.0.0.1:9/v1.0/me/calendars/cal-1".into(),
        username: None,
    };
    let now = Utc
        .with_ymd_and_hms(2026, 12, 12, 8, 0, 0)
        .unwrap()
        .timestamp();
    let fetched = xbabel_calendar::sync::fetch_all_enabled_sources(
        &[outlook],
        &InMemorySecretStore::default(),
        now,
    );

    assert!(fetched.synced_source_ids.is_empty());
}
