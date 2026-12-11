//! The first load of the latest messages of the **Call**'s **Conversation**, once and off the
//! UI side. The in-call chat (`call_chat_lines`) only reads what this module stored.

use super::*;

/// The latest messages of the **Call**'s **Conversation**, as far as the **Hub** has them.
#[derive(Debug, Default)]
pub(crate) struct CallChatHistory {
    /// The **Conversation** whose first load was asked for. Another id starts a new load.
    requested: Option<String>,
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
        if self.call_chat_history.requested.as_deref() != Some(conversation_id.as_str()) {
            // Not listed yet: ask again on a later tick.
            let listed = self.call_chat_provider(&conversation_id).is_some();
            self.call_chat_history = CallChatHistory {
                requested: listed.then(|| conversation_id.clone()),
                ..CallChatHistory::default()
            };
            return self.begin_call_chat_history(&conversation_id);
        }
        self.call_chat_history.pending && self.take_call_chat_history(&conversation_id)
    }

    /// Take the finished background load of `conversation_id`; a load of another id is dropped.
    fn take_call_chat_history(&mut self, conversation_id: &str) -> bool {
        let Some(provider) = self.call_chat_provider(conversation_id) else {
            return false;
        };
        let Some((loaded_id, loaded)) = provider.take_background_latest_messages() else {
            return false;
        };
        if loaded_id != conversation_id {
            return false;
        }
        self.call_chat_history.pending = false;
        match loaded {
            Ok(lines) => {
                self.call_chat_history.lines = lines;
                true
            }
            Err(_) => false,
        }
    }

    /// Ask the **ChatProvider** of the **Conversation** for its latest messages, in the background
    /// when it can; otherwise read them once here.
    fn begin_call_chat_history(&mut self, conversation_id: &str) -> bool {
        let Some(provider) = self.call_chat_provider(conversation_id) else {
            return false;
        };
        if provider.begin_background_latest_messages(conversation_id) {
            self.call_chat_history.pending = true;
            return false;
        }
        // No background load (fixtures, Providers without one): one read here, on the tick.
        let Ok(lines) = provider.latest_messages(conversation_id) else {
            return false;
        };
        self.call_chat_history.lines = lines;
        true
    }

    fn call_chat_provider(&self, conversation_id: &str) -> Option<&dyn ChatProvider> {
        let account_id = &self.conversation_for(conversation_id)?.account_id;
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .map(|provider| provider.as_ref())
    }
}
