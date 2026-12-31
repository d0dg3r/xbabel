//! The line and the buttons of a **Conversation** somebody new started.

use super::*;

pub(in crate::controller) struct ChatRequestLabels {
    pub direct: &'static str,
    pub group: &'static str,
    pub accept: &'static str,
    pub block: &'static str,
    pub ask_block: &'static str,
    pub really_block: &'static str,
    pub cancel: &'static str,
    pub answering: &'static str,
    /// The reason follows.
    pub refused: &'static str,
    pub blocked: &'static str,
}

impl HubController {
    pub(in crate::controller) fn chat_request_labels(&self) -> ChatRequestLabels {
        match self.interface_language {
            InterfaceLanguage::German => ChatRequestLabels {
                direct: "Diese Person schreibt dir zum ersten Mal. Gib keine Zugangsdaten weiter und bestätige keine Anmeldung.",
                group: "Jemand Neues hat dich zu diesem Chat hinzugefügt. Gib keine Zugangsdaten weiter und bestätige keine Anmeldung.",
                accept: "Annehmen",
                block: "Blockieren",
                ask_block: "Diese Person blockieren? Sie kann dir dann nicht mehr schreiben und dich nicht mehr anrufen.",
                really_block: "Wirklich blockieren",
                cancel: "Abbrechen",
                answering: "Teams wird informiert …",
                refused: "Teams hat das nicht angenommen:",
                blocked: "Du hast diese Person blockiert.",
            },
            InterfaceLanguage::English => ChatRequestLabels {
                direct: "This person writes to you for the first time. Never share account details or confirm a sign-in.",
                group: "Somebody new added you to this chat. Never share account details or confirm a sign-in.",
                accept: "Accept",
                block: "Block",
                ask_block: "Block this person? They can no longer write to you or call you.",
                really_block: "Really block",
                cancel: "Cancel",
                answering: "Telling Teams…",
                refused: "Teams did not accept that:",
                blocked: "You blocked this person.",
            },
        }
    }

    /// Why the composer sends nothing.
    pub(in crate::controller) fn chat_request_send_refusal(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Nicht gesendet: Nimm den Chat zuerst an.",
            InterfaceLanguage::English => "Not sent: accept the chat first.",
        }
    }
}
