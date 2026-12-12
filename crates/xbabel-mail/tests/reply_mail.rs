//! The mail that carries an iTIP `METHOD:REPLY` to the organizer (account-calendars 09):
//! `multipart/alternative` with a short text part and a `text/calendar; method=REPLY` part,
//! from the **Account** address to the organizer.

use xbabel_mail::{MimeStamp, ReplyMail, reply_mime};

const CALENDAR: &str = "BEGIN:VCALENDAR\r\n\
METHOD:REPLY\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn a_reply_mail_is_multipart_alternative_with_text_and_the_calendar_reply() {
    let mail = ReplyMail {
        from: "owner@example.com".into(),
        to: "organizer@example.com".into(),
        subject: "Accepted: Planung".into(),
        text: "Accepted: Planung".into(),
        calendar: CALENDAR.into(),
    };
    let stamp = MimeStamp {
        date_epoch_secs: 1_797_069_600,
        boundary: "reply-boundary-1".into(),
        message_id: "<reply-1@example.com>".into(),
    };

    let mime = reply_mime(&mail, &stamp).expect("mime");

    assert_eq!(
        mime,
        "From: owner@example.com\r\n\
To: organizer@example.com\r\n\
Subject: Accepted: Planung\r\n\
Date: Sat, 12 Dec 2026 10:00:00 +0000\r\n\
Message-ID: <reply-1@example.com>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/alternative; boundary=\"reply-boundary-1\"\r\n\
\r\n\
--reply-boundary-1\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
Content-Transfer-Encoding: 7bit\r\n\
\r\n\
Accepted: Planung\r\n\
--reply-boundary-1\r\n\
Content-Type: text/calendar; method=REPLY; charset=utf-8\r\n\
Content-Transfer-Encoding: 7bit\r\n\
\r\n\
BEGIN:VCALENDAR\r\n\
METHOD:REPLY\r\n\
BEGIN:VEVENT\r\n\
UID:inv-1@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n\
\r\n\
--reply-boundary-1--\r\n"
    );
}
