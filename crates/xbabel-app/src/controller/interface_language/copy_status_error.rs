//! Visible copy of the status error above Chats, Calls and the **Call** cockpit.

use super::*;
use crate::controller::chats::StatusErrorKind;

impl HubController {
    /// One sentence per failure kind; it names the **Provider** and says what still works.
    pub(crate) fn status_error_sentence(&self, kind: StatusErrorKind, provider: &str) -> String {
        // On **Channels** the sentence names Channels; Chats, Groups and Calls keep «Chats».
        let on_channels = self.section() == HubSection::Channels;
        match (kind, self.interface_language) {
            (StatusErrorKind::DirectorySearchFailed, InterfaceLanguage::German) if on_channels => {
                format!(
                    "Die Personensuche von {provider} antwortet gerade nicht. Kanäle und Anrufe funktionieren weiter."
                )
            }
            (StatusErrorKind::DirectorySearchFailed, InterfaceLanguage::English) if on_channels => {
                format!(
                    "{provider} people search is not answering right now. Channels and calls still work."
                )
            }
            (StatusErrorKind::InboxFailed, InterfaceLanguage::German) if on_channels => format!(
                "Die Kanäle von {provider} lassen sich gerade nicht laden. Bereits geladene Kanäle und Anrufe bleiben verfügbar."
            ),
            (StatusErrorKind::InboxFailed, InterfaceLanguage::English) if on_channels => format!(
                "{provider} channels cannot load right now. Channels already loaded and calls stay available."
            ),
            (StatusErrorKind::SignInNeeded, InterfaceLanguage::German) if on_channels => format!(
                "{provider} braucht eine neue Anmeldung. Bereits geladene Kanäle bleiben sichtbar."
            ),
            (StatusErrorKind::SignInNeeded, InterfaceLanguage::English) if on_channels => format!(
                "{provider} needs you to sign in again. Channels already loaded stay visible."
            ),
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
            (StatusErrorKind::LinkNotOpened, InterfaceLanguage::German) => {
                "Der Link liess sich nicht im Browser öffnen.".to_string()
            }
            (StatusErrorKind::LinkNotOpened, InterfaceLanguage::English) => {
                "The link could not be opened in the browser.".to_string()
            }
            (StatusErrorKind::LinkedMessageNotLoaded, InterfaceLanguage::German) => {
                "Die verlinkte Nachricht ist nicht im geladenen Verlauf.".to_string()
            }
            (StatusErrorKind::LinkedMessageNotLoaded, InterfaceLanguage::English) => {
                "The linked message is not in the loaded history.".to_string()
            }
            // No origin names the **Provider**; the sentence stays honest without one.
            (StatusErrorKind::ActionFailed, InterfaceLanguage::German) => {
                "Das hat gerade nicht geklappt. Versuche es gleich noch einmal.".to_string()
            }
            (StatusErrorKind::ActionFailed, InterfaceLanguage::English) => {
                "That did not work just now. Try again in a moment.".to_string()
            }
        }
    }
}
