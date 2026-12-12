//! Sentences of the **Invitation** assignment on the IMAP mail **Account** card, and of an
//! **Invitation** event in the calendar inspector.

use super::*;

impl HubController {
    /// Label of the **InvitationCalendar** choice on the IMAP mail **Account** card.
    pub fn settings_invitation_calendar_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Einladungen eintragen in",
            InterfaceLanguage::English => "Add invitations to",
        }
    }

    /// An **InvitationCalendar** must be a switched-on, writable CalDAV or Google calendar.
    pub fn settings_invitation_calendar_not_eligible(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Einladungen lassen sich nur in einen eingeschalteten, beschreibbaren CalDAV- oder Google-Kalender eintragen"
            }
            InterfaceLanguage::English => {
                "Invitations can only go into a switched-on, writable CalDAV or Google calendar"
            }
        }
    }

    /// Inspector note of an **Invitation** event that names no `ATTENDEE` with the IMAP login.
    pub fn calendar_invitation_not_named(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Diese Einladung nennt dich nicht als Teilnehmer",
            InterfaceLanguage::English => "This invitation does not name you as an attendee",
        }
    }
}
