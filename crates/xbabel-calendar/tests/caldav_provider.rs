use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use xbabel_calendar::caldav::{
    CalDavEventWrite, CalDavPreset, decline_caldav_event, discover_caldav_sources,
    fetch_caldav_events, put_caldav_event, rsvp_caldav_event,
};
use xbabel_core::{AccountId, CalendarSourceKind, RsvpStatus};

fn spawn_http_mock<F>(max_requests: usize, handler: F) -> (String, std::thread::JoinHandle<()>)
where
    F: Fn(&str, &str, &str) -> (u16, Vec<(&'static str, &'static str)>, String)
        + Send
        + Sync
        + 'static,
{
    spawn_http_mock_with_head(max_requests, move |method, path, _head, body| {
        handler(method, path, body)
    })
}

/// Like `spawn_http_mock`, and the handler also sees the request head (request line + headers).
fn spawn_http_mock_with_head<F>(
    max_requests: usize,
    handler: F,
) -> (String, std::thread::JoinHandle<()>)
where
    F: Fn(&str, &str, &str, &str) -> (u16, Vec<(&'static str, &'static str)>, String)
        + Send
        + Sync
        + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let addr = listener.local_addr().expect("local addr");
    let handler = Arc::new(handler);
    let count = Arc::new(AtomicUsize::new(0));

    let handle = std::thread::spawn(move || {
        while count.load(Ordering::SeqCst) < max_requests {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            count.fetch_add(1, Ordering::SeqCst);

            let mut buf = Vec::new();
            let mut tmp = [0u8; 2048];
            let header_end = loop {
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break pos;
                }
                let n = stream.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break buf.len();
                }
                buf.extend_from_slice(&tmp[..n]);
            };
            let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
            let content_len = head
                .lines()
                .find_map(|line| {
                    let (k, v) = line.split_once(':')?;
                    k.trim()
                        .eq_ignore_ascii_case("content-length")
                        .then(|| v.trim().parse::<usize>().ok())
                        .flatten()
                })
                .unwrap_or(0);
            let mut body_bytes = if buf.len() > header_end + 4 {
                buf[header_end + 4..].to_vec()
            } else {
                Vec::new()
            };
            while body_bytes.len() < content_len {
                let n = stream.read(&mut tmp).unwrap_or(0);
                if n == 0 {
                    break;
                }
                body_bytes.extend_from_slice(&tmp[..n]);
            }
            let body = String::from_utf8_lossy(&body_bytes[..body_bytes.len().min(content_len)])
                .to_string();
            let first_line = head.lines().next().unwrap_or("");
            let mut parts = first_line.split_whitespace();
            let method = parts.next().unwrap_or("GET");
            let path = parts.next().unwrap_or("/");

            let (status, extra_headers, resp_body) = handler(method, path, &head, &body);
            let status_text = match status {
                200 => "OK",
                201 => "Created",
                204 => "No Content",
                207 => "Multi-Status",
                301 => "Moved Permanently",
                500 => "Internal Server Error",
                _ => "OK",
            };
            let mut resp = format!(
                "HTTP/1.1 {status} {status_text}\r\nContent-Length: {}\r\nConnection: close\r\n",
                resp_body.len()
            );
            for (k, v) in extra_headers {
                resp.push_str(&format!("{k}: {v}\r\n"));
            }
            resp.push_str("\r\n");
            resp.push_str(&resp_body);
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    (format!("http://{addr}"), handle)
}

