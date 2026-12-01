//! Slack chat adapter seam (ADR-0011). Live Web API wiring lands in later tickets;
//! this crate owns secret keys and a fake `ChatProvider` for Hub tests.

use std::collections::HashMap;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ConversationSummary, ProviderError, SessionHealth,
};

pub fn slack_secret_key(account_id: &AccountId, slack_account_id: &str) -> String {
    format!("slack:{}:{}", account_id.0, slack_account_id)
}

/// In-memory Slack `ChatProvider` for Hub tests (no Web API).
#[derive(Debug)]
pub struct FakeSlackChatProvider {
    pub account_id: AccountId,
    pub health: SessionHealth,
    pub conversations: Vec<ConversationSummary>,
    pub messages: HashMap<String, Vec<ChatLine>>,
    pub sent: Vec<(String, String)>,
    pub send_error: Option<ProviderError>,
    pub list_error: Option<ProviderError>,
}

impl FakeSlackChatProvider {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations: Vec::new(),
            messages: HashMap::new(),
            sent: Vec::new(),
            send_error: None,
            list_error: None,
        }
    }
}

impl ChatProvider for FakeSlackChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        if let Some(err) = &self.list_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        Ok(self.conversations.clone())
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self
            .messages
            .get(conversation_id)
            .cloned()
            .unwrap_or_default())
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        if let Some(err) = &self.send_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        if self.health != SessionHealth::Connected {
            return Err(ProviderError::new("Slack Session offline"));
        }
        self.sent
            .push((conversation_id.to_string(), text.to_string()));
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if let Some(conv) = self
            .conversations
            .iter_mut()
            .find(|c| c.id == conversation_id)
        {
            conv.unread_count = 0;
        }
        Ok(())
    }
}
