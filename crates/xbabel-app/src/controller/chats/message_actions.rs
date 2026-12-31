//! What the **Hub** offers on one message of the open **Conversation** or **Channel**:
//! reply, edit, delete with undo, reactions, and older messages (chat-actions-in-the-hub).

use super::*;
use xbabel_core::{MessageActionSupport, MessagePart};

/// The reaction keys the **Hub** offers, with the glyph it draws.
pub const OFFERED_REACTIONS: [(&str, &str); 3] = [("like", "👍"), ("heart", "❤️"), ("laugh", "😂")];

/// How many characters of a message a reply quotes.
const QUOTE_PREVIEW_CHARS: usize = 80;

/// The start of a message on one line, as a reply quotes it.
pub(super) fn quote_preview(body: &str) -> String {
    let words: Vec<&str> = body.split_whitespace().collect();
    words.join(" ").chars().take(QUOTE_PREVIEW_CHARS).collect()
}

/// The words of a message as the stream shows them, without a reply quote, then its
/// **CodeBlock**s. `None` when it has neither or is deleted.
fn copy_text(line: &ChatLine) -> Option<String> {
    if line.deleted {
        return None;
    }
    let words = line.own_text.as_deref().unwrap_or(&line.body).trim();
    let blocks = line.parts.iter().filter_map(|part| match part {
        MessagePart::CodeBlock { source, .. } => Some(source.trim_end()),
        _ => None,
    });
    let pieces: Vec<&str> = std::iter::once(words)
        .chain(blocks)
        .filter(|piece| !piece.is_empty())
        .collect();
    (!pieces.is_empty()).then(|| pieces.join("\n"))
}

/// One action on a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageActionKind {
    Reply,
    Edit,
    Delete,
    /// The text of the message goes to the clipboard; the service hears nothing.
    Copy,
    /// «Erinnern»: the bar shows the times to choose from.
    Remind,
    RemindAt(ReminderChoice),
    RemoveReminder,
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

/// A row of the lists: ids can repeat across **Account**s.
type Row = (AccountId, String);

/// What the next Enter in the composer does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ComposerMode {
    Edit {
        row: Row,
        message_id: String,
    },
    Reply {
        row: Row,
        message_id: String,
        author: String,
        preview: String,
    },
}

/// The edit whose text the composer holds.
#[derive(Debug, Clone)]
struct EditText {
    row: Row,
    message_id: String,
    text: String,
}

/// Selection, composer mode and the last delete of the open stream.
#[derive(Debug, Clone, Default)]
pub(crate) struct MessageActionsState {
    pub(super) request: chat_request::ChatRequestState,
    selected: Option<(Row, String)>,
    mode: Option<ComposerMode>,
    /// The edit on its way: row, message and text.
    saving: Option<(Row, String, String)>,
    /// The submitted edit, saving or failed, whose text the shared composer holds.
    in_composer: Option<EditText>,
    /// Such edits of a row left since: message and text, to give back there.
    parked: HashMap<Row, (String, String)>,
    /// The text of the edit that just saved, for the composer to clear.
    saved: Option<String>,
    deleted: Option<(Row, String)>,
    /// The delete that waits for its second click: row and message.
    asking_delete: Option<(Row, String)>,
    /// The message whose bar shows the times of «Erinnern».
    choosing_reminder: Option<(Row, String)>,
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
            .is_some_and(|(row, message_id, _)| *row == edit.row && *message_id == edit.message_id)
    }
}

impl HubController {
    fn open_conversation_id(&self) -> Option<String> {
        self.open_thread
            .as_ref()
            .map(|thread| thread.conversation_id.clone())
    }

    /// The open row with its **Account**.
    pub(in crate::controller) fn open_row(&self) -> Option<Row> {
        let id = self.open_conversation_id()?;
        let account_id = self.open_target_account_id(&id).ok()?;
        Some((account_id, id))
    }

    fn open_line(&self, message_id: &str) -> Option<&ChatLine> {
        self.open_thread
            .as_ref()?
            .lines
            .iter()
            .find(|line| line.id == message_id)
    }

    /// What the **Provider** of the open target offers on a message.
    pub(in crate::controller) fn open_message_action_support(
        &self,
        target_id: &str,
    ) -> MessageActionSupport {
        let Ok(account_id) = self.open_target_account_id(target_id) else {
            return MessageActionSupport::default();
        };
        let support = self.message_action_support_of(&account_id);
        if self.is_chat_request(&account_id, target_id) {
            // Everything else reaches the other side.
            return MessageActionSupport {
                older_messages: support.older_messages,
                ..MessageActionSupport::default()
            };
        }
        support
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
        let Some(row) = self.open_row() else {
            return;
        };
        let pick = (row, message_id.to_owned());
        let state = &mut self.message_actions;
        state.asking_delete = None;
        state.choosing_reminder = None;
        state.selected = if state.selected.as_ref() == Some(&pick) {
            None
        } else {
            Some(pick)
        };
    }

