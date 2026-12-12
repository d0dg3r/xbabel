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

    /// Label of the SMTP server for the replies on the IMAP mail **Account** card.
    pub fn settings_invitation_smtp_host_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Antworten auf Einladungen senden über",
            InterfaceLanguage::English => "Send invitation replies through",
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

    /// Subject (and text) of the reply mail to an **Invitation**'s organizer.
    pub(crate) fn invitation_reply_subject(&self, status: RsvpStatus, summary: &str) -> String {
        let answer = match (self.interface_language, status) {
            (InterfaceLanguage::German, RsvpStatus::Accepted) => "Zugesagt",
            (InterfaceLanguage::German, RsvpStatus::Tentative) => "Vielleicht",
            (InterfaceLanguage::German, RsvpStatus::Declined) => "Abgesagt",
            (InterfaceLanguage::German, RsvpStatus::NeedsAction) => "Offen",
            (InterfaceLanguage::English, RsvpStatus::Accepted) => "Accepted",
            (InterfaceLanguage::English, RsvpStatus::Tentative) => "Tentative",
            (InterfaceLanguage::English, RsvpStatus::Declined) => "Declined",
            (InterfaceLanguage::English, RsvpStatus::NeedsAction) => "Open",
        };
        format!("{answer}: {summary}")
    }

    /// Inspector line of an **Invitation** event whose reply to the organizer failed.
    pub fn calendar_invitation_reply_failed(&self, message: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Antwort an den Organisator nicht gesendet: {message}")
            }
            InterfaceLanguage::English => format!("Reply to the organizer not sent: {message}"),
        }
    }
}
