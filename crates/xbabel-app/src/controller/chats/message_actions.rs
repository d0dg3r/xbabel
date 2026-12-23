//! What the **Hub** offers on one message of the open **Conversation** or **Channel**:
//! reply, edit, delete with undo, reactions, and older messages (chat-actions-in-the-hub).

use super::*;
use xbabel_core::MessageActionSupport;

/// The reaction keys the **Hub** offers, with the glyph it draws.
pub const OFFERED_REACTIONS: [(&str, &str); 3] = [("like", "👍"), ("heart", "❤️"), ("laugh", "😂")];

/// How many characters of a message a reply quotes.
const QUOTE_PREVIEW_CHARS: usize = 80;

/// The start of a message on one line, as a reply quotes it.
fn quote_preview(body: &str) -> String {
    let words: Vec<&str> = body.split_whitespace().collect();
    words.join(" ").chars().take(QUOTE_PREVIEW_CHARS).collect()
}

/// One action on a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageActionKind {
    Reply,
    Edit,
    Delete,
    /// A reaction key from `OFFERED_REACTIONS`.
    React(&'static str),
}

/// One action as the stream draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageAction {
    pub kind: MessageActionKind,
    pub label: String,
    /// The first click only asks: the second click of a double click must not answer.
    pub asks_first: bool,
}

/// What the next Enter in the composer does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ComposerMode {
    Edit {
        conversation_id: String,
        message_id: String,
    },
    Reply {
        conversation_id: String,
        message_id: String,
        author: String,
        preview: String,
    },
}

/// The edit whose text the composer holds.
#[derive(Debug, Clone)]
struct EditText {
    conversation_id: String,
    message_id: String,
    text: String,
}

/// Selection, composer mode and the last delete of the open stream.
#[derive(Debug, Clone, Default)]
pub(crate) struct MessageActionsState {
    selected: Option<(String, String)>,
    mode: Option<ComposerMode>,
    /// The edit on its way: **Conversation**, message and text.
    saving: Option<(String, String, String)>,
    /// The submitted edit, saving or failed, whose text the shared composer holds.
    in_composer: Option<EditText>,
    /// Such edits of a **Conversation** left since: message and text, to give back there.
    parked: HashMap<String, (String, String)>,
    /// The text of the edit that just saved, for the composer to clear.
    saved: Option<String>,
    deleted: Option<(String, String)>,
    /// The delete that waits for its second click: **Conversation** and message.
    asking_delete: Option<(String, String)>,
}

/// A bar above the composer or the stream: its line and its button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamBar {
    pub text: String,
    pub button: &'static str,
}

impl MessageActionsState {
    /// Whether `edit` is the save on its way.
    fn saves(&self, edit: &EditText) -> bool {
        self.saving
            .as_ref()
            .is_some_and(|(conversation_id, message_id, _)| {
                *conversation_id == edit.conversation_id && *message_id == edit.message_id
            })
    }
}

impl HubController {
    fn open_conversation_id(&self) -> Option<String> {
        self.open_thread
            .as_ref()
            .map(|thread| thread.conversation_id.clone())
    }

    fn open_line(&self, message_id: &str) -> Option<&ChatLine> {
        self.open_thread
            .as_ref()?
            .lines
            .iter()
            .find(|line| line.id == message_id)
    }

    /// What the **Provider** of the open target offers on a message.
    fn open_message_action_support(&self, target_id: &str) -> MessageActionSupport {
        let Ok(account_id) = self.open_target_account_id(target_id) else {
            return MessageActionSupport::default();
        };
        self.message_action_support_of(&account_id)
    }

    fn message_action_support_of(&self, account_id: &AccountId) -> MessageActionSupport {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .map(|provider| provider.message_action_support())
            .unwrap_or_default()
    }

    fn english(&self) -> bool {
        self.interface_language == InterfaceLanguage::English
    }

    /// Select a message of the open stream; selecting it again clears the selection.
    pub fn select_open_message(&mut self, message_id: &str) {
        let Some(conversation_id) = self.open_conversation_id() else {
            return;
        };
        let pick = (conversation_id, message_id.to_owned());
        let state = &mut self.message_actions;
        state.asking_delete = None;
        state.selected = if state.selected.as_ref() == Some(&pick) {
            None
        } else {
            Some(pick)
        };
    }