    /// The selected message of the open stream.
    pub fn selected_open_message(&self) -> Option<&str> {
        let (row, message_id) = self.message_actions.selected.as_ref()?;
        (self.open_row().as_ref() == Some(row)).then_some(message_id.as_str())
    }

    /// Whether `message_id` of the open row waits for the second «Löschen».
    fn asks_before_deleting(&self, message_id: &str) -> bool {
        let open = self.open_row();
        self.message_actions
            .asking_delete
            .as_ref()
            .is_some_and(|(row, m)| Some(row) == open.as_ref() && m == message_id)
    }

    /// Drop the delete question.
    pub(in crate::controller) fn drop_delete_question(&mut self) {
        self.message_actions.asking_delete = None;
    }

    /// Drop the delete question once its message is not on the open stream any more: the
    /// **Conversation** was left, or a refresh took the line or gave it another id.
    pub(in crate::controller) fn drop_stale_delete_question(&mut self) {
        let Some((row, message_id)) = &self.message_actions.asking_delete else {
            return;
        };
        let shown = self.open_thread.as_ref().is_some_and(|open| {
            self.open_row().as_ref() == Some(row)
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
        if support.remind && self.chooses_reminder(message_id) {
            return self.reminder_actions(message_id);
        }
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
        let asking = self.asks_before_deleting(message_id);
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
        offer(
            copy_text(line).is_some(),
            MessageActionKind::Copy,
            "Copy text",
            "Text kopieren",
        );
        let reminded = self
            .open_row()
            .is_some_and(|row| self.has_reminder(&row, message_id));
        offer(
            support.remind,
            MessageActionKind::Remind,
            if reminded {
                "Change reminder"
            } else {
                "Remind me"
            },
            if reminded {
                "Erinnerung ändern"
            } else {
                "Erinnern"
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

    /// Whether the bar of `message_id` shows the times of «Erinnern».
    fn chooses_reminder(&self, message_id: &str) -> bool {
        let open = self.open_row();
        self.message_actions
            .choosing_reminder
            .as_ref()
            .is_some_and(|(row, m)| Some(row) == open.as_ref() && m == message_id)
    }

    /// The bar while it asks when: the times, and the way to take a set reminder away.
    fn reminder_actions(&self, message_id: &str) -> Vec<MessageAction> {
        let times = self
            .reminder_choices()
            .into_iter()
            .map(|(choice, label)| (MessageActionKind::RemindAt(choice), label));
        let reminded = self
            .open_row()
            .is_some_and(|row| self.has_reminder(&row, message_id));
        let remove = if self.english() {
            "Remove reminder"
        } else {
            "Erinnerung entfernen"
        };
        times
            .chain(reminded.then(|| (MessageActionKind::RemoveReminder, remove.into())))
            .map(|(kind, label)| MessageAction {
                kind,
                label,
                asks_first: false,
            })
            .collect()
    }

    /// What «Text kopieren» puts on the clipboard for a message of the open stream.
    pub fn open_message_copy_text(&self, message_id: &str) -> Option<String> {
        copy_text(self.open_line(message_id)?)
    }

    /// Run one action on a message of the open stream. `Some(text)` is what the composer
    /// shows next (the message being edited).
    pub fn run_open_message_action(
        &mut self,
        message_id: &str,
        kind: MessageActionKind,
    ) -> Result<Option<String>, ProviderError> {
        let Some(row) = self.open_row() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        let conversation_id = row.1.clone();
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
        self.message_actions.choosing_reminder = None;
        match kind {
            MessageActionKind::Reply => {
                let author = if line.from_self {
                    if self.english() { "you" } else { "dich" }.to_owned()
                } else {
                    line.sender_name.clone().unwrap_or_default()
                };
                self.message_actions.mode = Some(ComposerMode::Reply {
                    row,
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
                    row,
                    message_id: message_id.to_owned(),
                });
                Ok(Some(line.own_text.unwrap_or(line.body)))
            }
            MessageActionKind::Delete => {
                let pick = (row, message_id.to_owned());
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
            // The window owns the clipboard: see `open_message_copy_text`.
            MessageActionKind::Copy => Ok(None),
            MessageActionKind::Remind => {
                self.message_actions.choosing_reminder = Some((row, message_id.to_owned()));
                Ok(None)
            }
            MessageActionKind::RemindAt(choice) => {
                self.remind_about(row, &line, choice)?;
                Ok(None)
            }
            MessageActionKind::RemoveReminder => {
                self.remove_reminder(row, &line)?;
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
        let open = self.open_row()?;
        let english = self.english();
        let button = if english { "Cancel" } else { "Abbrechen" };
        match self.message_actions.mode.as_ref()? {
            ComposerMode::Edit { row, .. } if *row == open => Some(StreamBar {
                text: if english {
                    "Editing message"
                } else {
                    "Nachricht bearbeiten"
                }
                .into(),
                button,
            }),
            ComposerMode::Reply {
                row,
                author,
                preview,
                ..
            } if *row == open => Some(StreamBar {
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
        let open = self.open_row().filter(|(_, id)| id == conversation_id);
        let mode = self.message_actions.mode.clone().filter(|mode| match mode {
            ComposerMode::Edit { row, .. } | ComposerMode::Reply { row, .. } => {
                Some(row) == open.as_ref()
            }
        });
        match mode {
            // Saved, but the composer still holds it: it is cleared, not sent again.
            None if self.message_actions.saved.as_deref() == Some(text) => Ok(()),
            None => self.send_open_text(conversation_id, text),
            Some(ComposerMode::Edit { row, message_id }) => {
                let save = (row, message_id, text.to_string());
                if self.message_actions.saving.as_ref() == Some(&save) {
                    return Ok(());
                }
                let (row, message_id, text) = save.clone();
                self.message_actions.saving = Some(save);
                self.message_actions.in_composer = Some(EditText {
                    row,
                    message_id: message_id.clone(),
                    text: text.clone(),
                });
                let started = self.edit_open_message(conversation_id, &message_id, &text);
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
        let open = self.open_row();
        self.message_actions
            .in_composer
            .as_ref()
            .is_some_and(|edit| {
                Some(&edit.row) == open.as_ref() && self.message_actions.saves(edit)
            })
    }

    /// What the shared composer shows after the open **Conversation** changed, given what it
    /// holds; `None` leaves it alone.
    pub fn composer_text_after_switch(&mut self, composer: &str) -> Option<String> {
        let open = self.open_row();
        let state = &mut self.message_actions;
        if let Some(edit) = &state.in_composer {
            if Some(&edit.row) == open.as_ref() {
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
                state.parked.insert(edit.row, (edit.message_id, text));
            }
            return Some(String::new());
        }
        let row = open?;
        if !composer.trim().is_empty() {
            return None;
        }
        let (message_id, text) = state.parked.remove(&row)?;
        state.mode = Some(ComposerMode::Edit {
            row: row.clone(),
            message_id: message_id.clone(),
        });
        state.in_composer = Some(EditText {
            row,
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
        account_id: &AccountId,
        conversation_id: &str,
        message_id: &str,
        text: &str,
        saved: bool,
    ) {
        let state = &mut self.message_actions;
        let this = (
            (account_id.clone(), conversation_id.to_string()),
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
        let (row, _) = self.message_actions.deleted.as_ref()?;
        if self.open_row().as_ref() != Some(row) {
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

    /// Take the last delete back, while its row is open.
    pub fn undo_open_delete(&mut self) -> Result<(), ProviderError> {
        let Some((row, message_id)) = self.message_actions.deleted.clone() else {
            return Ok(());
        };
        if self.open_row().as_ref() != Some(&row) {
            return Ok(());
        }
        self.undo_delete_open_message(&row.1, &message_id)
    }

    /// What was started on the rows of a removed **Account** goes with it.
    pub(super) fn purge_message_actions(&mut self, account_id: &AccountId) {
        let state = &mut self.message_actions;
        let gone = |row: &Row| &row.0 == account_id;
        state.parked.retain(|row, _| !gone(row));
        state.saving.take_if(|(row, _, _)| gone(row));
        state.deleted.take_if(|(row, _)| gone(row));
        state.selected.take_if(|(row, _)| gone(row));
        state.asking_delete.take_if(|(row, _)| gone(row));
        state.choosing_reminder.take_if(|(row, _)| gone(row));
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
        let row = (account_id.clone(), conversation_id.to_string());
        self.message_actions.deleted = Some((row, message_id.to_string()));
    }

    /// An undo went through: the bar of that delete goes.
    pub(super) fn note_restored(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        message_id: &str,
    ) {
        let deleted = &mut self.message_actions.deleted;
        if deleted
            .as_ref()
            .is_some_and(|((a, c), m)| a == account_id && c == conversation_id && m == message_id)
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
