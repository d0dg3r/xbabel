//! Sentences of the **Invitation** assignment on the IMAP mail **Account** card.

use super::*;

impl HubController {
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
}
