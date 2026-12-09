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
        }
    }
}
