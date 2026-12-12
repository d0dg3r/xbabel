//! The answer to an **Invitation** event. An event is one when one of its **CalendarSource**s is
//! the **InvitationCalendar** of an IMAP **MailSource** and someone other than that mailbox's
//! login organizes it (`ORGANIZER`). The owner of the answer is that login, not the CalDAV or
//! Google login of the **InvitationCalendar**. The answer goes to the **InvitationCalendar**
//! copy, also when the **UnifiedEvent** merges it with the organizer's own copy.

use super::*;
use xbabel_core::MailSourceKind;

/// The **InvitationCalendar** copy of an **Invitation** event and whose answer it holds.
pub(super) struct InvitationCopy {
    calendar: CalendarSourceConfig,
    owner_address: String,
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
                })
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
        let href = selected.remote_href.clone();
        match rsvp_on_source(
            &copy.calendar,
            &self.secrets,
            &uid,
            &copy.owner_address,
            status,
            href.as_deref(),
        ) {
            Ok(_) => selected.rsvp_status = Some(status),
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
