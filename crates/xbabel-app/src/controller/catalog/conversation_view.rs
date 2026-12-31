//! Sentences of the open **Conversation** / **Channel** view.

use super::*;
use xbabel_core::LatestContent;

impl HubController {
    /// A latest line as a row shows it: its words, or the word for what it is without any.
    pub(in crate::controller) fn latest_line_shown<'a>(&self, latest_line: &'a str) -> &'a str {
        if self.interface_language == InterfaceLanguage::English {
            return LatestContent::in_words(latest_line);
        }
        match LatestContent::of_latest_line(latest_line) {
            None => latest_line,
            Some(LatestContent::Picture) => "Bild",
            Some(LatestContent::File) => "Datei",
            Some(LatestContent::Voice) => "Sprachnachricht",
            Some(LatestContent::Deleted) => "Gelöschte Nachricht",
        }
    }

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

    /// Who is typing in the open stream, for the meta line above it.
    pub fn chats_typing_hint(&self, display_name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{display_name} tippt…"),
            InterfaceLanguage::English => format!("{display_name} is typing…"),
        }
    }

    /// How many messages wait to be sent later, for the meta line above the stream.
    pub fn chats_scheduled_count(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{count} geplant"),
            InterfaceLanguage::English => format!("{count} scheduled"),
        }
    }

    /// The mark on a **PendingMessage** in the open stream.
    pub fn chats_pending_mark_label(&self, mark: chats::PendingMark) -> &'static str {
        match (self.interface_language, mark) {
            (InterfaceLanguage::German, chats::PendingMark::Sending) => "Wird gesendet…",
            (InterfaceLanguage::German, chats::PendingMark::NotSent) => "Nicht gesendet",
            (InterfaceLanguage::English, chats::PendingMark::Sending) => "Sending…",
            (InterfaceLanguage::English, chats::PendingMark::NotSent) => "Not sent",
        }
    }

    /// Retry on a not-sent **PendingMessage**.
    pub fn chats_pending_retry_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Erneut senden",
            InterfaceLanguage::English => "Send again",
        }
    }

    /// Discard on a not-sent **PendingMessage**.
    pub fn chats_pending_discard_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verwerfen",
            InterfaceLanguage::English => "Discard",
        }
    }

    /// The mark in the open stream while its latest messages load or after they failed.
    pub fn chats_history_mark_label(&self, mark: chats::HistoryMark) -> &'static str {
        match (self.interface_language, mark) {
            (InterfaceLanguage::German, chats::HistoryMark::Loading) => {
                "Nachrichten werden geladen…"
            }
            (InterfaceLanguage::German, chats::HistoryMark::CouldNotLoad) => {
                "Nachrichten konnten nicht geladen werden"
            }
            (InterfaceLanguage::English, chats::HistoryMark::Loading) => "Loading messages…",
            (InterfaceLanguage::English, chats::HistoryMark::CouldNotLoad) => {
                "Messages could not load"
            }
        }
    }

    /// Retry beside the could-not-load mark of the open stream.
    pub fn chats_history_retry_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Erneut versuchen",
            InterfaceLanguage::English => "Retry",
        }
    }

    /// The sentence of the calm empty view while no **Conversation** or **Channel** is open.
    pub fn conversation_empty_view(&self) -> Option<String> {
        if self.prepared_stream().is_some() {
            return None;
        }
        let sentence = match (self.interface_language, self.section) {
            (InterfaceLanguage::German, HubSection::Groups) => "Wähle eine Gruppe",
            (InterfaceLanguage::German, HubSection::Channels) => "Wähle einen Kanal",
            (InterfaceLanguage::German, _) => "Wähle einen Chat",
            (InterfaceLanguage::English, HubSection::Groups) => "Select a group",
            (InterfaceLanguage::English, HubSection::Channels) => "Select a channel",
            (InterfaceLanguage::English, _) => "Select a chat",
        };
        Some(sentence.to_string())
    }

    /// The line of an adaptive card in the stream whose summary is empty; never its id.
    pub fn chats_adaptive_card_fallback(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Karte",
            InterfaceLanguage::English => "Card",
        }
    }

    /// The control under a folded message that expands it in place.
    pub fn chats_show_more_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Mehr anzeigen",
            InterfaceLanguage::English => "Show more",
        }
    }
}
