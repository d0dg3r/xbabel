//! A calendar sync removes the **UnifiedEvent**s a **CalendarSource** no longer holds
//! (account-calendars ticket 14).

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use xbabel_calendar::sync::{
    FetchedCalendar, SourceSyncError, fetch_all_enabled_sources, sync_window,
};
use xbabel_store::InMemorySecretStore;

const NOW: i64 = 1_800_000_000;

/// A Hub with two ICS **CalendarSource**s «Feiertage» and «Schulferien», each on its own
/// **Account**.
pub(super) struct TwoSourceHub {
    pub(super) hub: HubController,
    pub(super) holidays: CalendarSourceConfig,
    pub(super) school: CalendarSourceConfig,
}

pub(super) fn hub_with_two_sources() -> TwoSourceHub {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let holidays = add_source(&mut hub, "Feiertage");
    let school = add_source(&mut hub, "Schulferien");
    TwoSourceHub {
        hub,
        holidays,
        school,
    }
}

fn add_source(hub: &mut HubController, name: &str) -> CalendarSourceConfig {
    let id = hub
        .add_ics_source(
            name,
            "http://127.0.0.1:9/calendar.ics",
            ContextKind::Personal,
            "#2DD4BF",
        )
        .expect("ics");
    hub.config()
        .calendar_sources
        .iter()
        .find(|source| source.id == id)
        .expect("calendar source")
        .clone()
}

pub(super) fn event_of(
    id: &str,
    sources: &[&CalendarSourceConfig],
    start_epoch_secs: i64,
) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: format!("Termin {id}"),
        start_epoch_secs,
        end_epoch_secs: start_epoch_secs + 3_600,
        source_accounts: sources.iter().map(|s| s.account_id.clone()).collect(),
        source_ids: sources.iter().map(|s| s.id.clone()).collect(),
        ..UnifiedEvent::default()
    }
}

pub(super) fn fetched(
    events: Vec<UnifiedEvent>,
    synced: &[&CalendarSourceConfig],
) -> FetchedCalendar {
    FetchedCalendar {
        events,
        synced_source_ids: synced.iter().map(|s| s.id.clone()).collect(),
        window: sync_window(NOW),
        errors: Vec::new(),
    }
}

fn event_ids(hub: &HubController) -> Vec<&str> {
    hub.visible_events()
        .into_iter()
        .map(|event| event.id.as_str())
        .collect()
}

#[test]
fn a_stored_event_the_next_fetch_of_its_source_no_longer_returns_is_gone() {
    let TwoSourceHub {
        mut hub, holidays, ..
    } = hub_with_two_sources();
    let kept = event_of("ev-kept", &[&holidays], NOW + 3_600);
    let dropped = event_of("ev-dropped", &[&holidays], NOW + 7_200);
    hub.apply_calendar_sync(fetched(vec![kept.clone(), dropped], &[&holidays]), NOW)
        .expect("first sync");

    hub.apply_calendar_sync(fetched(vec![kept], &[&holidays]), NOW + 300)
        .expect("second sync");

    assert_eq!(event_ids(&hub), vec!["ev-kept"]);
}

#[test]
fn a_source_whose_fetch_failed_keeps_its_stored_events() {
    let TwoSourceHub {
        mut hub,
        holidays,
        school,
    } = hub_with_two_sources();
    let holiday = event_of("ev-holiday", &[&holidays], NOW + 3_600);
    let break_day = event_of("ev-break", &[&school], NOW + 7_200);
    hub.apply_calendar_sync(
        fetched(vec![holiday.clone(), break_day], &[&holidays, &school]),
        NOW,
    )
    .expect("first sync");

    let mut failed = fetched(vec![holiday], &[&holidays]);
    failed.errors.push(SourceSyncError {
        source_id: school.id.clone(),
        source_name: school.name.clone(),
        message: "ICS feed HTTP 503".into(),
    });
    hub.apply_calendar_sync(failed, NOW + 300)
        .expect("second sync");

    assert_eq!(event_ids(&hub), vec!["ev-holiday", "ev-break"]);
}

#[test]
fn a_merged_event_the_fetch_of_one_source_drops_keeps_the_other_source_and_its_account() {
    let TwoSourceHub {
        mut hub,
        holidays,
        school,
    } = hub_with_two_sources();
    let shared = event_of("ev-shared", &[&holidays, &school], NOW + 3_600);
    hub.apply_calendar_sync(fetched(vec![shared], &[&holidays, &school]), NOW)
        .expect("first sync");

    hub.apply_calendar_sync(fetched(Vec::new(), &[&holidays]), NOW + 300)
        .expect("second sync");

    let kept: Vec<(Vec<String>, Vec<AccountId>)> = hub
        .visible_events()
        .into_iter()
        .map(|event| (event.source_ids.clone(), event.source_accounts.clone()))
        .collect();
    assert_eq!(
        kept,
        vec![(vec![school.id.clone()], vec![school.account_id.clone()])]
    );
}

#[test]
fn a_stored_event_outside_the_sync_window_is_kept() {
    let TwoSourceHub {
        mut hub, holidays, ..
    } = hub_with_two_sources();
    let long_ago = NOW - 60 * 86_400;
    let old = event_of("ev-old", &[&holidays], long_ago);
    hub.apply_calendar_sync(fetched(vec![old], &[&holidays]), long_ago)
        .expect("sync two months ago");

    hub.apply_calendar_sync(fetched(Vec::new(), &[&holidays]), NOW)
        .expect("sync now");

    assert_eq!(event_ids(&hub), vec!["ev-old"]);
}

