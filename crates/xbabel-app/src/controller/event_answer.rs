//! An answer (Accept, Maybe, Decline) to a **UnifiedEvent** runs in the background, as the
//! Hub's sync does (CODING_STANDARDS «No waiting on the UI side»).
//!
//! `rsvp_selected_event` builds an `EventAnswer` on the click: plain data, no network call, no
//! keyring read. The shell runs it with `run_event_answer` on the background executor (its own
//! keyring, the live SMTP sender): the calendar write, then for an **Invitation** the keyring
//! read of the IMAP password and the reply to the organizer. `apply_event_answer` takes the
//! result back on the Hub side.

use super::*;
use xbabel_core::{Invitation, MailSourceConfig, SecretStore};
use xbabel_mail::{InvitationReply, InvitationReplySender, SmtpLogin, SmtpServer};

/// What one answer writes, built on the click. A snapshot: the config may change meanwhile.
#[derive(Debug, Clone)]
pub struct EventAnswer {
    pub(super) event_id: String,
    pub(super) status: RsvpStatus,
    /// The **CalendarSource** the answer is written to.
    pub(super) calendar: CalendarSourceConfig,
    pub(super) uid: String,
    pub(super) href: Option<String>,
    pub(super) write: AnswerWrite,
}

#[derive(Debug, Clone)]
pub(super) enum AnswerWrite {
    /// A plain RSVP as `attendee` (the **CalendarSource** login).
    Rsvp { attendee: String },
    /// The owner's answer in the **InvitationCalendar** copy, then the reply to the organizer.
    Invitation {
        owner_address: String,
        reply: Box<ReplyRoute>,
    },
}

/// Where the reply to an **Invitation**'s organizer goes: from the IMAP login through the SMTP
/// server of its **MailSource**.
#[derive(Debug, Clone)]
pub(super) struct ReplyRoute {
    pub(super) mail_source: MailSourceConfig,
    pub(super) server: SmtpServer,
    pub(super) subject: String,
}

/// What the background run of an `EventAnswer` brought back.
#[derive(Debug)]
pub struct AnsweredEvent {
    answer: EventAnswer,
    written: Result<(), String>,
    /// The reply to the organizer; `None` when none was due.
    reply: Option<Result<(), String>>,
}

/// Runs `answer` off the UI side: the calendar write, then for an **Invitation** the reply.
pub fn run_event_answer(
    answer: EventAnswer,
    secrets: &dyn SecretStore,
    sender: &dyn InvitationReplySender,
) -> AnsweredEvent {
    let (written, reply) = match &answer.write {
        AnswerWrite::Rsvp { attendee } => (
            xbabel_calendar::sync::rsvp_on_source(
                &answer.calendar,
                secrets,
                &answer.uid,
                attendee,
                answer.status,
                answer.href.as_deref(),
            )
            .map(|_| ()),
            None,
        ),
        AnswerWrite::Invitation {
            owner_address,
            reply,
        } => run_invitation_answer(&answer, owner_address, reply, secrets, sender),
    };
    AnsweredEvent {
        answer,
        written,
        reply,
    }
}

/// Accept and Maybe change the owner's `ATTENDEE` in the **InvitationCalendar** copy, Decline
/// removes the copy; a written answer is then sent to the organizer.
fn run_invitation_answer(
    answer: &EventAnswer,
    owner_address: &str,
    route: &ReplyRoute,
    secrets: &dyn SecretStore,
    sender: &dyn InvitationReplySender,
) -> (Result<(), String>, Option<Result<(), String>>) {
    let answered = if answer.status == RsvpStatus::Declined {
        match answer.href.as_deref() {
            Some(href) => xbabel_calendar::sync::decline_on_source(&answer.calendar, secrets, href)
                .map(|stored| {
                    stored.map(|stored| {
                        xbabel_calendar::ics::parse_stored_invitation(&stored)
                            .ok_or_else(|| "the stored invitation cannot be read".to_string())
                    })
                }),
            None => Err(format!("no stored copy of {}", answer.uid)),
        }
    } else {
        xbabel_calendar::sync::answer_invitation_on_source(
            &answer.calendar,
            secrets,
            &answer.uid,
            owner_address,
            answer.status,
            answer.href.as_deref(),
        )
        .map(|answered| answered.map(Ok))
    };
    match answered {
        Ok(invitation) => (
            Ok(()),
            invitation.map(|invitation| {
                invitation.and_then(|invitation| {
                    send_reply(
                        route,
                        owner_address,
                        invitation,
                        answer.status,
                        secrets,
                        sender,
                    )
                })
            }),
        ),
        Err(message) => (Err(message), None),
    }
}

/// Sends the organizer the owner's answer to `invitation` (port 587, STARTTLS, the IMAP keyring
/// password).
fn send_reply(
    route: &ReplyRoute,
    owner_address: &str,
    invitation: Invitation,
    status: RsvpStatus,
    secrets: &dyn SecretStore,
    sender: &dyn InvitationReplySender,
) -> Result<(), String> {
    let mail = &route.mail_source;
    let password = xbabel_mail::imap_mail::load_imap_password(secrets, &mail.account_id, &mail.id)
        .map_err(|err| err.message)?
        .ok_or_else(|| "missing IMAP password in secret store".to_string())?;
    let reply = InvitationReply {
        text: route.subject.clone(),
        subject: route.subject.clone(),
        invitation,
        owner_address: owner_address.to_string(),
        status,
    };
    sender.send_invitation_reply(
        &route.server,
        &SmtpLogin {
            username: owner_address.to_string(),
            password,
        },
        &reply,
    )
}

impl HubController {
    /// The background run of an answer landed: a written answer becomes the event's; a failed
    /// write shows as a sync error of its **CalendarSource** and the old answer stays.
    pub fn apply_event_answer(&mut self, answered: AnsweredEvent) -> Result<(), StoreError> {
        let AnsweredEvent {
            answer,
            written,
            reply,
        } = answered;
        self.pending_answers.remove(&answer.event_id);
        if let Err(message) = written {
            self.last_sync_errors.push(SourceSyncError {
                source_id: answer.calendar.id.clone(),
                source_name: answer.calendar.name.clone(),
                message,
            });
            // The answer before the click stays: the store never took the new one.
            return self.refresh_from_store();
        }
        let Some(mut event) = self
            .cached_events
            .iter()
            .find(|event| event.id == answer.event_id)
            .cloned()
        else {
            return self.refresh_from_store();
        };
        if let AnswerWrite::Invitation { reply: route, .. } = &answer.write
            && answer.status == RsvpStatus::Declined
        {
            self.apply_declined_invitation(event, &answer.calendar, &route.mail_source, reply)?;
            return self.refresh_from_store();
        }
        event.rsvp_status = Some(answer.status);
        if let Some(sent) = reply {
            self.keep_invitation_reply_outcome(&event.id, sent);
        }
        self.store.upsert_unified_event(&event)?;
        self.refresh_from_store()
    }
}
