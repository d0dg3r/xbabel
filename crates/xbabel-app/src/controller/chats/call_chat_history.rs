//! The first load of the latest messages of the **Call**'s **Conversation**, once and off the
//! UI side. The in-call chat (`call_chat_lines`) only reads what this module stored.

use super::*;

/// The latest messages of the **Call**'s **Conversation**, as far as the **Hub** has them.
#[derive(Debug, Default)]
pub(crate) struct CallChatHistory {
    /// The **Account** and **Conversation** whose first load was asked for. Another one starts
    /// a new load.
    requested: Option<(AccountId, String)>,
    /// The background load has started and was not taken yet.
    pending: bool,
    /// The latest messages the first load brought.
    pub(crate) lines: Vec<ChatLine>,
}

impl HubController {
    /// Every tick: start the first load once the **Call**'s **Conversation** is known, and take a
    /// finished background load. `true` when the in-call chat got new lines.
    pub fn poll_call_chat_history(&mut self) -> bool {
        let Some(conversation_id) = self.call.active_call_conversation_id.clone() else {
            self.call_chat_history = CallChatHistory::default();
            return false;
        };
        let wanted = self
            .call_chat_account(&conversation_id)
            .map(|account_id| (account_id, conversation_id));
        if wanted.is_none() || self.call_chat_history.requested != wanted {
            // Not listed yet: ask again on a later tick.
            let listed = wanted.filter(|key| self.call_chat_provider(key).is_some());
            self.call_chat_history = CallChatHistory {
                pending: listed
                    .as_ref()
                    .is_some_and(|key| self.begin_call_chat_history(key)),
                requested: listed,
                ..CallChatHistory::default()
            };
            return false;
        }
        self.call_chat_history.pending && self.take_latest_message_loads()
    }

    /// A finished load of latest messages, taken for every **Provider** at once. `true` when it
    /// was the first load of the **Call**'s **Conversation**.
    pub(super) fn accept_call_chat_history(
        &mut self,
        loaded_key: &(AccountId, String),
        loaded: &Result<Vec<ChatLine>, ProviderError>,
    ) -> bool {
        if !self.call_chat_history.pending
            || self.call_chat_history.requested.as_ref() != Some(loaded_key)
        {
            return false;
        }
        self.call_chat_history.pending = false;
        match loaded {
            Ok(lines) => {
                self.call_chat_history.lines = lines.clone();
                true
            }
            Err(_) => false,
        }
    }

    /// Ask the **ChatProvider** of the **Conversation** for its latest messages in the
    /// background. A **Provider** that does not start the load leaves the in-call chat to its
    /// live lines; nothing loads on the tick.
    fn begin_call_chat_history(&self, key: &(AccountId, String)) -> bool {
        self.call_chat_provider(key)
            .is_some_and(|provider| provider.begin_background_latest_messages(&key.1))
    }

    fn call_chat_provider(
        &self,
        (account_id, conversation_id): &(AccountId, String),
    ) -> Option<&dyn ChatProvider> {
        self.conversation_for(conversation_id)?;
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .map(|provider| provider.as_ref())
    }
}