    /// The selected message of the open stream.
    pub fn selected_open_message(&self) -> Option<&str> {
        let (conversation_id, message_id) = self.message_actions.selected.as_ref()?;
        (self.open_conversation_id().as_deref() == Some(conversation_id))
            .then_some(message_id.as_str())
    }

    /// Whether `message_id` of `conversation_id` waits for the second «Löschen».
    fn asks_before_deleting(&self, conversation_id: &str, message_id: &str) -> bool {
        self.message_actions
            .asking_delete
            .as_ref()
            .is_some_and(|(c, m)| c == conversation_id && m == message_id)
    }

    /// Drop the delete question.
    pub(in crate::controller) fn drop_delete_question(&mut self) {
        self.message_actions.asking_delete = None;
    }

    /// Drop the delete question once its message is not on the open stream any more: the
    /// **Conversation** was left, or a refresh took the line or gave it another id.
    pub(in crate::controller) fn drop_stale_delete_question(&mut self) {
        let Some((conversation_id, message_id)) = &self.message_actions.asking_delete else {
            return;
        };
        let shown = self.open_thread.as_ref().is_some_and(|open| {
            &open.conversation_id == conversation_id
                && open.lines.iter().any(|line| &line.id == message_id)
        });
        if !shown {
            self.drop_delete_question();
        }
    }

    /// The actions on one message of the open stream, in the **InterfaceLanguage**.
    pub fn open_message_actions(&self, message_id: &str) -> Vec<MessageAction> {
        let Some(conversation_id) = self.open_conversation_id() else {
            return Vec::new();
        };
        let Some(line) = self.open_line(message_id) else {
            return Vec::new();
        };
        // Every action names the message to the service, which does not know a local id.
        if line.deleted || pending_messages::has_local_line_id(message_id) {
            return Vec::new();
        }
        let support = self.open_message_action_support(&conversation_id);
        let english = self.english();
        // The one place that decides what a message offers.
        let mut actions = Vec::new();
        let mut offer = |offered: bool, kind, english_label: &str, german_label: &str| {
            if offered {
                let label = if english { english_label } else { german_label };
                actions.push(MessageAction {
                    kind,
                    label: label.into(),
                    asks_first: false,
                });
            }
        };
        offer(
            support.reply,
            MessageActionKind::Reply,
            "Reply",
            "Antworten",
        );
        offer(
            support.edit && line.from_self && !line.edit_locked,
            MessageActionKind::Edit,
            "Edit",
            "Bearbeiten",
        );
        let asking = self.asks_before_deleting(&conversation_id, message_id);
        offer(
            support.delete && line.from_self && !line.delete_locked,
            MessageActionKind::Delete,
            if asking { "Really delete?" } else { "Delete" },
            if asking {
                "Wirklich löschen?"
            } else {
                "Löschen"
            },
        );
        for (key, glyph) in OFFERED_REACTIONS {
            offer(support.react, MessageActionKind::React(key), glyph, glyph);
        }
        // A delete that cannot be taken back asks first.
        for action in &mut actions {
            action.asks_first = action.kind == MessageActionKind::Delete && !support.undo_delete;
        }
        actions
    }

