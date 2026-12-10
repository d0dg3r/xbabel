//! Visible copy of the status error above Chats, Calls and the **Call** cockpit.

use super::*;
use crate::controller::chats::StatusErrorKind;

impl HubController {
    /// One sentence per failure kind; it names the **Provider** and says what still works.
    pub(crate) fn status_error_sentence(&self, kind: StatusErrorKind, provider: &str) -> String {
        match (kind, self.interface_language) {
            (StatusErrorKind::DirectorySearchFailed, InterfaceLanguage::German) => format!(
                "Die Personensuche von {provider} antwortet gerade nicht. Chats und Anrufe funktionieren weiter."
            ),
            (StatusErrorKind::DirectorySearchFailed, InterfaceLanguage::English) => format!(
                "{provider} people search is not answering right now. Chats and calls still work."
            ),
            (StatusErrorKind::InboxFailed, InterfaceLanguage::German) => format!(
                "Die Chats von {provider} lassen sich gerade nicht laden. Bereits geladene Chats und Anrufe bleiben verfügbar."
            ),
            (StatusErrorKind::InboxFailed, InterfaceLanguage::English) => format!(
                "{provider} chats cannot load right now. Chats already loaded and calls stay available."
            ),
            (StatusErrorKind::SignInNeeded, InterfaceLanguage::German) => format!(
                "{provider} braucht eine neue Anmeldung. Bereits geladene Chats bleiben sichtbar."
            ),
            (StatusErrorKind::SignInNeeded, InterfaceLanguage::English) => {
                format!("{provider} needs you to sign in again. Chats already loaded stay visible.")
            }
            (StatusErrorKind::SessionFailed, InterfaceLanguage::German) => format!(
                "Die Sitzung von {provider} meldet einen Fehler. Öffne das Fenster oder melde dich neu an."
            ),
            (StatusErrorKind::SessionFailed, InterfaceLanguage::English) => format!(
                "The {provider} session reported an error. Open the window or sign in again."
            ),
        }
    }
}
