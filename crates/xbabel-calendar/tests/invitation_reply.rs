//! The iTIP `METHOD:REPLY` (RFC 5546 3.2.3) the owner sends the organizer of an **Invitation**
//! (account-calendars 09): the event's identity, the organizer, and only the owner's own
//! `ATTENDEE` with the answer.
use xbabel_calendar::ics::parse_stored_invitation;
use xbabel_calendar::invitation_reply::invitation_reply;
use xbabel_core::RsvpStatus;

/// 2026-12-12 10:00 UTC, the moment of the answer.
const ANSWERED_AT: i64 = 1_797_069_600;

/// The **Invitation** as the **InvitationCalendar** stores it.
const STORED: &str = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//Example//Server//EN\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:2\r\n\
DTSTAMP:20261201T080000Z\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
SUMMARY:Planung\r\n\
DESCRIPTION:Agenda\r\n\
LOCATION:Raum 4\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Bob;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn a_reply_carries_the_identity_the_organizer_and_only_the_owner_with_the_answer() {
    let invitation = parse_stored_invitation(STORED).expect("stored invitation");

    let reply = invitation_reply(
        &invitation,
        "owner@example.com",
        RsvpStatus::Accepted,
        ANSWERED_AT,
    );

    assert_eq!(
        reply.as_deref(),
        Some(
            "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
PRODID:-//xbabel//Invitation reply//EN\r\n\
METHOD:REPLY\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
SEQUENCE:2\r\n\
DTSTAMP:20261212T100000Z\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
SUMMARY:Planung\r\n\
ORGANIZER;CN=Ada:mailto:organizer@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n"
        )
    );
}

#[test]
fn a_reply_to_an_all_day_invitation_keeps_its_dates() {
    let stored = STORED
        .replace("DTSTART:20261215T090000Z", "DTSTART;VALUE=DATE:20261215")
        .replace("DTEND:20261215T093000Z", "DTEND;VALUE=DATE:20261216");
    let invitation = parse_stored_invitation(&stored).expect("stored invitation");

    let reply = invitation_reply(
        &invitation,
        "owner@example.com",
        RsvpStatus::Tentative,
        ANSWERED_AT,
    )
    .expect("reply");

    assert!(
        reply.contains(
            "DTSTART;VALUE=DATE:20261215\r\nDTEND;VALUE=DATE:20261216\r\nSUMMARY:Planung\r\n"
        ),
        "{reply}"
    );
}
