//! Matrix chat adapter seam (ADR-0009). Live `matrix-sdk` wiring lands in later tickets;
//! this crate owns secret keys and a fake `ChatProvider` for Hub tests.

use std::collections::{HashMap, HashSet};
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ConversationSummary, ProviderError, SessionHealth,
};

/// Keep Matrix rooms that belong in the Hub inbox (DMs / private groups / bots).
pub fn filter_inbox_conversations(list: &[ConversationSummary]) -> Vec<ConversationSummary> {
    list.iter()
        .filter(|chat| chat.kind.is_stored())
        .cloned()
        .collect()
}

/// Hub copy when a room is encrypted but the SDK cannot decrypt (ADR-0009).
pub const MATRIX_ELEMENT_FALLBACK: &str = "verschlüsselt — in Element öffnen";

pub fn matrix_secret_key(account_id: &AccountId, matrix_account_id: &str) -> String {
    format!("matrix:{}:{}", account_id.0, matrix_account_id)
}

/// Non-secret + token bundle needed for `matrix-sdk` `restore_session` (Spike E).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixRestoreSession {
    pub homeserver_url: String,
    pub user_id: String,
    pub device_id: String,
    pub access_token: String,
}

/// Validate Spike-E restore inputs before touching the network.
pub fn prepare_restore_session(
    homeserver_url: &str,
    user_id: &str,
    device_id: &str,
    access_token: &str,
) -> Result<MatrixRestoreSession, String> {
    let homeserver_url = homeserver_url.trim();
    let user_id = user_id.trim();
    let device_id = device_id.trim();
    let access_token = access_token.trim();
    if homeserver_url.is_empty() {
        return Err("Matrix Homeserver-URL fehlt".into());
    }
    if !user_id.starts_with('@') || !user_id.contains(':') {
        return Err("Matrix MXID ungültig (erwartet @user:server)".into());
    }
    if device_id.is_empty() {
        return Err("Matrix Device-ID fehlt".into());
    }
    if access_token.is_empty() {
        return Err("Matrix Access-Token fehlt".into());
    }
    Ok(MatrixRestoreSession {
        homeserver_url: homeserver_url.to_string(),
        user_id: user_id.to_string(),
        device_id: device_id.to_string(),
        access_token: access_token.to_string(),
    })
}

/// In-memory Matrix `ChatProvider` for Hub tests (no homeserver).
#[derive(Debug)]
pub struct FakeMatrixChatProvider {
    pub account_id: AccountId,
    pub health: SessionHealth,
    pub conversations: Vec<ConversationSummary>,
    pub messages: HashMap<String, Vec<ChatLine>>,
    pub sent: Vec<(String, String)>,
    /// Room ids that stay encrypted / undecryptable → Element fallback.
    pub undecryptable: HashSet<String>,
    pub send_error: Option<ProviderError>,
}

impl FakeMatrixChatProvider {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations: Vec::new(),
            messages: HashMap::new(),
            sent: Vec::new(),
            undecryptable: HashSet::new(),
            send_error: None,
        }
    }
}

impl ChatProvider for FakeMatrixChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(filter_inbox_conversations(&self.conversations))
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if self.undecryptable.contains(conversation_id) {
            return Err(ProviderError::new(MATRIX_ELEMENT_FALLBACK));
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
            return Err(ProviderError::new("Matrix Session offline"));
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