#[test]
fn a_stored_event_that_crosses_the_window_start_is_kept() {
    let TwoSourceHub {
        mut hub, holidays, ..
    } = hub_with_two_sources();
    let (window_start, _) = sync_window(NOW);
    let crossing = UnifiedEvent {
        end_epoch_secs: window_start + 86_400,
        ..event_of("ev-crossing", &[&holidays], window_start - 86_400)
    };
    hub.apply_calendar_sync(fetched(vec![crossing], &[&holidays]), NOW - 300)
        .expect("first sync");

    hub.apply_calendar_sync(fetched(Vec::new(), &[&holidays]), NOW)
        .expect("second sync");

    assert_eq!(event_ids(&hub), vec!["ev-crossing"]);
}

/// A weekly series at 14:00 Europe/Zurich, four times from Monday 4 January 2027.
const ZONED_SERIES: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:weekly-1@example.com\r\nSUMMARY:Planung\r\nDTSTART;TZID=Europe/Zurich:20270104T140000\r\nDTEND;TZID=Europe/Zurich:20270104T150000\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

/// Serves `body` once as an ICS feed; returns its URL.
fn serve_feed_once(body: &'static str) -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind feed");
    let addr = listener.local_addr().expect("feed addr");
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
    (format!("http://{addr}/team.ics"), handle)
}

fn utc_starts(hub: &HubController) -> Vec<String> {
    hub.visible_events()
        .into_iter()
        .map(|event| {
            chrono::DateTime::from_timestamp(event.start_epoch_secs, 0)
                .expect("instant")
                .to_rfc3339()
        })
        .collect()
}

#[test]
fn a_fetch_of_a_zoned_series_at_its_corrected_hour_leaves_no_occurrence_at_the_old_hour() {
    let TwoSourceHub { mut hub, .. } = hub_with_two_sources();
    let (url, handle) = serve_feed_once(ZONED_SERIES);
    let team_id = hub
        .add_ics_source("Team", &url, ContextKind::Personal, "#6264A7")
        .expect("team ics");
    let team = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == team_id)
        .expect("team source")
        .clone();
    // Before account-calendars 11 the fetch read 14:00 Europe/Zurich as 14:00 UTC.
    let first_old_start = chrono::DateTime::parse_from_rfc3339("2027-01-04T14:00:00Z")
        .expect("old start")
        .timestamp();
    let old_hour: Vec<UnifiedEvent> = (0..4)
        .map(|idx| {
            let start = first_old_start + idx * 7 * 86_400;
            UnifiedEvent {
                ical_uid: Some(format!("weekly-1@example.com#{start}")),
                ..event_of(
                    &format!("{team_id}:weekly-1@example.com:{idx}:{start}"),
                    &[&team],
                    start,
                )
            }
        })
        .collect();
    hub.apply_calendar_sync(fetched(old_hour, &[&team]), NOW - 300)
        .expect("sync before the fix");

    let corrected = fetch_all_enabled_sources(
        std::slice::from_ref(&team),
        &InMemorySecretStore::default(),
        NOW,
    );
    handle.join().expect("feed join");
    hub.apply_calendar_sync(corrected, NOW)
        .expect("sync after the fix");

    assert_eq!(
        utc_starts(&hub),
        vec![
            "2027-01-04T13:00:00+00:00",
            "2027-01-11T13:00:00+00:00",
            "2027-01-18T13:00:00+00:00",
            "2027-01-25T13:00:00+00:00",
        ]
    );
}

#[test]
fn an_event_created_in_the_hub_whose_write_never_reached_its_source_is_kept() {
    let TwoSourceHub { mut hub, .. } = hub_with_two_sources();
    let added = hub
        .add_caldav_sources(
            "Kalender",
            "joe@example.com",
            "s3cret",
            ContextKind::Personal,
            vec![xbabel_calendar::caldav::DiscoveredCalendar {
                name: "Privat".into(),
                url: "http://127.0.0.1:9/calendars/joe/privat/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav");
    let unreachable = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == added[0])
        .expect("caldav source")
        .clone();
    let created = hub
        .create_event_into(
            EventDraft {
                title: "Zahnarzt".into(),
                start_epoch_secs: NOW + 86_400,
                end_epoch_secs: NOW + 86_400 + 1_800,
                location: None,
                description: None,
                repeat: SimpleRepeat::None,
                meeting_link: MeetingLinkChoice::None,
                extra_target_source_ids: Vec::new(),
            },
            Some(&unreachable.id),
        )
        .expect("create event");

    hub.apply_calendar_sync(fetched(Vec::new(), &[&unreachable]), NOW + 300)
        .expect("sync");

    assert_eq!(event_ids(&hub), vec![created.id.as_str()]);
}

#[test]
fn a_refetch_after_a_token_renewal_removes_events_its_source_no_longer_holds() {
    let TwoSourceHub {
        mut hub, holidays, ..
    } = hub_with_two_sources();
    let dropped = event_of("ev-dropped", &[&holidays], NOW + 3_600);
    hub.apply_calendar_sync(fetched(vec![dropped], &[&holidays]), NOW)
        .expect("sync");

    let refetch = crate::controller::outlook_token_renewal::CalendarRefetch {
        sources: vec![holidays.clone()],
    };
    hub.apply_calendar_refetch(refetch, fetched(Vec::new(), &[&holidays]))
        .expect("refetch");

    assert!(event_ids(&hub).is_empty());
}