#[test]
fn preset_urls_and_well_known_discovery_find_caldav_calendars() {
    assert_eq!(
        CalDavPreset::AppleIcloud.default_url(),
        "https://caldav.icloud.com"
    );
    assert!(
        CalDavPreset::AppleIcloud
            .guidance_hint()
            .to_lowercase()
            .contains("app")
    );
    assert_eq!(
        CalDavPreset::Nextcloud.normalize_url("https://cloud.example.lan"),
        "https://cloud.example.lan/remote.php/dav"
    );

    let (base, handle) = spawn_http_mock(4, |method, path, body| {
        if method == "PROPFIND" && path == "/.well-known/caldav" {
            return (301, vec![("Location", "/dav/")], String::new());
        }
        if method == "PROPFIND" && path == "/dav/" && body.contains("current-user-principal") {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r#"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:">
  <d:response>
    <d:href>/dav/</d:href>
    <d:propstat>
      <d:prop>
        <d:current-user-principal><d:href>/dav/principals/joe/</d:href></d:current-user-principal>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"#
                    .into(),
            );
        }
        if method == "PROPFIND" && path == "/dav/principals/joe/" {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r#"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:response>
    <d:href>/dav/principals/joe/</d:href>
    <d:propstat>
      <d:prop>
        <c:calendar-home-set><d:href>/dav/calendars/joe/</d:href></c:calendar-home-set>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"#
                    .into(),
            );
        }
        if method == "PROPFIND" && path == "/dav/calendars/joe/" {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r##"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:a="http://apple.com/ns/ical/">
  <d:response>
    <d:href>/dav/calendars/joe/</d:href>
    <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat>
  </d:response>
  <d:response>
    <d:href>/dav/calendars/joe/work/</d:href>
    <d:propstat>
      <d:prop>
        <d:resourcetype><d:collection/><c:calendar/></d:resourcetype>
        <d:displayname>Work</d:displayname>
        <a:calendar-color>#F5C542</a:calendar-color>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"##.into(),
            );
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    let sources = discover_caldav_sources(&base, "joe", "app-pw").expect("discover caldav");
    handle.join().expect("mock join");

    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].name, "Work");
    assert_eq!(sources[0].color_hex, "#F5C542");
    assert!(sources[0].url.ends_with("/dav/calendars/joe/work/"));
}

#[test]
fn fetches_events_via_caldav_report_and_writes_via_put() {
    let (base, handle) = spawn_http_mock(3, |method, path, body| {
        if method == "REPORT" && path == "/dav/calendars/joe/work/" {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r#"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:response>
    <d:href>/dav/calendars/joe/work/ev-1.ics</d:href>
    <d:propstat>
      <d:prop>
        <d:getetag>"etag-1"</d:getetag>
        <c:calendar-data>BEGIN:VCALENDAR
VERSION:2.0
BEGIN:VEVENT
UID:ev-1@xbabel
SUMMARY:Team Sync
DTSTART:20261201T100000Z
DTEND:20261201T110000Z
ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:joe@example.com
END:VEVENT
END:VCALENDAR</c:calendar-data>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"#
                    .into(),
            );
        }
        if method == "PUT" && path == "/dav/calendars/joe/work/new-ev.ics" {
            assert!(body.contains("SUMMARY:Created Call"));
            return (201, vec![("ETag", "\"etag-created\"")], String::new());
        }
        (500, vec![], "boom".into())
    });

    let cal_url = format!("{base}/dav/calendars/joe/work/");
    let records = fetch_caldav_events(
        &cal_url,
        "joe",
        "pw",
        &AccountId("nc".into()),
        "src-nc",
        CalendarSourceKind::CalDav,
        1_760_000_000,
        1_800_000_000,
    )
    .expect("report fetch");

    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Team Sync");
    assert_eq!(records[0].etag.as_deref(), Some("\"etag-1\""));

    let etag_new = put_caldav_event(
        &cal_url,
        "joe",
        "pw",
        &CalDavEventWrite {
            uid: "new-ev".into(),
            title: "Created Call".into(),
            start_epoch_secs: 1_764_583_200,
            end_epoch_secs: 1_764_586_800,
            description: None,
            location: Some("https://meet.jit.si/xbabel-new".into()),
            attendee_email: None,
            rsvp_status: None,
            remote_href: None,
            rrule: None,
            recurrence_id_epoch_secs: None,
        },
    )
    .expect("put event");
    assert_eq!(etag_new.as_deref(), Some("\"etag-created\""));

    // 3rd request returns HTTP 500 -> surfaces clean error
    let err = fetch_caldav_events(
        &format!("{base}/broken/"),
        "joe",
        "pw",
        &AccountId("nc".into()),
        "src-nc",
        CalendarSourceKind::CalDav,
        0,
        100,
    )
    .expect_err("500 should error");
    assert!(err.contains("500"));

    handle.join().expect("mock join");
}

