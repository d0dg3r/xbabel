//! The iCalendar text of a raw MIME **MailMessage** (account-calendars 06).

use xbabel_mail::calendar_text_from_mime;

/// RFC 2046: the line break before a boundary delimiter belongs to the delimiter.
#[test]
fn an_inline_quoted_printable_calendar_part_is_returned_decoded() {
    let raw = "From: organizer@example.com\r\n\
To: owner@example.com\r\n\
Subject: Test\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/alternative;\r\n boundary=\"_000_alt_\"\r\n\
\r\n\
--_000_alt_\r\n\
Content-Type: text/plain; charset=\"utf-8\"\r\n\
Content-Transfer-Encoding: 7bit\r\n\
\r\n\
Join the meeting.\r\n\
--_000_alt_\r\n\
Content-Type: text/calendar; charset=\"utf-8\"; method=REQUEST\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\
\r\n\
BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Planung f=C3=BCr Q1 mit einer sehr langen Zeile, die der Mailer umbri=\r\n\
cht\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n\
--_000_alt_--\r\n";

    assert_eq!(
        calendar_text_from_mime(raw).as_deref(),
        Some(
            "BEGIN:VCALENDAR\r\n\
METHOD:REQUEST\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Planung für Q1 mit einer sehr langen Zeile, die der Mailer umbricht\r\n\
END:VEVENT\r\n\
END:VCALENDAR"
        )
    );
}

#[test]
fn a_base64_ics_attachment_is_returned_decoded() {
    // «BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nEND:VCALENDAR\r\n» in base64, wrapped at 20.
    let raw = "Subject: Einladung\r\n\
Content-Type: multipart/mixed; boundary=mixed-1\r\n\
\r\n\
--mixed-1\r\n\
Content-Type: text/plain\r\n\
\r\n\
Siehe Anhang.\r\n\
--mixed-1\r\n\
Content-Type: application/octet-stream; name=\"invite.ics\"\r\n\
Content-Disposition: attachment;\r\n\tfilename=\"invite.ics\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
QkVHSU46VkNBTEVOREFS\r\n\
DQpNRVRIT0Q6UkVRVUVT\r\n\
VA0KRU5EOlZDQUxFTkRB\r\n\
Ug0K\r\n\
--mixed-1--\r\n";

    assert_eq!(
        calendar_text_from_mime(raw).as_deref(),
        Some("BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nEND:VCALENDAR\r\n")
    );
}

#[test]
fn a_message_without_a_calendar_part_returns_none() {
    let raw = "Subject: Hallo\r\n\
Content-Type: multipart/mixed; boundary=b1\r\n\
\r\n\
--b1\r\n\
Content-Type: text/plain\r\n\
\r\n\
Nur Text.\r\n\
--b1\r\n\
Content-Type: application/pdf; name=\"agenda.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0=\r\n\
--b1--\r\n";

    assert_eq!(calendar_text_from_mime(raw), None);
}
