//! The answer to an **Invitation** event. An event is one when one of its **CalendarSource**s is
//! the **InvitationCalendar** of an IMAP **MailSource** and someone other than that mailbox's
//! login organizes it (`ORGANIZER`). The owner of the answer is that login, not the CalDAV or
//! Google login of the **InvitationCalendar**. The answer goes to the **InvitationCalendar**
//! copy, also when the **UnifiedEvent** merges it with the organizer's own copy.

use super::event_answer::{AnswerWrite, EventAnswer, ReplyRoute};
use super::*;
use xbabel_core::{MailSourceConfig, MailSourceKind};
use xbabel_mail::{SUBMISSION_PORT, SmtpServer};

/// The **InvitationCalendar** copy of an **Invitation** event and whose answer it holds.
pub(super) struct InvitationCopy {
    calendar: CalendarSourceConfig,
    owner_address: String,
    /// The IMAP **MailSource** the **Invitation** came through; its SMTP server sends the reply.
    mail_source: MailSourceConfig,
}

impl HubController {
    /// The **InvitationCalendar** copy of `event`, `None` when `event` is no **Invitation** event.
    pub(super) fn invitation_copy(&self, event: &UnifiedEvent) -> Option<InvitationCopy> {
        let organizer = event.organizer_address.as_deref()?;
        self.config
            .mail_sources
            .iter()
            .filter(|mail| mail.enabled && mail.kind == MailSourceKind::Imap)
            .find_map(|mail| {
                let owner = mail.username.as_deref()?;
                let calendar_id = mail.invitation_calendar_id.as_deref()?;
                if organizer.eq_ignore_ascii_case(owner)
                    || !event.source_ids.iter().any(|id| id == calendar_id)
                {
                    return None;
                }
                let calendar = self
                    .config
                    .calendar_sources
                    .iter()
                    .find(|calendar| calendar.id == calendar_id)?;
                Some(InvitationCopy {
                    calendar: calendar.clone(),
                    owner_address: owner.to_string(),
                    mail_source: mail.clone(),
                })
            })
    }

    /// `event` is an **Invitation** event and no `ATTENDEE` of it is the owner (an alias).
    pub(super) fn invitation_names_no_owner(&self, event: &UnifiedEvent) -> bool {
        self.invitation_copy(event).is_some_and(|copy| {
            !event
                .attendee_addresses
                .iter()
                .any(|address| address.eq_ignore_ascii_case(&copy.owner_address))
        })
    }

    /// The answer to an **Invitation** event, to run in the background: Accept or Maybe change
    /// only the owner's own `ATTENDEE` in the **InvitationCalendar** copy, Decline removes the
    /// copy; then the reply goes to the organizer.
    pub(super) fn invitation_answer(
        &self,
        selected: &UnifiedEvent,
        copy: InvitationCopy,
        status: RsvpStatus,
    ) -> EventAnswer {
        let uid = selected
            .ical_uid
            .clone()
            .unwrap_or_else(|| selected.id.clone());
        let href = invitation_copy_href(selected, &copy.calendar, &uid);
        let server = SmtpServer {
            host: super::invitations::smtp_host(&copy.mail_source).to_string(),
            port: SUBMISSION_PORT,
        };
        EventAnswer {
            event_id: selected.id.clone(),
            status,
            calendar: copy.calendar,
            uid,
            href,
            write: AnswerWrite::Invitation {
                owner_address: copy.owner_address,
                reply: Box::new(ReplyRoute {
                    subject: self.invitation_reply_subject(status, &selected.title),
                    mail_source: copy.mail_source,
                    server,
                }),
            },
        }
    }

    /// A Decline landed: the copy is gone from the **InvitationCalendar**. A failed reply shows
    /// on the event, or on the IMAP **MailSource** row when no event is left to show it on.
    pub(super) fn apply_declined_invitation(
        &mut self,
        event: UnifiedEvent,
        calendar: &CalendarSourceConfig,
        mail_source: &MailSourceConfig,
        reply: Option<Result<(), String>>,
    ) -> Result<(), StoreError> {
        let event_id = event.id.clone();
        let left_the_hub = event.source_ids.iter().all(|id| id == &calendar.id);
        self.drop_invitation_copy(event, calendar)?;
        match reply {
            Some(Err(message)) if left_the_hub => {
                let message = self.calendar_invitation_reply_failed(&message);
                self.last_mail_sync_errors.push(xbabel_mail::MailSyncError {
                    source_id: mail_source.id.clone(),
                    source_name: mail_source.name.clone(),
                    message,
                });
            }
            Some(sent) => self.keep_invitation_reply_outcome(&event_id, sent),
            None => {}
        }
        Ok(())
    }
}

impl HubController {
    /// Keeps why the reply failed for the inspector of `event_id`; a sent one clears it.
    pub(super) fn keep_invitation_reply_outcome(
        &mut self,
        event_id: &str,
        sent: Result<(), String>,
    ) {
        match sent {
            Ok(()) => {
                self.invitation_reply_errors.remove(event_id);
            }
            Err(message) => {
                self.invitation_reply_errors
                    .insert(event_id.to_string(), message);
            }
        }
    }

    /// The declined copy is gone from the **InvitationCalendar**: the **UnifiedEvent** keeps
    /// its other **CalendarSource**s, or leaves the store when none is left.
    fn drop_invitation_copy(
        &mut self,
        mut event: UnifiedEvent,
        calendar: &CalendarSourceConfig,
    ) -> Result<(), StoreError> {
        event.source_ids.retain(|id| id != &calendar.id);
        if event.source_ids.is_empty() {
            return self.store.delete_unified_event(&event.id);
        }
        self.store.upsert_unified_event(&event)
    }
}

/// Where the **InvitationCalendar** copy lives. The merge keeps the href of the copy it met
/// first, so the stored href is this copy's only when the **InvitationCalendar** is the first
/// **CalendarSource** of the event. Otherwise a CalDAV copy lives where the **Invitation**
/// write put it (`invitation_object_url`).
fn invitation_copy_href(
    event: &UnifiedEvent,
    calendar: &CalendarSourceConfig,
    uid: &str,
) -> Option<String> {
    if event.source_ids.first() == Some(&calendar.id) {
        return event.remote_href.clone();
    }
    match calendar.kind {
        CalendarSourceKind::CalDav => Some(
            xbabel_calendar::invitation_write::invitation_object_url(&calendar.url, uid),
        ),
        _ => None,
    }
}

impl HubController {
    /// «Antwort an den Organisator nicht gesendet: …» when the last reply to the organizer of
    /// `event` failed.
    pub(super) fn invitation_reply_error(&self, event: &UnifiedEvent) -> Option<String> {
        self.invitation_reply_errors
            .get(&event.id)
            .map(|message| self.calendar_invitation_reply_failed(message))
    }
}
