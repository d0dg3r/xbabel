//! Cancelled, moved and added dates of a series (hub-upstream-ui-ports 37).

use chrono::{DateTime, Utc};
use xbabel_calendar::SourceEventRecord;
use xbabel_calendar::ics::{parse_ics_events, split_series_occurrence};
use xbabel_core::{AccountId, CalendarSourceKind};

fn read(events: &[&str]) -> Vec<SourceEventRecord> {
    let events: String = events
        .iter()
        .map(|event| {
            format!(
                "BEGIN:VEVENT\r\n{}\r\nEND:VEVENT\r\n",
                event.replace('\n', "\r\n")
            )
        })
        .collect();
    let ics = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{events}END:VCALENDAR\r\n");
    let at = |day: &str| {
        let day = DateTime::parse_from_rfc3339(&format!("{day}T00:00:00Z"));
        day.expect("day").timestamp()
    };
    let mut records = parse_ics_events(
        &ics,
        &AccountId("work".into()),
        "src-work",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        None,
        at("2026-12-01"),
        at("2026-12-20"),
    );
    records.sort_by_key(|record| record.start_epoch_secs);
    records
}

/// Title and start of each event, in UTC.
fn shown(events: &[&str]) -> Vec<String> {
    read(events)
        .iter()
        .map(|record| {
            let start = DateTime::<Utc>::from_timestamp(record.start_epoch_secs, 0).expect("start");
            format!("{} {}", record.title, start.format("%d. %H:%M"))
        })
        .collect()
}

const DAILY: &str = "UID:s@example.com\nSUMMARY:Daily\nDTSTART:20261201T090000Z\n\
DTEND:20261201T093000Z\nRRULE:FREQ=DAILY;COUNT=4";

#[test]
fn a_date_taken_out_does_not_appear() {
    let exdate = |line: &str| shown(&[&format!("{DAILY}\n{line}")]);
    let without_second = ["Daily 01. 09:00", "Daily 03. 09:00", "Daily 04. 09:00"];
    assert_eq!(exdate("EXDATE:20261202T090000Z"), without_second);
    // The same instant in the wall-clock time of a zone.
    assert_eq!(
        exdate("EXDATE;TZID=Europe/Zurich:20261202T100000"),
        without_second
    );
    assert_eq!(exdate("EXDATE;VALUE=DATE:20261202"), without_second);
    // Several in one line and in several, the first date among them. `COUNT` counts them too.
    assert_eq!(
        exdate("EXDATE:20261201T090000Z,20261203T090000Z\nEXDATE:20261204T090000Z"),
        ["Daily 02. 09:00"]
    );
    // Another time of that day is another date.
    assert_eq!(exdate("EXDATE:20261202T080000Z").len(), 4);
}

#[test]
fn a_day_taken_out_of_an_all_day_series_does_not_appear() {
    let series = "UID:s@example.com\nSUMMARY:Day\nDTSTART;VALUE=DATE:20261201\n\
DTEND;VALUE=DATE:20261202\nRRULE:FREQ=DAILY;COUNT=3\nEXDATE;VALUE=DATE:20261202";
    let days: Vec<_> = read(&[series])
        .into_iter()
        .filter_map(|record| record.all_day_date)
        .collect();
    assert_eq!(days, ["2026-12-01", "2026-12-03"]);
}

#[test]
fn a_moved_date_appears_only_at_its_new_time() {
    let moved = "UID:s@example.com\nSUMMARY:Moved\nDTSTART:20261202T140000Z\n\
DTEND:20261202T143000Z\nRECURRENCE-ID;TZID=Europe/Zurich:20261202T100000";
    let expected = [
        "Daily 01. 09:00",
        "Moved 02. 14:00",
        "Daily 03. 09:00",
        "Daily 04. 09:00",
    ];
    assert_eq!(shown(&[DAILY, moved]), expected);
    assert_eq!(shown(&[moved, DAILY]), expected);
    // Another series keeps its own dates.
    let other = DAILY.replace("s@", "t@").replace("Daily", "Other");
    assert_eq!(shown(&[moved, &other]).len(), 5);

    // The moved date is still that date of its series.
    let records = read(&[DAILY, moved]);
    let ids: Vec<_> = records
        .iter()
        .map(|record| split_series_occurrence(record.ical_uid.as_deref().expect("uid")))
        .collect();
    let second = records[0].start_epoch_secs + 86_400;
    assert_eq!(ids[1], ("s@example.com".to_owned(), Some(second)));
    let sources: std::collections::HashSet<_> = records.iter().map(|r| &r.source_id).collect();
    assert_eq!(sources.len(), 4);
}

#[test]
fn a_date_moved_out_of_the_window_or_into_it_follows_its_new_time() {
    let moved = |id: &str, to: &str| {
        format!("UID:s@example.com\nSUMMARY:Moved\nDTSTART:{to}\nRECURRENCE-ID:{id}")
    };
    let out = moved("20261202T090000Z", "20270202T090000Z");
    assert_eq!(shown(&[DAILY, &out]).len(), 3);
    let old = "UID:s@example.com\nSUMMARY:Old\nDTSTART:20261001T090000Z\nRRULE:FREQ=DAILY;COUNT=3";
    let into = moved("20261002T090000Z", "20261205T090000Z");
    assert_eq!(shown(&[old, &into]), ["Moved 05. 09:00"]);
}

#[test]
fn a_cancelled_date_does_not_appear() {
    let cancelled = "UID:s@example.com\nSUMMARY:Daily\nDTSTART:20261202T090000Z\n\
RECURRENCE-ID:20261202T090000Z\nSTATUS:CANCELLED";
    let without_second = ["Daily 01. 09:00", "Daily 03. 09:00", "Daily 04. 09:00"];
    assert_eq!(shown(&[DAILY, cancelled]), without_second);
    assert_eq!(shown(&[cancelled, DAILY]), without_second);
}

#[test]
fn an_added_date_appears_once() {
    let added = |line: &str| shown(&[&format!("{DAILY}\n{line}")]);
    let with_tenth = [
        "Daily 01. 09:00",
        "Daily 02. 09:00",
        "Daily 03. 09:00",
        "Daily 04. 09:00",
        "Daily 10. 15:00",
    ];
    assert_eq!(added("RDATE:20261210T150000Z,20261203T090000Z"), with_tenth);
    assert_eq!(
        added("RDATE;TZID=Europe/Zurich:20261210T160000"),
        with_tenth
    );
    assert_eq!(
        added("RDATE;VALUE=PERIOD:20261210T150000Z/PT1H"),
        with_tenth
    );
    // Added and taken out again; outside the window.
    assert_eq!(
        added("RDATE:20261210T150000Z,20270110T150000Z\nEXDATE:20261210T150000Z").len(),
        4
    );
}

#[test]
fn a_series_can_consist_of_added_dates_alone() {
    let event = "UID:s@example.com\nSUMMARY:Talk\nDTSTART:20261201T090000Z\n\
DTEND:20261201T100000Z\nRDATE:20261205T090000Z";
    assert_eq!(shown(&[event]), ["Talk 01. 09:00", "Talk 05. 09:00"]);
    let ids: std::collections::HashSet<_> =
        read(&[event]).into_iter().map(|r| r.ical_uid).collect();
    assert_eq!(ids.len(), 2);
}
