//! Visible copy of the native Jitsi **Call**: its join, its **MeetingChat** and its reserved
//! account.

use super::*;

impl HubController {
    /// Refusal of a submitted room password when no native Jitsi join waits for one.
    pub(crate) fn jitsi_password_without_meeting_message(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein Jitsi-Meeting wartet auf ein Passwort.",
            InterfaceLanguage::English => "No Jitsi meeting is waiting for a password.",
        }
    }
}
