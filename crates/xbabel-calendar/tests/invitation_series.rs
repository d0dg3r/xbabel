//! An **Invitation** for a recurring series counts as ended only after its last occurrence
//! (account-calendars 10).

use chrono::DateTime;
use xbabel_calendar::ics::{invitation_has_ended, parse_invitation};

/// A series whose first occurrence is 2026-12-01 09:00–09:30 UTC, with `rule` as its `RRULE`.
fn series(rule: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:series-1@example.com\r\n\
ORGANIZER:mailto:organizer@example.com\r\n\
ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
SUMMARY:Jour fixe\r\n\
DTSTART:20261201T090000Z\r\n\
DTEND:20261201T093000Z\r\n\
RRULE:{rule}\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    )
}

fn at(rfc3339: &str) -> i64 {
    DateTime::parse_from_rfc3339(rfc3339)
        .expect("instant")
        .timestamp()
}

#[test]
fn a_series_whose_later_occurrences_are_ahead_has_not_ended() {
    let invitation = parse_invitation(&series("FREQ=WEEKLY;COUNT=10")).expect("invitation");

    assert!(!invitation_has_ended(
        &invitation,
        at("2026-12-12T00:00:00Z")
    ));
}

#[test]
fn a_series_without_until_or_count_never_ends() {
    let invitation = parse_invitation(&series("FREQ=WEEKLY")).expect("invitation");

    assert!(!invitation_has_ended(
        &invitation,
        at("2030-01-01T00:00:00Z")
    ));
}

#[test]
fn a_series_whose_until_has_passed_has_ended() {
    let invitation =
        parse_invitation(&series("FREQ=WEEKLY;UNTIL=20261208T090000Z")).expect("invitation");

    assert!(invitation_has_ended(
        &invitation,
        at("2026-12-12T00:00:00Z")
    ));
}

#[test]
fn a_yearly_series_with_later_occurrences_ahead_has_not_ended() {
    let invitation = parse_invitation(&series("FREQ=YEARLY;COUNT=3")).expect("invitation");

    assert!(!invitation_has_ended(
        &invitation,
        at("2026-12-12T00:00:00Z")
    ));
}

/// January, March and May have a 31st; the months between have no date.
#[test]
fn a_monthly_series_that_skips_short_months_ends_with_its_last_date() {
    let raw = series("FREQ=MONTHLY;COUNT=3").replace("20261201T", "20270131T");
    let invitation = parse_invitation(&raw).expect("invitation");

    assert!(!invitation_has_ended(
        &invitation,
        at("2027-05-31T09:00:00Z")
    ));
    assert!(invitation_has_ended(
        &invitation,
        at("2027-05-31T09:30:00Z")
    ));
}