    /// Run one action on a message of the open stream. `Some(text)` is what the composer
    /// shows next (the message being edited).
    pub fn run_open_message_action(
        &mut self,
        message_id: &str,
        kind: MessageActionKind,
    ) -> Result<Option<String>, ProviderError> {
        let Some(conversation_id) = self.open_conversation_id() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        let Some(line) = self.open_line(message_id).cloned() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        // The composer holds the text of the edit on its way; another mode would replace it.
        if self.message_actions.saving.is_some()
            && matches!(kind, MessageActionKind::Reply | MessageActionKind::Edit)
        {
            return Ok(None);
        }
        // Every action answers an open delete question: only the second «Löschen» confirms.
        let asked = self.message_actions.asking_delete.take();
        match kind {
            MessageActionKind::Reply => {
                let author = if line.from_self {
                    if self.english() { "you" } else { "dich" }.to_owned()
                } else {
                    line.sender_name.clone().unwrap_or_default()
                };
                self.message_actions.mode = Some(ComposerMode::Reply {
                    conversation_id,
                    message_id: message_id.to_owned(),
                    author,
                    preview: quote_preview(&line.body),
                });
                Ok(None)
            }
            MessageActionKind::Edit => {
                // The composer gets this message's text: nothing submitted is in it.
                self.message_actions.in_composer = None;
                self.message_actions.mode = Some(ComposerMode::Edit {
                    conversation_id,
                    message_id: message_id.to_owned(),
                });
                Ok(Some(line.own_text.unwrap_or(line.body)))
            }
            MessageActionKind::Delete => {
                let pick = (conversation_id.clone(), message_id.to_owned());
                let restores = self
                    .open_message_action_support(&conversation_id)
                    .undo_delete;
                if !restores && asked.as_ref() != Some(&pick) {
                    self.message_actions.asking_delete = Some(pick);
                    return Ok(None);
                }
                self.soft_delete_open_message(&conversation_id, message_id)?;
                self.message_actions.selected = None;
                Ok(None)
            }
            MessageActionKind::React(key) => {
                self.add_open_reaction(&conversation_id, message_id, key)?;
                Ok(None)
            }
        }
    }

    /// The bar above the composer while it edits or replies.
    pub fn open_composer_bar(&self) -> Option<StreamBar> {
        let open = self.open_conversation_id()?;
        let english = self.english();
        let button = if english { "Cancel" } else { "Abbrechen" };
        match self.message_actions.mode.as_ref()? {
            ComposerMode::Edit {
                conversation_id, ..
            } if *conversation_id == open => Some(StreamBar {
                text: if english {
                    "Editing message"
                } else {
                    "Nachricht bearbeiten"
                }
                .into(),
                button,
            }),
            ComposerMode::Reply {
                conversation_id,
                author,
                preview,
                ..
            } if *conversation_id == open => Some(StreamBar {
                text: if english {
                    format!("Reply to {author}: {preview}")
                } else {
                    format!("Antwort an {author}: {preview}")
                },
                button,
            }),
            _ => None,
        }
    }

    /// Leave edit or reply; the composer sends a plain message again.
    pub fn cancel_composer_mode(&mut self) {
        self.message_actions.mode = None;
        self.message_actions.saving = None;
        self.message_actions.in_composer = None;
    }

    /// Enter in the composer: save an edit, send a reply, or send a plain message.
    pub fn submit_open_composer(
        &mut self,
        conversation_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        let mode = self.message_actions.mode.clone().filter(|mode| match mode {
            ComposerMode::Edit {
                conversation_id: own,
                ..
            }
            | ComposerMode::Reply {
                conversation_id: own,
                ..
            } => own == conversation_id,
        });
        match mode {
            // Saved, but the composer still holds it: it is cleared, not sent again.
            None if self.message_actions.saved.as_deref() == Some(text) => Ok(()),
            None => self.send_open_text(conversation_id, text),
            Some(ComposerMode::Edit { message_id, .. }) => {
                let save = (conversation_id.to_string(), message_id, text.to_string());
                if self.message_actions.saving.as_ref() == Some(&save) {
                    return Ok(());
                }
                let (conversation_id, message_id, text) = save.clone();
                self.message_actions.saving = Some(save);
                self.message_actions.in_composer = Some(EditText {
                    conversation_id: conversation_id.clone(),
                    message_id: message_id.clone(),
                    text: text.clone(),
                });
                let started = self.edit_open_message(&conversation_id, &message_id, &text);
                // Refused before it started: no result will come to end the save.
                if started.is_err() {
                    self.message_actions.saving = None;
                }
                started
            }
            Some(ComposerMode::Reply {
                message_id,
                preview,
                ..
            }) => {
                self.send_open_reply(conversation_id, text, &message_id, &preview)?;
                self.message_actions.mode = None;
                Ok(())
            }
        }
    }

    /// `true` while the composer holds an edit of the open stream that is on its way: it keeps
    /// its text, so a failed save loses nothing.
    pub fn composer_keeps_text(&self) -> bool {
        let open = self.open_conversation_id();
        self.message_actions
            .in_composer
            .as_ref()
            .is_some_and(|edit| {
                Some(&edit.conversation_id) == open.as_ref() && self.message_actions.saves(edit)
            })
    }

