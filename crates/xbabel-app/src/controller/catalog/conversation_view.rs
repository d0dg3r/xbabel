//! Sentences of the open **Conversation** / **Channel** view.

use super::*;

impl HubController {
    /// The sender label of the user's own messages in the stream.
    pub fn chats_own_sender_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Du",
            InterfaceLanguage::English => "You",
        }
    }

    pub fn chats_back_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zurück",
            InterfaceLanguage::English => "Back",
        }
    }

    pub fn chats_place_call_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anrufen",
            InterfaceLanguage::English => "Call",
        }
    }

    pub fn chats_summarize_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zusammenfassen",
            InterfaceLanguage::English => "Summarize",
        }
    }

    pub fn chats_translate_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Übersetzen",
            InterfaceLanguage::English => "Translate",
        }
    }

    /// How many **Participant**s have read the open stream, for the meta line above it.
    pub fn chats_read_receipt(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{count} gelesen"),
            InterfaceLanguage::English => format!("{count} read"),
        }
    }
}
