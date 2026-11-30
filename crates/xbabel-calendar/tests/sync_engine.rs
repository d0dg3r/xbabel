use chrono::{TimeZone, Utc};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use xbabel_calendar::caldav::CalDavEventWrite;
use xbabel_calendar::sync::{
    SYNC_INTERVAL_SECS, rsvp_on_source, sync_calendar_sources, write_event_to_source,
};
use xbabel_core::{AccountId, CalendarSourceKind, ContextKind, RsvpStatus};
use xbabel_store::{
    CalendarSourceConfig, HubConfig, HubStore, InMemorySecretStore, SecretStore, SqliteHubStore,
};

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
fn syncs_window_merges_into_sqlite_skips_disabled_and_guards_read_only() {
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

    let config = HubConfig {
        calendar_sources: vec![caldav_src, ics_src.clone(), disabled_src, broken_src],
        ..HubConfig::default()
    };

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let now = Utc
        .with_ymd_and_hms(2026, 11, 30, 12, 0, 0)
        .unwrap()
        .timestamp();

    let report = sync_calendar_sources(&config, &secrets, &mut store, now).expect("run sync");
    handle.join().expect("mock join");

    assert_eq!(report.synced_sources, 2);
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].source_id, "src-broken");

    // Deduplicated across CalDAV + ICS into 1 UnifiedEvent and searchable via FTS5.
    let hits = store.search_events("Cross-Calendar").expect("fts search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_accounts.len(), 2);
    assert!(!hits[0].read_only);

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
        },
    )
    .expect_err("ics write must fail");
    assert!(err.to_lowercase().contains("read-only"));

    let rsvp_err = rsvp_on_source(
        &ics_src,
        &secrets,
        "uid",
        "Blocked",
        now,
        now + 3600,
        "joe@example.lan",
        RsvpStatus::Accepted,
        None,
    )
    .expect_err("ics rsvp must fail");
    assert!(rsvp_err.to_lowercase().contains("read-only"));
}
