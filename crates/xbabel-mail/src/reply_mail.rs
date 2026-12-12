//! The mail that carries an iTIP `METHOD:REPLY` to the organizer of an **Invitation**:
//! `multipart/alternative` with a short text part and the `text/calendar; method=REPLY` part,
//! as calendar clients (Outlook, Google, Apple) expect it (RFC 6047 iMIP).

use std::time::{Duration, UNIX_EPOCH};

use lettre::Message;
use lettre::message::header::ContentType;
use lettre::message::{MultiPart, SinglePart};

/// What the reply mail says, and between whom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplyMail {
    /// The **Account** address (the IMAP login).
    pub from: String,
    /// The organizer.
    pub to: String,
    pub subject: String,
    /// The short text part.
    pub text: String,
    /// The iCalendar `METHOD:REPLY` text.
    pub calendar: String,
}

/// The parts of a mail that differ on every send: its `Date`, the multipart boundary and the
/// `Message-ID` (with angle brackets).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MimeStamp {
    pub date_epoch_secs: i64,
    pub boundary: String,
    pub message_id: String,
}

/// The reply as a message for the SMTP transport.
pub(crate) fn reply_message(mail: &ReplyMail, stamp: &MimeStamp) -> Result<Message, String> {
    let calendar_type = ContentType::parse("text/calendar; method=REPLY; charset=utf-8")
        .map_err(|err| format!("calendar content type: {err}"))?;
    let date = UNIX_EPOCH + Duration::from_secs(u64::try_from(stamp.date_epoch_secs).unwrap_or(0));
    Message::builder()
        .from(
            mail.from
                .parse()
                .map_err(|err| format!("sender address {}: {err}", mail.from))?,
        )
        .to(mail
            .to
            .parse()
            .map_err(|err| format!("organizer address {}: {err}", mail.to))?)
        .subject(mail.subject.clone())
        .date(date)
        .message_id(Some(stamp.message_id.clone()))
        .multipart(
            MultiPart::alternative()
                .boundary(stamp.boundary.clone())
                .singlepart(SinglePart::plain(mail.text.clone()))
                .singlepart(
                    SinglePart::builder()
                        .header(calendar_type)
                        .body(mail.calendar.clone()),
                ),
        )
        .map_err(|err| format!("reply mail: {err}"))
}

/// The reply as MIME text, as it goes over the wire.
pub fn reply_mime(mail: &ReplyMail, stamp: &MimeStamp) -> Result<String, String> {
    let message = reply_message(mail, stamp)?;
    Ok(String::from_utf8_lossy(&message.formatted()).into_owned())
}