#[test]
fn falls_back_from_well_known_401_to_base_url_for_icloud_style_discovery() {
    let (base, handle) = spawn_http_mock(4, |method, path, body| {
        if method == "PROPFIND" && path == "/.well-known/caldav" {
            return (401, vec![], "Unauthorized".into());
        }
        if method == "PROPFIND" && path == "/" && body.contains("current-user-principal") {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r#"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:">
  <d:response>
    <d:href>/</d:href>
    <d:propstat>
      <d:prop>
        <d:current-user-principal><d:href>/12345/principal/</d:href></d:current-user-principal>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"#
                    .into(),
            );
        }
        if method == "PROPFIND" && path == "/12345/principal/" {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r#"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:response>
    <d:href>/12345/principal/</d:href>
    <d:propstat>
      <d:prop>
        <c:calendar-home-set><d:href>/12345/calendars/</d:href></c:calendar-home-set>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"#
                    .into(),
            );
        }
        if method == "PROPFIND" && path == "/12345/calendars/" {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r##"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:a="http://apple.com/ns/ical/">
  <d:response>
    <d:href>/12345/calendars/home/</d:href>
    <d:propstat>
      <d:prop>
        <d:resourcetype><d:collection/><c:calendar/></d:resourcetype>
        <d:displayname>Privat</d:displayname>
        <a:calendar-color>#F5C542</a:calendar-color>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"##
                    .into(),
            );
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    let sources = discover_caldav_sources(&base, "joe@icloud.example.com", "abcd-efgh-ijkl-mnop")
        .expect("discovery should fall back from .well-known 401 to base URL");
    handle.join().expect("mock join");

    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].name, "Privat");
    assert!(sources[0].url.ends_with("/12345/calendars/home/"));
}

