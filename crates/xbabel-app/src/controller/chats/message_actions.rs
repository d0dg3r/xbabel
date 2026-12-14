//! What the **Hub** offers on one message of the open **Conversation** or **Channel**:
//! reply, edit, delete with undo, reactions, and older messages (chat-actions-in-the-hub).

use super::*;

/// The Teams reaction keys the **Hub** offers, with the glyph it draws.
pub const OFFERED_REACTIONS: [(&str, &str); 3] = [("like", "👍"), ("heart", "❤️"), ("laugh", "😂")];

/// How many characters of a message a reply quotes.
const QUOTE_PREVIEW_CHARS: usize = 80;

/// One action on a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageActionKind {
    Reply,
    Edit,
    Delete,
    /// A Teams reaction key from `OFFERED_REACTIONS`.
    React(&'static str),
}

/// One action as the stream draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageAction {
    pub kind: MessageActionKind,
    pub label: String,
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

/// Selection, composer mode and the last delete of the open stream.
#[derive(Debug, Clone, Default)]
pub(crate) struct MessageActionsState {
    selected: Option<(String, String)>,
    mode: Option<ComposerMode>,
    deleted: Option<(String, String)>,
}

/// A bar above the composer or the stream: its line and its button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamBar {
    pub text: String,
    pub button: &'static str,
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

    /// Whether the open target's **Account** is a Teams one, whose **Provider** has these actions.
    fn open_target_is_teams(&self, target_id: &str) -> bool {
        let Ok(account_id) = self.open_target_account_id(target_id) else {
            return false;
        };
        self.config.accounts.iter().any(|account| {
            account.id == account_id
                && matches!(
                    account.provider,
                    ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
                )
        })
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

    /// The actions on one message of the open stream, in the **InterfaceLanguage**.
    pub fn open_message_actions(&self, message_id: &str) -> Vec<MessageAction> {
        let Some(conversation_id) = self.open_conversation_id() else {
            return Vec::new();
        };
        let Some(line) = self.open_line(message_id) else {
            return Vec::new();
        };
        if line.deleted || !self.open_target_is_teams(&conversation_id) {
            return Vec::new();
        }
        let english = self.english();
        let mut actions = vec![MessageAction {
            kind: MessageActionKind::Reply,
            label: if english { "Reply" } else { "Antworten" }.into(),
        }];
        if line.from_self {
            actions.push(MessageAction {
                kind: MessageActionKind::Edit,
                label: if english { "Edit" } else { "Bearbeiten" }.into(),
            });
            actions.push(MessageAction {
                kind: MessageActionKind::Delete,
                label: if english { "Delete" } else { "Löschen" }.into(),
            });
        }
        actions.extend(OFFERED_REACTIONS.iter().map(|(key, glyph)| MessageAction {
            kind: MessageActionKind::React(key),
            label: (*glyph).into(),
        }));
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
                    preview: line.body.chars().take(QUOTE_PREVIEW_CHARS).collect(),
                });
                Ok(None)
            }
            MessageActionKind::Edit => {
                self.message_actions.mode = Some(ComposerMode::Edit {
                    conversation_id,
                    message_id: message_id.to_owned(),
                });
                Ok(Some(line.body))
            }
            MessageActionKind::Delete => {
                self.soft_delete_open_message(&conversation_id, message_id)?;
                self.message_actions.deleted = Some((conversation_id, message_id.to_owned()));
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
            None => self.send_open_text(conversation_id, text),
            Some(ComposerMode::Edit { message_id, .. }) => {
                self.edit_open_message(conversation_id, &message_id, text)?;
                self.message_actions.mode = None;
                Ok(())
            }
            Some(ComposerMode::Reply {
                message_id,
                preview,
                ..
            }) => {
                self.with_open_chat_provider_mut(conversation_id, |provider| {
                    provider.send_reply(conversation_id, text, &message_id, &preview)
                })?;
                self.message_actions.mode = None;
                self.refresh_open_thread_lines(conversation_id)
            }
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
        self.undo_delete_open_message(&conversation_id, &message_id)?;
        self.message_actions.deleted = None;
        Ok(())
    }

    /// Show a failed stream action on the chat status line.
    pub fn note_chat_action_error(&mut self, err: &ProviderError) {
        self.chat_error = Some(self.settings_shown_message(&err.message));
    }

    /// «Ältere Nachrichten laden» on a Teams stream; `None` elsewhere.
    pub fn older_messages_label(&self) -> Option<&'static str> {
        let conversation_id = self.open_conversation_id()?;
        self.open_target_is_teams(&conversation_id).then(|| {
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
