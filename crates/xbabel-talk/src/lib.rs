//! Nextcloud Talk chat **Provider** (ADR-0012): fake for Hub tests; live Spreed OCS in ticket 06.

use std::collections::HashMap;

use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ConversationKind, ConversationSummary, ProviderError,
    SessionHealth,
};

pub fn talk_secret_key(account_id: &AccountId, talk_account_id: &str) -> String {
    format!("talk:{}:{}", account_id.0, talk_account_id)
}

/// Spreed room `type` filter — 1:1 and closed groups only (Spike G / ADR-0012).
pub fn keep_spreed_room_type(type_id: i64) -> bool {
    matches!(type_id, 1 | 2)
}

/// Map Spreed room `type` to Hub `ConversationKind`; public/changelog return `None`.
pub fn map_spreed_conversation_kind(type_id: i64) -> Option<ConversationKind> {
    match type_id {
        1 => Some(ConversationKind::Direct),
        2 => Some(ConversationKind::Group),
        _ => None,
    }
}

/// Keep Talk **Conversation**s that belong in the Hub inbox (Spreed type 1+2 → Direct/Group).
pub fn filter_inbox_conversations(list: &[ConversationSummary]) -> Vec<ConversationSummary> {
    list.iter()
        .filter(|chat| chat.kind.is_stored())
        .cloned()
        .collect()
}

/// In-memory Talk `ChatProvider` for Hub tests (no Spreed OCS).
#[derive(Debug)]
pub struct FakeTalkChatProvider {
    pub account_id: AccountId,
    pub health: SessionHealth,
    pub conversations: Vec<ConversationSummary>,
    pub messages: HashMap<String, Vec<ChatLine>>,
    pub sent: Vec<(String, String)>,
    pub send_error: Option<ProviderError>,
    pub list_error: Option<ProviderError>,
    pub history_error: Option<ProviderError>,
}

impl FakeTalkChatProvider {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations: Vec::new(),
            messages: HashMap::new(),
            sent: Vec::new(),
            send_error: None,
            list_error: None,
            history_error: None,
        }
    }
}

impl ChatProvider for FakeTalkChatProvider {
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
        if let Some(err) = &self.history_error {
            return Err(ProviderError::new(err.message.clone()));
        }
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
            return Err(ProviderError::new("Talk Session offline"));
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