    /// What the shared composer shows after the open **Conversation** changed, given what it
    /// holds; `None` leaves it alone.
    pub fn composer_text_after_switch(&mut self, composer: &str) -> Option<String> {
        let open = self.open_conversation_id();
        let state = &mut self.message_actions;
        if let Some(edit) = &state.in_composer {
            if Some(&edit.conversation_id) == open.as_ref() {
                return None;
            }
            let edit = state.in_composer.take()?;
            state.mode = None;
            // A save still running comes back as sent; a failed one as the composer has it.
            let text = if state.saves(&edit) {
                edit.text
            } else {
                composer.to_string()
            };
            if !text.trim().is_empty() {
                state
                    .parked
                    .insert(edit.conversation_id, (edit.message_id, text));
            }
            return Some(String::new());
        }
        let conversation_id = open?;
        if !composer.trim().is_empty() {
            return None;
        }
        let (message_id, text) = state.parked.remove(&conversation_id)?;
        state.mode = Some(ComposerMode::Edit {
            conversation_id: conversation_id.clone(),
            message_id: message_id.clone(),
        });
        state.in_composer = Some(EditText {
            conversation_id,
            message_id,
            text: text.clone(),
        });
        Some(text)
    }

    /// The text of an edit that saved since the last take.
    pub fn take_saved_edit(&mut self) -> Option<String> {
        self.message_actions.saved.take()
    }

    /// The edit of `message_id` finished.
    pub(super) fn finish_edit(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        text: &str,
        saved: bool,
    ) {
        let state = &mut self.message_actions;
        let this = (
            conversation_id.to_string(),
            message_id.to_string(),
            text.to_string(),
        );
        if state.saving.as_ref() != Some(&this) {
            return;
        }
        state.saving = None;
        if !saved {
            return;
        }
        state.parked.remove(&this.0);
        state.mode = None;
        // Cleared only while the composer holds it: left behind, it is nobody's text.
        if state.in_composer.take().is_some() {
            state.saved = Some(this.2);
        }
    }

    /// The bar after a delete, while its **Conversation** is open.
    pub fn open_undo_delete_bar(&self) -> Option<StreamBar> {
        let (conversation_id, _) = self.message_actions.deleted.as_ref()?;
        if self.open_conversation_id().as_deref() != Some(conversation_id) {
            return None;
        }
        let english = self.english();
        Some(StreamBar {
            text: if english {
                "Message deleted"
            } else {
                "Nachricht gelöscht"
            }
            .into(),
            button: if english { "Undo" } else { "Rückgängig" },
        })
    }

    /// Take the last delete back.
    pub fn undo_open_delete(&mut self) -> Result<(), ProviderError> {
        let Some((conversation_id, message_id)) = self.message_actions.deleted.clone() else {
            return Ok(());
        };
        self.undo_delete_open_message(&conversation_id, &message_id)
    }

    /// A delete went through. Where the **Provider** can take it back, offer that; where it
    /// cannot, the message is gone and its line leaves at once.
    pub(super) fn note_deleted(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        message_id: &str,
    ) {
        if !self.message_action_support_of(account_id).undo_delete {
            self.drop_held_line(account_id, conversation_id, message_id);
            return;
        }
        self.message_actions.deleted = Some((conversation_id.to_string(), message_id.to_string()));
    }

    /// An undo went through: the bar of that delete goes.
    pub(super) fn note_restored(&mut self, conversation_id: &str, message_id: &str) {
        let deleted = &mut self.message_actions.deleted;
        if deleted
            .as_ref()
            .is_some_and(|(c, m)| c == conversation_id && m == message_id)
        {
            *deleted = None;
        }
    }

    /// Show a failed stream action on the chat status line.
    pub fn note_chat_action_error(&mut self, err: &ProviderError) {
        self.chat_error = Some(err.message.clone());
    }

    /// «Ältere Nachrichten laden» where the **Provider** offers it; `None` elsewhere.
    pub fn older_messages_label(&self) -> Option<&'static str> {
        let conversation_id = self.open_conversation_id()?;
        let support = self.open_message_action_support(&conversation_id);
        support.older_messages.then(|| {
            if self.english() {
                "Load older messages"
            } else {
                "Ältere Nachrichten laden"
            }
        })
    }
}

#[cfg(test)]
#[path = "message_actions_tests.rs"]
mod tests;
