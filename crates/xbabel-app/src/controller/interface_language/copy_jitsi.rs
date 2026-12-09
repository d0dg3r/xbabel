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

    /// Refusal of a native Jitsi join while another **Call** is live.
    pub(crate) fn jitsi_join_during_live_call_message(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Ein Call läuft bereits. Erst auflegen, dann dem Jitsi-Meeting beitreten."
            }
            InterfaceLanguage::English => {
                "A Call is already live. Hang up first, then join the Jitsi meeting."
            }
        }
    }

    /// The cockpit button that opens the **MeetingChat** of the live **Call** under Groups.
    pub(crate) fn jitsi_meeting_chat_open_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "In Gruppen öffnen",
            InterfaceLanguage::English => "Open in Groups",
        }
    }

    /// Name of the reserved, Hub-owned Jitsi account. The product name reads the same in both
    /// languages.
    pub(crate) fn jitsi_account_name(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Jitsi",
        }
    }
}
