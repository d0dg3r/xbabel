//! The answer to an **Invitation** event. An event is one when one of its **CalendarSource**s is
//! the **InvitationCalendar** of an IMAP **MailSource** and someone other than that mailbox's
//! login organizes it (`ORGANIZER`). The owner of the answer is that login, not the CalDAV or
//! Google login of the **InvitationCalendar**. The answer goes to the **InvitationCalendar**
//! copy, also when the **UnifiedEvent** merges it with the organizer's own copy.

use super::*;
use xbabel_core::{MailSourceConfig, MailSourceKind};
use xbabel_mail::{InvitationReply, SUBMISSION_PORT, SmtpLogin, SmtpServer};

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

    /// Accept or Maybe on an **Invitation** event: only the owner's own `ATTENDEE` in the
    /// **InvitationCalendar** copy changes.
    pub(super) fn answer_invitation(
        &mut self,
        mut selected: UnifiedEvent,
        copy: InvitationCopy,
        status: RsvpStatus,
    ) -> Result<(), StoreError> {
        let uid = selected
            .ical_uid
            .clone()
            .unwrap_or_else(|| selected.id.clone());
        let href = invitation_copy_href(&selected, &copy.calendar, &uid);
        if status == RsvpStatus::Declined {
            let result = match href.as_deref() {
                Some(href) => {
                    xbabel_calendar::sync::decline_on_source(&copy.calendar, &self.secrets, href)
                }
                None => Err(format!("no stored copy of {uid}")),
            };
            match result {
                Ok(stored) => {
                    let reply = stored.map(|stored| {
                        xbabel_calendar::ics::parse_stored_invitation(&stored)
                            .ok_or_else(|| "the stored invitation cannot be read".to_string())
                            .and_then(|invitation| {
                                self.send_invitation_reply(&copy, invitation, status)
                            })
                    });
                    let event_id = selected.id.clone();
                    let left_the_hub = selected.source_ids.iter().all(|id| id == &copy.calendar.id);
                    self.drop_invitation_copy(selected, &copy.calendar)?;
                    match reply {
                        // No event is left to show it on: the mailbox row shows it.
                        Some(Err(message)) if left_the_hub => {
                            let message = self.calendar_invitation_reply_failed(&message);
                            self.last_mail_sync_errors.push(xbabel_mail::MailSyncError {
                                source_id: copy.mail_source.id.clone(),
                                source_name: copy.mail_source.name.clone(),
                                message,
                            });
                        }
                        Some(sent) => self.keep_invitation_reply_outcome(&event_id, sent),
                        None => {}
                    }
                }
                Err(message) => self.last_sync_errors.push(SourceSyncError {
                    source_id: copy.calendar.id.clone(),
                    source_name: copy.calendar.name.clone(),
                    message,
                }),
            }
            return self.refresh_from_store();
        }
        match xbabel_calendar::sync::answer_invitation_on_source(
            &copy.calendar,
            &self.secrets,
            &uid,
            &copy.owner_address,
            status,
            href.as_deref(),
        ) {
            Ok(answered) => {
                selected.rsvp_status = Some(status);
                if let Some(invitation) = answered {
                    let sent = self.send_invitation_reply(&copy, invitation, status);
                    self.keep_invitation_reply_outcome(&selected.id, sent);
                }
            }
            Err(message) => self.last_sync_errors.push(SourceSyncError {
                source_id: copy.calendar.id.clone(),
                source_name: copy.calendar.name.clone(),
                message,
            }),
        }
        self.store.upsert_unified_event(&selected)?;
        self.refresh_from_store()
    }
}

impl HubController {
    /// Keeps why the reply failed for the inspector of `event_id`; a sent one clears it.
    fn keep_invitation_reply_outcome(&mut self, event_id: &str, sent: Result<(), String>) {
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

    /// Sends the organizer the owner's answer to `invitation`, from the IMAP login through the
    /// SMTP server of its **MailSource** (port 587, STARTTLS, the IMAP keyring password).
    fn send_invitation_reply(
        &self,
        copy: &InvitationCopy,
        invitation: xbabel_core::Invitation,
        status: RsvpStatus,
    ) -> Result<(), String> {
        let mail = &copy.mail_source;
        let password =
            xbabel_mail::imap_mail::load_imap_password(&self.secrets, &mail.account_id, &mail.id)
                .map_err(|err| err.message)?
                .ok_or_else(|| "missing IMAP password in secret store".to_string())?;
        let subject = self.invitation_reply_subject(status, &invitation.summary);
        let reply = InvitationReply {
            text: subject.clone(),
            subject,
            invitation,
            owner_address: copy.owner_address.clone(),
            status,
        };
        self.invitation_reply_sender.send_invitation_reply(
            &SmtpServer {
                host: super::invitations::smtp_host(mail).to_string(),
                port: SUBMISSION_PORT,
            },
            &SmtpLogin {
                username: copy.owner_address.clone(),
                password,
            },
            &reply,
        )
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