const STORED_EV_1: &str = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//Example//Server//EN\r\n\
BEGIN:VEVENT\r\n\
UID:ev-1@example.com\r\n\
DTSTART:20261215T100000Z\r\n\
DTEND:20261215T110000Z\r\n\
SUMMARY:Team Sync\r\n\
DESCRIPTION:Bring the numbers\r\n\
LOCATION:Room 4\r\n\
ORGANIZER;CN=Boss:mailto:boss@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:other@example.com\r\n\
ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn an_rsvp_puts_back_the_stored_event_with_only_the_owners_partstat_changed() {
    let put_body = Arc::new(Mutex::new(None::<String>));
    let seen = Arc::clone(&put_body);
    let (base, handle) = spawn_http_mock(2, move |method, path, body| {
        if method == "GET" && path == "/dav/calendars/joe/work/ev-1.ics" {
            return (200, vec![("ETag", "\"etag-1\"")], STORED_EV_1.into());
        }
        if method == "PUT" && path == "/dav/calendars/joe/work/ev-1.ics" {
            *seen.lock().expect("lock") = Some(body.to_string());
            return (204, vec![("ETag", "\"etag-2\"")], String::new());
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    rsvp_caldav_event(
        &format!("{base}/dav/calendars/joe/work/ev-1.ics"),
        "owner@example.com",
        "pw",
        "owner@example.com",
        RsvpStatus::Accepted,
    )
    .expect("rsvp");
    handle.join().expect("mock join");

    assert_eq!(
        put_body.lock().expect("lock").as_deref(),
        Some(
            "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//Example//Server//EN\r\n\
BEGIN:VEVENT\r\n\
UID:ev-1@example.com\r\n\
DTSTART:20261215T100000Z\r\n\
DTEND:20261215T110000Z\r\n\
SUMMARY:Team Sync\r\n\
DESCRIPTION:Bring the numbers\r\n\
LOCATION:Room 4\r\n\
ORGANIZER;CN=Boss:mailto:boss@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:other@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
        )
    );
}

/// Value of `name` in a request head, header name case ignored.
fn header_value(head: &str, name: &str) -> Option<String> {
    head.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim()
            .eq_ignore_ascii_case(name)
            .then(|| value.trim().to_string())
    })
}

#[test]
fn an_rsvp_put_carries_if_match_on_the_etag_of_the_stored_event() {
    let put_if_match = Arc::new(Mutex::new(None::<String>));
    let seen = Arc::clone(&put_if_match);
    let (base, handle) = spawn_http_mock_with_head(2, move |method, path, head, _body| {
        if method == "GET" && path == "/dav/calendars/joe/work/ev-1.ics" {
            return (200, vec![("ETag", "\"etag-1\"")], STORED_EV_1.into());
        }
        if method == "PUT" && path == "/dav/calendars/joe/work/ev-1.ics" {
            *seen.lock().expect("lock") = header_value(head, "If-Match");
            return (204, vec![("ETag", "\"etag-2\"")], String::new());
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    rsvp_caldav_event(
        &format!("{base}/dav/calendars/joe/work/ev-1.ics"),
        "owner@example.com",
        "pw",
        "owner@example.com",
        RsvpStatus::Tentative,
    )
    .expect("rsvp");
    handle.join().expect("mock join");

    assert_eq!(
        put_if_match.lock().expect("lock").as_deref(),
        Some("\"etag-1\"")
    );
}

#[test]
fn an_rsvp_put_has_no_if_match_when_the_stored_event_has_no_etag() {
    // Outer `None`: no PUT arrived. `Some(None)`: a PUT without `If-Match`.
    let put_if_match = Arc::new(Mutex::new(None::<Option<String>>));
    let seen = Arc::clone(&put_if_match);
    let (base, handle) = spawn_http_mock_with_head(2, move |method, path, head, _body| {
        if method == "GET" && path == "/dav/calendars/joe/work/ev-1.ics" {
            return (200, vec![], STORED_EV_1.into());
        }
        if method == "PUT" && path == "/dav/calendars/joe/work/ev-1.ics" {
            *seen.lock().expect("lock") = Some(header_value(head, "If-Match"));
            return (204, vec![], String::new());
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    rsvp_caldav_event(
        &format!("{base}/dav/calendars/joe/work/ev-1.ics"),
        "owner@example.com",
        "pw",
        "owner@example.com",
        RsvpStatus::Accepted,
    )
    .expect("rsvp");
    handle.join().expect("mock join");

    assert_eq!(*put_if_match.lock().expect("lock"), Some(None));
}

#[test]
fn an_rsvp_on_an_event_that_does_not_name_the_owner_fails_without_a_put() {
    let (base, handle) = spawn_http_mock(1, |method, path, _body| {
        if method == "GET" && path == "/dav/calendars/joe/work/ev-1.ics" {
            return (200, vec![("ETag", "\"etag-1\"")], STORED_EV_1.into());
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    let result = rsvp_caldav_event(
        &format!("{base}/dav/calendars/joe/work/ev-1.ics"),
        "alias@example.com",
        "pw",
        "alias@example.com",
        RsvpStatus::Accepted,
    );
    handle.join().expect("mock join");

    assert!(
        result.is_err_and(|err| err.contains("alias@example.com")),
        "an event without the owner must not be written back"
    );
}

#[test]
fn a_caldav_fetch_reads_the_rsvp_status_of_the_source_usernames_attendee() {
    let (base, handle) = spawn_http_mock(1, |method, path, _body| {
        if method == "REPORT" && path == "/dav/calendars/joe/work/" {
            return (
                207,
                vec![("Content-Type", "application/xml")],
                r#"<?xml version="1.0" encoding="utf-8"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:response>
    <d:href>/dav/calendars/joe/work/ev-1.ics</d:href>
    <d:propstat>
      <d:prop>
        <d:getetag>"etag-1"</d:getetag>
        <c:calendar-data>BEGIN:VCALENDAR
BEGIN:VEVENT
UID:ev-1@example.com
SUMMARY:Team Sync
DTSTART:20261215T100000Z
DTEND:20261215T110000Z
ATTENDEE;PARTSTAT=ACCEPTED:mailto:other@example.com
ATTENDEE;PARTSTAT=TENTATIVE:mailto:owner@example.com
END:VEVENT
END:VCALENDAR</c:calendar-data>
      </d:prop>
    </d:propstat>
  </d:response>
</d:multistatus>"#
                    .into(),
            );
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    let records = fetch_caldav_events(
        &format!("{base}/dav/calendars/joe/work/"),
        "owner@example.com",
        "pw",
        &AccountId("nc".into()),
        "src-nc",
        CalendarSourceKind::CalDav,
        1_790_000_000,
        1_800_000_000,
    )
    .expect("report fetch");
    handle.join().expect("mock join");

    assert_eq!(records[0].rsvp_status, Some(RsvpStatus::Tentative));
}

#[test]
fn a_declined_event_is_deleted_with_if_match_on_the_etag_of_the_stored_event() {
    let delete_if_match = Arc::new(Mutex::new(None::<String>));
    let seen = Arc::clone(&delete_if_match);
    let (base, handle) = spawn_http_mock_with_head(2, move |method, path, head, _body| {
        if method == "GET" && path == "/dav/calendars/joe/invitations/ev-1.ics" {
            return (200, vec![("ETag", "\"etag-1\"")], STORED_EV_1.into());
        }
        if method == "DELETE" && path == "/dav/calendars/joe/invitations/ev-1.ics" {
            *seen.lock().expect("lock") = header_value(head, "If-Match");
            return (204, vec![], String::new());
        }
        (500, vec![], format!("unexpected {method} {path}"))
    });

    decline_caldav_event(
        &format!("{base}/dav/calendars/joe/invitations/ev-1.ics"),
        "joe",
        "pw",
    )
    .expect("decline");
    handle.join().expect("mock join");

    assert_eq!(
        delete_if_match.lock().expect("lock").as_deref(),
        Some("\"etag-1\"")
    );
}

#[test]
fn caldav_refuses_plain_http_to_another_machine_before_any_request() {
    let err = discover_caldav_sources("http://calendar.example.org/dav", "alice", "secret")
        .expect_err("refused");
    assert_eq!(err, xbabel_core::web_credentials::PLAIN_HTTP_REFUSED);
}

#[test]
fn caldav_refuses_a_redirect_to_another_origin() {
    let (base, _server) = spawn_http_mock(1, |_, _, _| {
        (
            301,
            vec![("Location", "http://127.0.0.1:1/dav/")],
            String::new(),
        )
    });
    let err =
        discover_caldav_sources(&format!("{base}/dav"), "alice", "secret").expect_err("refused");
    assert_eq!(err, xbabel_core::web_credentials::OTHER_ORIGIN_REFUSED);
}

#[test]
fn caldav_refuses_a_principal_href_on_another_origin() {
    let (base, _server) = spawn_http_mock(1, |_, _, _| {
        (
            207,
            vec![("Content-Type", "application/xml")],
            r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:"><d:response><d:propstat><d:prop><d:current-user-principal><d:href>https://other.example.org/principals/alice/</d:href></d:current-user-principal></d:prop></d:propstat></d:response></d:multistatus>"#
                .to_string(),
        )
    });
    let err =
        discover_caldav_sources(&format!("{base}/dav"), "alice", "secret").expect_err("refused");
    assert_eq!(err, xbabel_core::web_credentials::OTHER_ORIGIN_REFUSED);
}
