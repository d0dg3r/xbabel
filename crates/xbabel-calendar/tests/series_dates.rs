//! A repeating event appears on every date its `RRULE` names, however old the series is
//! (hub-upstream-ui-ports 23).

use chrono::{DateTime, Utc};
use xbabel_calendar::SourceEventRecord;
use xbabel_calendar::ics::parse_ics_events;
use xbabel_core::diagnostics::install_capture_with;
use xbabel_core::{AccountId, CalendarSourceKind};

fn at(day: &str) -> i64 {
    DateTime::parse_from_rfc3339(&format!("{day}T00:00:00Z"))
        .expect("day")
        .timestamp()
}

fn read(start: &str, rule: &str, from: &str, to: &str) -> Vec<SourceEventRecord> {
    let ics = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:series@example.com\r\n\
SUMMARY:Salary talk\r\n{start}\r\nRRULE:{rule}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    parse_ics_events(
        &ics,
        &AccountId("work".into()),
        "src-work",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        None,
        at(from),
        at(to),
    )
}

/// The days a series that starts on `first` at 09:00 UTC appears on between `from` and `to`.
fn days(first: &str, rule: &str, from: &str, to: &str) -> Vec<String> {
    let start = format!("DTSTART:{first}T090000Z");
    read(&start, rule, from, to)
        .iter()
        .map(|record| {
            let start = DateTime::<Utc>::from_timestamp(record.start_epoch_secs, 0).expect("start");
            assert_eq!(start.format("%H:%M").to_string(), "09:00");
            start.format("%Y-%m-%d").to_string()
        })
        .collect()
}

#[test]
fn an_old_daily_series_still_appears() {
    assert_eq!(
        days("20200101", "FREQ=DAILY", "2026-12-01", "2026-12-04"),
        ["2026-12-01", "2026-12-02", "2026-12-03"]
    );
    // Every third day counted from the first one, 2520 days before 2026-11-25.
    assert_eq!(
        days(
            "20200101",
            "FREQ=DAILY;INTERVAL=3",
            "2026-11-24",
            "2026-12-01"
        ),
        ["2026-11-25", "2026-11-28"]
    );
}

#[test]
fn an_old_series_with_a_count_ends_with_its_last_date() {
    assert_eq!(
        days(
            "20250101",
            "FREQ=DAILY;COUNT=700",
            "2026-11-29",
            "2026-12-10"
        ),
        ["2026-11-29", "2026-11-30", "2026-12-01"]
    );
}

#[test]
fn a_weekly_series_appears_on_each_of_its_days() {
    assert_eq!(
        days(
            "20261130",
            "FREQ=WEEKLY;BYDAY=MO,WE,FR",
            "2026-11-30",
            "2026-12-08"
        ),
        ["2026-11-30", "2026-12-02", "2026-12-04", "2026-12-07"]
    );
    // The first week has only the days from the start on, and each date counts.
    assert_eq!(
        days(
            "20261202",
            "FREQ=WEEKLY;BYDAY=MO,WE;COUNT=3",
            "2026-11-01",
            "2027-01-01"
        ),
        ["2026-12-02", "2026-12-07", "2026-12-09"]
    );
}

/// RFC 5545, `WKST`: the same rule names other dates when the week starts on Sunday.
#[test]
fn every_second_week_follows_the_first_day_of_the_week() {
    let every_second = |week_start: &str| {
        let rule = format!("FREQ=WEEKLY;INTERVAL=2;COUNT=4;BYDAY=TU,SU;WKST={week_start}");
        days("19970805", &rule, "1997-08-01", "1997-10-01")
    };
    assert_eq!(
        every_second("MO"),
        ["1997-08-05", "1997-08-10", "1997-08-19", "1997-08-24"]
    );
    assert_eq!(
        every_second("SU"),
        ["1997-08-05", "1997-08-17", "1997-08-19", "1997-08-31"]
    );
}

#[test]
fn a_yearly_series_appears_every_year() {
    assert_eq!(
        days("20201224", "FREQ=YEARLY", "2025-01-01", "2027-01-01"),
        ["2025-12-24", "2026-12-24"]
    );
    // The last Sunday of March.
    assert_eq!(
        days(
            "20200329",
            "FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU",
            "2026-01-01",
            "2027-12-31"
        ),
        ["2026-03-29", "2027-03-28"]
    );
    assert_eq!(
        days("20240229", "FREQ=YEARLY", "2025-01-01", "2028-12-31"),
        ["2028-02-29"]
    );
}

