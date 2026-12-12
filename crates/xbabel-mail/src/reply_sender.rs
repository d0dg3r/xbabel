//! The seam between the **Hub** and SMTP for the reply to an **Invitation**: the **Hub** says
//! who answers what and through which server; the live sender stamps the time, builds the
//! iTIP `METHOD:REPLY` and its mail, and sends it. A fake records the replies in tests.

use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use xbabel_calendar::invitation_reply::invitation_reply;
use xbabel_core::{Invitation, RsvpStatus};

use crate::reply_mail::{MimeStamp, ReplyMail};
use crate::smtp_reply::{SmtpLogin, SmtpServer, send_reply_mail};

/// The SMTP submission port (STARTTLS).
pub const SUBMISSION_PORT: u16 = 587;

/// One answer to an **Invitation**, for its organizer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationReply {
    /// The **Invitation** as the **InvitationCalendar** stored it before the answer.
    pub invitation: Invitation,
    /// The owner: the IMAP login, sender of the mail and the `ATTENDEE` that answers.
    pub owner_address: String,
    pub status: RsvpStatus,
    pub subject: String,
    pub text: String,
}

/// Sends the reply to an **Invitation**'s organizer.
pub trait InvitationReplySender {
    fn send_invitation_reply(
        &self,
        server: &SmtpServer,
        login: &SmtpLogin,
        reply: &InvitationReply,
    ) -> Result<(), String>;
}

/// Sends over SMTP submission with STARTTLS.
#[derive(Debug, Clone, Default)]
pub struct LiveSmtpSender {
    /// Certificates trusted beside the system roots (a test server's); empty in the **Hub**.
    pub trusted_roots_pem: Vec<Vec<u8>>,
}

impl InvitationReplySender for LiveSmtpSender {
    fn send_invitation_reply(
        &self,
        server: &SmtpServer,
        login: &SmtpLogin,
        reply: &InvitationReply,
    ) -> Result<(), String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .unwrap_or(0);
        let organizer = reply
            .invitation
            .organizer
            .clone()
            .ok_or_else(|| "the invitation names no organizer".to_string())?;
        let calendar = invitation_reply(&reply.invitation, &reply.owner_address, reply.status, now)
            .ok_or_else(|| format!("the invitation does not name {}", reply.owner_address))?;
        let mail = ReplyMail {
            from: reply.owner_address.clone(),
            to: organizer,
            subject: reply.subject.clone(),
            text: reply.text.clone(),
            calendar,
        };
        let token = uuid::Uuid::new_v4().simple().to_string();
        let domain = reply
            .owner_address
            .rsplit_once('@')
            .map(|(_, domain)| domain)
            .unwrap_or("localhost");
        let stamp = MimeStamp {
            date_epoch_secs: now,
            boundary: format!("xbabel-{token}"),
            message_id: format!("<{token}@{domain}>"),
        };
        send_reply_mail(server, login, &mail, &stamp, &self.trusted_roots_pem)
    }
}

/// One reply a `FakeReplySender` was handed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentReply {
    pub server: SmtpServer,
    pub login: SmtpLogin,
    pub reply: InvitationReply,
}

/// Records every reply; with `refuse_with`, every send fails with that error. Clones share
/// the record.
#[derive(Debug, Clone, Default)]
pub struct FakeReplySender {
    sent: Arc<Mutex<Vec<SentReply>>>,
    refuse_with: Option<String>,
}

impl FakeReplySender {
    /// A sender whose every send fails with `message`.
    pub fn refusing(message: &str) -> Self {
        Self {
            refuse_with: Some(message.to_string()),
            ..Self::default()
        }
    }

    pub fn sent(&self) -> Vec<SentReply> {
        self.sent
            .lock()
            .map(|sent| sent.clone())
            .unwrap_or_default()
    }
}

impl InvitationReplySender for FakeReplySender {
    fn send_invitation_reply(
        &self,
        server: &SmtpServer,
        login: &SmtpLogin,
        reply: &InvitationReply,
    ) -> Result<(), String> {
        if let Ok(mut sent) = self.sent.lock() {
            sent.push(SentReply {
                server: server.clone(),
                login: login.clone(),
                reply: reply.clone(),
            });
        }
        match &self.refuse_with {
            Some(message) => Err(message.clone()),
            None => Ok(()),
        }
    }
}
