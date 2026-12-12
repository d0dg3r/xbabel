//! A fetched event's times as its iCalendar text means them: a `TZID` start is read in that
//! zone, a series keeps its wall-clock time across daylight saving (account-calendars 11).

use chrono::DateTime;
use xbabel_calendar::SourceEventRecord;
use xbabel_calendar::ics::parse_ics_events;
use xbabel_core::{AccountId, CalendarSourceKind};

/// A CalDAV object with `extra` lines before one `VEVENT` holding `lines`.
fn fetch(extra: &str, lines: &str, window_start: &str, window_end: &str) -> Vec<SourceEventRecord> {
    let raw = format!(
        "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
{extra}\
BEGIN:VEVENT\r\n\
UID:zoned-1@example.com\r\n\
SUMMARY:Planung\r\n\
{lines}\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    );
    let instant = |rfc3339: &str| {
        DateTime::parse_from_rfc3339(rfc3339)
            .expect("window")
            .timestamp()
    };
    parse_ics_events(
        &raw,
        &AccountId("icloud".into()),
        "src-icloud",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        None,
        instant(window_start),
        instant(window_end),
    )
}

fn utc(epoch_secs: i64) -> String {
    DateTime::from_timestamp(epoch_secs, 0)
        .expect("instant")
        .to_rfc3339()
}

#[test]
fn a_fetched_iana_tzid_start_is_read_in_that_zone() {
    let records = fetch(
        "",
        "DTSTART;TZID=Europe/Zurich:20261214T140000\r\n\
DTEND;TZID=Europe/Zurich:20261214T150000\r\n",
        "2026-12-01T00:00:00Z",
        "2027-01-01T00:00:00Z",
    );

    assert_eq!(
        utc(records[0].start_epoch_secs),
        "2026-12-14T13:00:00+00:00"
    );
}

/// The `VTIMEZONE` Teams sends beside `TZID=W. Europe Standard Time`.
const W_EUROPE_VTIMEZONE: &str = "BEGIN:VTIMEZONE\r\n\
TZID:W. Europe Standard Time\r\n\
BEGIN:STANDARD\r\n\
DTSTART:16010101T030000\r\n\
TZOFFSETFROM:+0200\r\n\
TZOFFSETTO:+0100\r\n\
RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=10\r\n\
END:STANDARD\r\n\
BEGIN:DAYLIGHT\r\n\
DTSTART:16010101T020000\r\n\
TZOFFSETFROM:+0100\r\n\
TZOFFSETTO:+0200\r\n\
RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=3\r\n\
END:DAYLIGHT\r\n\
END:VTIMEZONE\r\n";

#[test]
fn a_fetched_windows_tzid_start_with_its_vtimezone_is_read_in_that_zone() {
    let records = fetch(
        W_EUROPE_VTIMEZONE,
        "DTSTART;TZID=W. Europe Standard Time:20261214T140000\r\n\
DTEND;TZID=W. Europe Standard Time:20261214T150000\r\n",
        "2026-12-01T00:00:00Z",
        "2027-01-01T00:00:00Z",
    );

    assert_eq!(
        utc(records[0].start_epoch_secs),
        "2026-12-14T13:00:00+00:00"
    );
}

#[test]
fn a_fetched_zone_name_outside_the_table_is_read_by_the_rules_of_its_vtimezone() {
    let customized = W_EUROPE_VTIMEZONE.replace("W. Europe Standard Time", "Customized Time Zone");
    let records = fetch(
        &customized,
        "DTSTART;TZID=Customized Time Zone:20260715T100000\r\n\
DTEND;TZID=Customized Time Zone:20260715T103000\r\n",
        "2026-07-01T00:00:00Z",
        "2026-08-01T00:00:00Z",
    );

    assert_eq!(
        utc(records[0].start_epoch_secs),
        "2026-07-15T08:00:00+00:00"
    );
}

#[test]
fn a_weekly_zoned_series_keeps_its_wall_clock_time_across_daylight_saving() {
    let records = fetch(
        "",
        "DTSTART;TZID=Europe/Zurich:20260302T140000\r\n\
DTEND;TZID=Europe/Zurich:20260302T150000\r\n\
RRULE:FREQ=WEEKLY\r\n",
        "2026-07-01T00:00:00Z",
        "2026-07-08T00:00:00Z",
    );

    assert_eq!(
        utc(records[0].start_epoch_secs),
        "2026-07-06T12:00:00+00:00"
    );
}

#[test]
fn a_weekly_utc_series_keeps_its_utc_time_across_daylight_saving() {
    let records = fetch(
        "",
        "DTSTART:20260302T130000Z\r\n\
DTEND:20260302T140000Z\r\n\
RRULE:FREQ=WEEKLY\r\n",
        "2026-07-01T00:00:00Z",
        "2026-07-08T00:00:00Z",
    );

    assert_eq!(
        utc(records[0].start_epoch_secs),
        "2026-07-06T13:00:00+00:00"
    );
}

#[test]
fn a_weekly_all_day_series_keeps_its_dates() {
    let records = fetch(
        "",
        "DTSTART;VALUE=DATE:20260302\r\n\
DTEND;VALUE=DATE:20260303\r\n\
RRULE:FREQ=WEEKLY\r\n",
        "2026-07-01T00:00:00Z",
        "2026-07-08T00:00:00Z",
    );

    assert_eq!(records[0].all_day_date.as_deref(), Some("2026-07-06"));
}