#[test]
fn a_monthly_series_appears_on_its_weekday_or_day() {
    let monthly = |first: &str, rule: &str| {
        let rule = format!("FREQ=MONTHLY;{rule}");
        days(first, &rule, "2026-09-01", "2027-01-01")
    };
    assert_eq!(
        monthly("20200114", "BYDAY=2TU"),
        ["2026-09-08", "2026-10-13", "2026-11-10", "2026-12-08"]
    );
    assert_eq!(
        monthly("20200131", "BYDAY=-1FR"),
        ["2026-09-25", "2026-10-30", "2026-11-27", "2026-12-25"]
    );
    assert_eq!(
        monthly("20200115", "BYMONTHDAY=15,-1"),
        [
            "2026-09-15",
            "2026-09-30",
            "2026-10-15",
            "2026-10-31",
            "2026-11-15",
            "2026-11-30",
            "2026-12-15",
            "2026-12-31"
        ]
    );
    // Outlook writes the last workday of a month like this.
    assert_eq!(
        monthly("20200131", "BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1"),
        ["2026-09-30", "2026-10-30", "2026-11-30", "2026-12-31"]
    );
    // September and November have no 31st.
    assert_eq!(
        monthly("20200131", "INTERVAL=1"),
        ["2026-10-31", "2026-12-31"]
    );
}

#[test]
fn an_all_day_series_keeps_its_last_day() {
    let records = read(
        "DTSTART;VALUE=DATE:20261201\r\nDTEND;VALUE=DATE:20261202",
        "FREQ=DAILY;UNTIL=20261203",
        "2026-11-01",
        "2027-01-01",
    );
    let days: Vec<_> = records
        .iter()
        .map(|record| record.all_day_date.as_deref().expect("day"))
        .collect();
    assert_eq!(days, ["2026-12-01", "2026-12-02", "2026-12-03"]);
    assert_eq!(records[2].all_day_end_date.as_deref(), Some("2026-12-04"));
}

#[test]
fn a_rule_with_unknown_parts_keeps_the_known_dates_and_says_so() {
    let capture = install_capture_with("info");
    // Twice a day: the time of the first date is known, the other is not read.
    assert_eq!(
        days(
            "20261201",
            "FREQ=DAILY;BYHOUR=9,14",
            "2026-12-01",
            "2026-12-03"
        ),
        ["2026-12-01", "2026-12-02"]
    );
    // Nothing but the first date can be named.
    assert_eq!(
        days(
            "20261201",
            "FREQ=YEARLY;BYWEEKNO=20",
            "2026-12-01",
            "2028-12-31"
        ),
        ["2026-12-01"]
    );
    let lines = capture.lines();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(|line| line.contains("calendar_rule_part")));
    assert!(!lines.concat().contains("Salary"));
}

#[test]
fn a_rule_that_names_the_time_of_the_event_again_is_read_in_full() {
    let capture = install_capture_with("info");
    assert_eq!(
        days(
            "20261201",
            "FREQ=DAILY;BYHOUR=9;BYMINUTE=0;BYSECOND=0;COUNT=2",
            "2026-12-01",
            "2026-12-31"
        ),
        ["2026-12-01", "2026-12-02"]
    );
    assert_eq!(capture.lines(), Vec::<String>::new());
}

#[test]
fn a_rule_that_never_ends_or_never_matches_is_read_quickly() {
    let started = std::time::Instant::now();
    assert_eq!(
        days("00010101", "FREQ=DAILY", "2026-12-01", "2026-12-02"),
        ["2026-12-01"]
    );
    let never = "FREQ=DAILY;BYMONTH=2;BYMONTHDAY=30;COUNT=4000000000";
    assert_eq!(days("00010101", never, "2026-12-01", "2026-12-31"), [""; 0]);
    let far = "FREQ=YEARLY;INTERVAL=4294967295";
    assert_eq!(
        days("20261201", far, "2026-12-01", "2026-12-31"),
        ["2026-12-01"]
    );
    assert!(started.elapsed().as_secs() < 5);
}
