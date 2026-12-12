//! An **Invitation**'s times as its iCalendar text means them: a `TZID` zone, a floating time
//! (account-calendars 10).

use chrono::DateTime;
use xbabel_calendar::ics::parse_invitation;

/// An `REQUEST` around one `DTSTART`/`DTEND` pair, with `extra` lines before the `VEVENT`.
fn request(extra: &str, dtstart: &str, dtend: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
VERSION:2.0\r\n\
{extra}\
BEGIN:VEVENT\r\n\
UID:zone-1@example.com\r\n\
ORGANIZER:mailto:organizer@example.com\r\n\
ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
SUMMARY:Planung\r\n\
{dtstart}\r\n\
{dtend}\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
    )
}

fn utc(epoch_secs: i64) -> String {
    DateTime::from_timestamp(epoch_secs, 0)
        .expect("instant")
        .to_rfc3339()
}

#[test]
fn an_iana_tzid_is_read_in_that_zone() {
    let raw = request(
        "",
        "DTSTART;TZID=Europe/Zurich:20261211T230000",
        "DTEND;TZID=Europe/Zurich:20261211T233000",
    );

    let invitation = parse_invitation(&raw).expect("invitation");

    assert_eq!(
        utc(invitation.start_epoch_secs),
        "2026-12-11T22:00:00+00:00"
    );
}

/// The `VTIMEZONE` a Teams invitation sends beside `TZID=W. Europe Standard Time`.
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
fn a_windows_tzid_with_its_vtimezone_is_read_in_that_zone() {
    let raw = request(
        W_EUROPE_VTIMEZONE,
        "DTSTART;TZID=W. Europe Standard Time:20261211T230000",
        "DTEND;TZID=W. Europe Standard Time:20261211T233000",
    );

    let invitation = parse_invitation(&raw).expect("invitation");

    assert_eq!(
        utc(invitation.start_epoch_secs),
        "2026-12-11T22:00:00+00:00"
    );
}

#[test]
fn a_zone_name_outside_the_table_is_read_by_the_rules_of_its_vtimezone() {
    let customized = W_EUROPE_VTIMEZONE.replace("W. Europe Standard Time", "Customized Time Zone");
    let raw = request(
        &customized,
        "DTSTART;TZID=Customized Time Zone:20260715T100000",
        "DTEND;TZID=Customized Time Zone:20260715T103000",
    );

    let invitation = parse_invitation(&raw).expect("invitation");

    assert_eq!(
        utc(invitation.start_epoch_secs),
        "2026-07-15T08:00:00+00:00"
    );
}
