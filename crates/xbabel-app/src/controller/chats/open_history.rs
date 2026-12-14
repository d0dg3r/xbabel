//! Opening a **Conversation** or a **Channel** without waiting: the background load of its
//! latest messages and its mark read through the chat action pair (ADR-0038).

use super::*;
use xbabel_core::{ChatAction, ChatActionTicket};

/// The mark the open **Conversation** or **Channel** carries while its latest messages load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryMark {
    Loading,
    CouldNotLoad,
}

/// Background loads of latest messages the **Hub** started on an open, and their lines.
#[derive(Debug, Default)]
pub(crate) struct OpenHistory {
    /// Loads started and not taken yet.
    loading: Vec<(AccountId, String)>,
}

impl HubController {
    /// Start the background load of `conversation_id`. `false` when the **Provider** has none:
    /// the caller opens on its own side.
    pub(super) fn begin_open_history(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> bool {
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
        else {
            return false;
        };
        if !provider.begin_background_latest_messages(conversation_id) {
            return false;
        }
        let key = (account_id.clone(), conversation_id.to_string());
        if !self.open_history.loading.contains(&key) {
            self.open_history.loading.push(key);
        }
        true
    }

    /// The lines the **Hub** already holds for `conversation_id`.
    pub(super) fn held_lines(&self, conversation_id: &str) -> Vec<ChatLine> {
        self.live_conversation_lines
            .get(conversation_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Mark `conversation_id` read through the action pair; a **Provider** without the pair
    /// marks it on the caller (until ticket 10). A failure is logged only.
    pub(super) fn begin_open_mark_read(&mut self, account_id: &AccountId, conversation_id: &str) {
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
        else {
            return;
        };
        let started: Option<ChatActionTicket> = provider.begin_chat_action(ChatAction::MarkRead {
            conversation_id: conversation_id.to_string(),
        });
        if started.is_some() {
            return;
        }
        if let Err(err) = provider.mark_read(conversation_id)
            && !err.is_gated()
        {
            log_failed_mark_read(conversation_id, &err);
        }
    }

    /// The mark of the open **Conversation** or **Channel** while its latest messages load.
    pub fn open_history_mark(&self) -> Option<HistoryMark> {
        let open = self.open_thread.as_ref()?;
        let account_id = self.selected_conversation_account.as_ref()?;
        self.open_history
            .loading
            .iter()
            .any(|(account, id)| account == account_id && id == &open.conversation_id)
            .then_some(HistoryMark::Loading)
    }
}

fn log_failed_mark_read(conversation_id: &str, err: &ProviderError) {
    write_error_log_line(format!(
        "mark read of {conversation_id} failed: {}",
        err.message
    ));
}
