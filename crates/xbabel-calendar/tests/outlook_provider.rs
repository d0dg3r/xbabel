use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::json;
use xbabel_calendar::outlook::{
    OutlookEventWrite, fetch_outlook_calendar_view, outlook_calendar_source_url,
    outlook_token_lifetime_invalid, rsvp_outlook_event, split_outlook_calendar_source_url,
    upsert_outlook_event,
};
use xbabel_calendar::{SourceEventRecord, merge_calendar_events};
use xbabel_core::{AccountId, CalendarSourceKind, MeetingPlatform, RsvpStatus};

#[test]
fn fetches_outlook_calendar_view_merges_with_caldav_and_creates_teams_meeting_and_rsvp() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock graph api");
    let port = listener.local_addr().unwrap().port();
    let api_base = format!("http://127.0.0.1:{port}/v1.0/me");
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen_clone = Arc::clone(&seen);

    let srv = thread::spawn(move || {
        for _ in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first = req.lines().next().unwrap_or("").to_string();
            seen_clone.lock().unwrap().push(req.clone());

            let body = if first.contains("/calendarView") {
                json!({
                    "value": [
                        {
                            "id": "aamk-evt-1",
                            "iCalUId": "teams-shared-uid-77@microsoft.com",
                            "subject": "Quarterly Teams Review",
                            "bodyPreview": "Agenda attached",
                            "isAllDay": false,
                            "isCancelled": false,
                            "start": { "dateTime": "2026-12-07T14:00:00.0000000", "timeZone": "UTC" },
                            "end": { "dateTime": "2026-12-07T15:00:00.0000000", "timeZone": "UTC" },
                            "location": { "displayName": "Microsoft Teams Meeting" },
                            "onlineMeeting": {
                                "joinUrl": "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc"
                            },
                            "responseStatus": { "response": "accepted" }
                        },
                        {
                            "id": "aamk-allday-2",
                            "iCalUId": "teams-allday-88",
                            "subject": "Company Holiday",
                            "isAllDay": true,
                            "start": { "dateTime": "2026-12-25T00:00:00.0000000", "timeZone": "UTC" },
                            "end": { "dateTime": "2026-12-26T00:00:00.0000000", "timeZone": "UTC" }
                        }
                    ]
                })
                .to_string()
            } else if first.contains("/accept") {
                String::new()
            } else {
                json!({
                    "id": "aamk-created-99",
                    "onlineMeeting": {
                        "joinUrl": "https://teams.microsoft.com/l/meetup-join/19%3anewroom"
                    }
                })
                .to_string()
            };

            let code = if first.contains("/accept") {
                "202 Accepted"
            } else {
                "200 OK"
            };
            let resp = format!(
                "HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).unwrap();
        }
    });

    let records = fetch_outlook_calendar_view(
        &api_base,
        "primary",
        "graph-tok",
        &AccountId("teams:org:work".into()),
        "src-teams-org",
        1_700_000_000,
        1_850_000_000,
    )
    .expect("fetch outlook calendarView");

    assert_eq!(records.len(), 2);
    assert_eq!(records[0].title, "Quarterly Teams Review");
    assert_eq!(records[0].rsvp_status, Some(RsvpStatus::Accepted));
    assert_eq!(records[1].all_day_date.as_deref(), Some("2026-12-25"));
    assert_eq!(records[1].all_day_end_date.as_deref(), Some("2026-12-26"));

    // Verify merge deduplication by normalized Teams join URL even when iCalUID differs.
    let caldav_same_meeting = SourceEventRecord {
        source_id: "caldav-copy".into(),
        source_calendar_id: "src-caldav".into(),
        account_id: AccountId("caldav-1".into()),
        source_kind: CalendarSourceKind::CalDav,
        ical_uid: Some("different-local-uid".into()),
        title: "Quarterly Teams Review".into(),
        start_epoch_secs: records[0].start_epoch_secs,
        end_epoch_secs: records[0].end_epoch_secs,
        raw_urls: vec![
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc?anon=true".into(),
        ],
        ..SourceEventRecord::default()
    };
    let mut combined = vec![caldav_same_meeting];
    combined.extend(records);
    let unified = merge_calendar_events(combined);
    assert_eq!(unified.len(), 2);
    assert_eq!(unified[0].source_accounts.len(), 2);
    assert_eq!(
        unified[0].meeting_links.first().map(|l| l.platform),
        Some(MeetingPlatform::Teams)
    );

    let created = upsert_outlook_event(
        &api_base,
        "primary",
        "graph-tok",
        &OutlookEventWrite {
            event_id: None,
            title: "Architecture Teams Sync".into(),
            start_epoch_secs: 1_796_292_000,
            end_epoch_secs: 1_796_295_600,
            description: Some("Draft".into()),
            location: None,
            create_teams_meeting: true,
        },
    )
    .expect("create teams online meeting");
    assert_eq!(created.event_id, "aamk-created-99");
    assert_eq!(
        created.teams_join_url.as_deref(),
        Some("https://teams.microsoft.com/l/meetup-join/19%3anewroom")
    );

    rsvp_outlook_event(
        &api_base,
        "primary",
        "graph-tok",
        "aamk-evt-1",
        RsvpStatus::Accepted,
    )
    .expect("rsvp accept");

    srv.join().unwrap();
    let reqs = seen.lock().unwrap();
    assert!(reqs[0].contains("/calendarView"));
    assert!(reqs[1].contains("\"isOnlineMeeting\":true"));
    assert!(reqs[2].contains("/events/aamk-evt-1/accept"));

    let src_url = outlook_calendar_source_url(&api_base, "primary");
    assert_eq!(
        split_outlook_calendar_source_url(&src_url),
        Some((api_base, "primary".to_string()))
    );
}

#[test]
fn outlook_token_lifetime_invalid_matches_graph_401_body() {
    let message = "Outlook calendarView HTTP 401: {\"error\":{\"code\":\"InvalidAuthenticationToken\",\"message\":\"Invalid token lifetime.\"}}";
    assert!(outlook_token_lifetime_invalid(message));
    assert!(!outlook_token_lifetime_invalid(
        "Outlook calendarView HTTP 403: forbidden: scope"
    ));
}

#[test]
fn outlook_token_lifetime_invalid_matches_files_only_access_denied() {
    let message = "Outlook calendarView HTTP 403: {\"error\":{\"code\":\"ErrorAccessDenied\",\"message\":\"Access is denied. Check credentials and try again.\",\"innererror\":{\"message\":\"Access to this API requires the following permissions: 'Calendars.Read'. However, the application only has the following permissions granted: 'Files.ReadWrite'.\"}}}";
    assert!(outlook_token_lifetime_invalid(message));
}
