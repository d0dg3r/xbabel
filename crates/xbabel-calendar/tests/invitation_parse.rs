//! An iTIP iCalendar text becomes an **Invitation** (account-calendars 06).

use xbabel_calendar::ics::parse_invitation;
use xbabel_core::{InvitationAttendee, InvitationMethod, MeetingLink, MeetingPlatform, RsvpStatus};

/// A Teams invitation as it arrives by mail: CRLF lines, one folded `DESCRIPTION`.
const TEAMS_REQUEST: &str = "BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
PRODID:Microsoft Exchange Server 2010\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
ORGANIZER;CN=Ada Organizer:mailto:organizer@example.com\r\n\
ATTENDEE;ROLE=REQ-PARTICIPANT;PARTSTAT=NEEDS-ACTION;RSVP=TRUE;CN=Owner:mailto:ow\r\n ner@example.com\r\n\
ATTENDEE;ROLE=OPT-PARTICIPANT;PARTSTAT=ACCEPTED;CN=Bob:mailto:bob@example.com\r\n\
DESCRIPTION:Agenda\\nJoin: https://teams.microsoft.com/l/meetup-join/19%3amee\r\n ting_abc\r\n\
UID:040000008200E00074C5B7101A82E008\r\n\
SUMMARY:Test\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
LOCATION:Microsoft Teams Meeting\r\n\
SEQUENCE:2\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn an_itip_request_is_an_invitation_with_its_uid_and_sequence() {
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    assert_eq!(invitation.method, InvitationMethod::Request);
    assert_eq!(invitation.uid, "040000008200E00074C5B7101A82E008");
    assert_eq!(invitation.sequence, 2);
}

#[test]
fn a_published_calendar_is_no_invitation() {
    let published = TEAMS_REQUEST.replace("METHOD:REQUEST", "METHOD:PUBLISH");

    assert_eq!(parse_invitation(&published), None);
}

#[test]
fn the_invitation_names_its_organizer() {
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    assert_eq!(
        invitation.organizer.as_deref(),
        Some("organizer@example.com")
    );
    assert_eq!(invitation.organizer_name.as_deref(), Some("Ada Organizer"));
}

#[test]
fn every_attendee_comes_with_its_partstat() {
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    assert_eq!(
        invitation.attendees,
        vec![
            InvitationAttendee {
                address: "owner@example.com".into(),
                name: Some("Owner".into()),
                partstat: Some(RsvpStatus::NeedsAction),
            },
            InvitationAttendee {
                address: "bob@example.com".into(),
                name: Some("Bob".into()),
                partstat: Some(RsvpStatus::Accepted),
            },
        ]
    );
}

#[test]
fn the_invitation_carries_summary_description_and_location() {
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    assert_eq!(invitation.summary, "Test");
    assert_eq!(
        invitation.description.as_deref(),
        Some("Agenda\nJoin: https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc")
    );
    assert_eq!(
        invitation.location.as_deref(),
        Some("Microsoft Teams Meeting")
    );
}

#[test]
fn the_invitation_starts_and_ends_at_its_utc_times() {
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    assert_eq!(invitation.start_epoch_secs, 1_797_325_200);
    assert_eq!(invitation.end_epoch_secs, 1_797_327_000);
}

#[test]
fn the_meeting_link_is_the_teams_join_url_of_the_description() {
    let invitation = parse_invitation(TEAMS_REQUEST).expect("invitation");

    assert_eq!(
        invitation.meeting_link,
        Some(MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc".into(),
        })
    );
}
