//! A floating **Invitation** time (no `TZID`, no `Z`) is read in the local zone
//! (account-calendars 10). Alone in its test binary: it sets `TZ` for the whole process.

use chrono::DateTime;
use xbabel_calendar::ics::parse_invitation;

const FLOATING_REQUEST: &str = "BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:floating-1@example.com\r\n\
ORGANIZER:mailto:organizer@example.com\r\n\
ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
SUMMARY:Planung\r\n\
DTSTART:20261211T230000\r\n\
DTEND:20261211T233000\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn a_floating_time_is_read_in_the_local_zone() {
    // SAFETY: the only test of this binary, so no other thread reads the environment.
    unsafe { std::env::set_var("TZ", "America/New_York") };

    let invitation = parse_invitation(FLOATING_REQUEST).expect("invitation");

    assert_eq!(
        DateTime::from_timestamp(invitation.start_epoch_secs, 0)
            .expect("instant")
            .to_rfc3339(),
        "2026-12-12T04:00:00+00:00"
    );
}
