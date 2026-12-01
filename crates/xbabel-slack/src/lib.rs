//! Slack chat **Provider** seam (ADR-0011). Live Web API wiring lands in later tickets;
//! this crate owns secret keys and a fake `ChatProvider` for Hub tests.

use std::collections::HashMap;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ConversationKind, ConversationSummary, ProviderError,
    SessionHealth,
};

pub fn slack_secret_key(account_id: &AccountId, slack_account_id: &str) -> String {
    format!("slack:{}:{}", account_id.0, slack_account_id)
}

/// Map Slack channel flags to a Hub `ConversationKind` (Spike F / ADR-0011).
///
/// IM → Direct, MPIM / private channel → Group. Public channels return `None`.
pub fn map_slack_conversation_kind(
    is_im: bool,
    is_mpim: bool,
    is_private: bool,
) -> Option<ConversationKind> {
    if is_im {
        Some(ConversationKind::Direct)
    } else if is_mpim || is_private {
        Some(ConversationKind::Group)
    } else {
        None
    }
}

/// Keep Slack **Conversation**s that belong in the Hub inbox (IM / MPIM / private → Direct/Group).
pub fn filter_inbox_conversations(list: &[ConversationSummary]) -> Vec<ConversationSummary> {
    list.iter()
        .filter(|chat| chat.kind.is_stored())
        .cloned()
        .collect()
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
        Ok(filter_inbox_conversations(&self.conversations))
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
