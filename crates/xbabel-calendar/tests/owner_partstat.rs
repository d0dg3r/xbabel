//! `set_owner_partstat`: an answer edits only the owner's own `ATTENDEE` `PARTSTAT` in a stored
//! VEVENT and keeps every other line as the server sent it.
use xbabel_calendar::ics::set_owner_partstat;
use xbabel_core::RsvpStatus;

#[test]
fn only_the_owners_partstat_changes_in_a_stored_vevent() {
    let stored = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//Example//Server//EN\r\n\
BEGIN:VEVENT\r\n\
UID:ev-7@example.com\r\n\
DTSTAMP:20261201T080000Z\r\n\
DTSTART:20261215T100000Z\r\n\
DTEND:20261215T110000Z\r\n\
SUMMARY:Quarterly review\r\n\
DESCRIPTION:Agenda: numbers\\, plans\r\n\
LOCATION:Room 4\r\n\
ORGANIZER;CN=Boss:mailto:boss@example.com\r\n\
ATTENDEE;CN=Other;PARTSTAT=ACCEPTED:mailto:other@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

    let edited = set_owner_partstat(stored, "owner@example.com", RsvpStatus::Accepted);

    assert_eq!(
        edited.as_deref(),
        Some(
            "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//Example//Server//EN\r\n\
BEGIN:VEVENT\r\n\
UID:ev-7@example.com\r\n\
DTSTAMP:20261201T080000Z\r\n\
DTSTART:20261215T100000Z\r\n\
DTEND:20261215T110000Z\r\n\
SUMMARY:Quarterly review\r\n\
DESCRIPTION:Agenda: numbers\\, plans\r\n\
LOCATION:Room 4\r\n\
ORGANIZER;CN=Boss:mailto:boss@example.com\r\n\
ATTENDEE;CN=Other;PARTSTAT=ACCEPTED:mailto:other@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=ACCEPTED;RSVP=TRUE:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
        )
    );
}

#[test]
fn the_owner_is_found_whatever_the_case_of_mailto_and_address() {
    let stored = "BEGIN:VEVENT\r\n\
ATTENDEE;PARTSTAT=NEEDS-ACTION:MAILTO:Owner@Example.com\r\n\
END:VEVENT\r\n";

    let edited = set_owner_partstat(stored, "owner@example.com", RsvpStatus::Tentative);

    assert_eq!(
        edited.as_deref(),
        Some(
            "BEGIN:VEVENT\r\n\
ATTENDEE;PARTSTAT=TENTATIVE:MAILTO:Owner@Example.com\r\n\
END:VEVENT\r\n"
        )
    );
}

#[test]
fn an_owner_attendee_without_partstat_gets_one() {
    let stored = "BEGIN:VEVENT\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE:mailto:owner@example.com\r\n\
END:VEVENT\r\n";

    let edited = set_owner_partstat(stored, "owner@example.com", RsvpStatus::Accepted);

    assert_eq!(
        edited.as_deref(),
        Some(
            "BEGIN:VEVENT\r\n\
ATTENDEE;CN=Owner;RSVP=TRUE;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
END:VEVENT\r\n"
        )
    );
}

#[test]
fn a_folded_owner_attendee_is_edited_and_folded_again() {
    let stored = "BEGIN:VEVENT\r\n\
DESCRIPTION:A long agenda that the server folded at seventy-five octets so \r\n \
it continues here\r\n\
ATTENDEE;CN=\"Owner With A Rather Long Display Name\";PARTSTAT=NEEDS-ACTION;R\r\n \
SVP=TRUE:mailto:owner@example.com\r\n\
END:VEVENT\r\n";

    let edited = set_owner_partstat(stored, "owner@example.com", RsvpStatus::Accepted);

    assert_eq!(
        edited.as_deref(),
        Some(
            "BEGIN:VEVENT\r\n\
DESCRIPTION:A long agenda that the server folded at seventy-five octets so \r\n \
it continues here\r\n\
ATTENDEE;CN=\"Owner With A Rather Long Display Name\";PARTSTAT=ACCEPTED;RSVP=\r\n \
TRUE:mailto:owner@example.com\r\n\
END:VEVENT\r\n"
        )
    );
}

#[test]
fn a_quoted_mailto_parameter_does_not_hide_the_owner() {
    let stored = "BEGIN:VEVENT\r\n\
ATTENDEE;SENT-BY=\"mailto:assistant@example.com\";PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
END:VEVENT\r\n";

    let edited = set_owner_partstat(stored, "owner@example.com", RsvpStatus::Declined);

    assert_eq!(
        edited.as_deref(),
        Some(
            "BEGIN:VEVENT\r\n\
ATTENDEE;SENT-BY=\"mailto:assistant@example.com\";PARTSTAT=DECLINED:mailto:ow\r\n \
ner@example.com\r\n\
END:VEVENT\r\n"
        )
    );
}

#[test]
fn an_email_alarm_to_the_owner_stays_untouched() {
    let stored = "BEGIN:VEVENT\r\n\
ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:owner@example.com\r\n\
BEGIN:VALARM\r\n\
ACTION:EMAIL\r\n\
ATTENDEE:mailto:owner@example.com\r\n\
END:VALARM\r\n\
END:VEVENT\r\n";

    let edited = set_owner_partstat(stored, "owner@example.com", RsvpStatus::Accepted);

    assert_eq!(
        edited.as_deref(),
        Some(
            "BEGIN:VEVENT\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
BEGIN:VALARM\r\n\
ACTION:EMAIL\r\n\
ATTENDEE:mailto:owner@example.com\r\n\
END:VALARM\r\n\
END:VEVENT\r\n"
        )
    );
}

#[test]
fn no_edit_when_no_attendee_is_the_owner() {
    let stored = "BEGIN:VEVENT\r\n\
ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:alias@example.com\r\n\
END:VEVENT\r\n";

    let edited = set_owner_partstat(stored, "owner@example.com", RsvpStatus::Accepted);

    assert_eq!(edited, None);
}
