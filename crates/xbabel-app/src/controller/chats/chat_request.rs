//! A **Conversation** somebody new started: until the user accepts it, nothing the other side
//! can see goes out (hub-upstream-ui-ports 33).

use std::collections::HashSet;

use super::*;
use xbabel_core::ChatAction;

/// A **Conversation** of one **Account**.
type Row = (AccountId, String);

/// Where the answers to requests stand.
#[derive(Debug, Clone, Default)]
pub(crate) struct ChatRequestState {
    /// «Blockieren» was pressed once.
    asking_block: Option<Row>,
    /// The answer on its way.
    answering: Option<Row>,
    /// Teams refused the last answer, and why.
    refused: Option<(Row, String)>,
    /// Blocked in this run. Teams may go on listing the **Conversation**.
    blocked: HashSet<Row>,
}

/// A button of the line above the composer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRequestButton {
    Accept,
    /// Asks first.
    Block,
    /// The answer to that question.
    ReallyBlock,
    KeepOpen,
}

/// The line above the composer of a **Conversation** somebody new started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatRequestLine {
    pub text: String,
    pub buttons: Vec<(ChatRequestButton, &'static str)>,
}

impl HubController {
    /// Whether `action` must not go out, because the user has not accepted the **Conversation**.
    pub(super) fn is_held_back(&self, account_id: &AccountId, action: &ChatAction) -> bool {
        action.is_seen_by_others()
            && action
                .conversation_id()
                .is_some_and(|id| self.is_chat_request(account_id, id))
    }

    /// Whether somebody new started this **Conversation** and the user has not accepted it.
    pub(super) fn is_chat_request(&self, account_id: &AccountId, conversation_id: &str) -> bool {
        let mut providers = self.chat_providers.iter();
        providers
            .find(|provider| provider.account_id() == account_id)
            .is_some_and(|provider| provider.conversation_is_request(conversation_id))
    }

    /// Refuses a message to a **Conversation** that is not accepted.
    pub(super) fn check_accepted(
        &self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), ProviderError> {
        if self.is_chat_request(account_id, conversation_id) {
            return Err(ProviderError::new(self.chat_request_send_refusal()));
        }
        Ok(())
    }

    /// The line of the open **Conversation**, while it is a request.
    pub fn open_chat_request(&self) -> Option<ChatRequestLine> {
        let row = self.open_row()?;
        if !self.is_chat_request(&row.0, &row.1) {
            return None;
        }
        let state = &self.message_actions.request;
        let is_direct = self
            .conversation_for(&row.1)
            .is_some_and(|chat| chat.kind == ConversationKind::Direct);
        let labels = self.chat_request_labels();
        let (text, buttons) = if state.blocked.contains(&row) {
            (labels.blocked.to_owned(), Vec::new())
        } else if state.answering.as_ref() == Some(&row) {
            (labels.answering.to_owned(), Vec::new())
        } else if state.asking_block.as_ref() == Some(&row) {
            let buttons = vec![
                (ChatRequestButton::ReallyBlock, labels.really_block),
                (ChatRequestButton::KeepOpen, labels.cancel),
            ];
            (labels.ask_block.to_owned(), buttons)
        } else {
            let mut buttons = vec![(ChatRequestButton::Accept, labels.accept)];
            // Teams blocks a person, and in a Group nobody says which one.
            if is_direct {
                buttons.push((ChatRequestButton::Block, labels.block));
            }
            let text = match &state.refused {
                Some((of, reason)) if of == &row => format!("{} {reason}", labels.refused),
                _ if is_direct => labels.direct.to_owned(),
                _ => labels.group.to_owned(),
            };
            (text, buttons)
        };
        Some(ChatRequestLine { text, buttons })
    }

    /// A press on a button of the line.
    pub fn press_chat_request_button(&mut self, button: ChatRequestButton) {
        let Some(row) = self.open_row() else {
            return;
        };
        let state = &mut self.message_actions.request;
        let asked = state.asking_block.take();
        match button {
            ChatRequestButton::Accept => self.answer_chat_request(row, true),
            ChatRequestButton::Block => state.asking_block = Some(row),
            ChatRequestButton::ReallyBlock if asked.as_ref() == Some(&row) => {
                self.answer_chat_request(row, false);
            }
            ChatRequestButton::ReallyBlock | ChatRequestButton::KeepOpen => {}
        }
    }

    fn answer_chat_request(&mut self, row: Row, accept: bool) {
        let state = &mut self.message_actions.request;
        if state.answering.is_some() {
            return;
        }
        state.refused = None;
        state.answering = Some(row.clone());
        self.start_chat_request_answer(row, accept);
    }

    /// Teams took or refused the answer.
    pub(super) fn note_chat_request_answer(
        &mut self,
        row: Row,
        accept: bool,
        result: Result<(), ProviderError>,
    ) {
        let state = &mut self.message_actions.request;
        state.answering = None;
        match result {
            Err(err) => state.refused = Some((row, err.message)),
            Ok(()) if accept => {
                // The user has read it by now, and from here on the other side may know.
                if self.is_open_on(&row.0, &row.1) {
                    self.begin_open_mark_read(&row.0, &row.1);
                }
            }
            Ok(()) => {
                state.blocked.insert(row);
            }
        }
    }
}
