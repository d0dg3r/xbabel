//! Org Conversation list via chatsvc (library path, no page bridge).

use chatsvc::messages::MessageTransport;
use chatsvc::ChatListing;
use serde_json::Value;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, SessionHealth,
};

/// Org ChatProvider backed by a chatsvc listing snapshot (no Chromium).
#[derive(Debug, Clone)]
pub struct TeamsOrgLibraryChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Vec<ConversationSummary>,
}

impl TeamsOrgLibraryChat {
    /// Connected Org ChatProvider holding already-mapped summaries (Hub refresh / tests).
    pub fn connected(account_id: AccountId, conversations: Vec<ConversationSummary>) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
        }
    }

    /// Load the first Org conversation page through a `MessageTransport` (fake in tests).
    pub async fn fetch_with_transport<T: MessageTransport>(
        transport: T,
        account_id: AccountId,
        region: &str,
    ) -> Result<Self, ProviderError> {
        let conversations = list_org_conversations(transport, &account_id, region).await?;
        Ok(Self::connected(account_id, conversations))
    }
}

impl ChatProvider for TeamsOrgLibraryChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.conversations.clone())
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Err(ProviderError::unsupported("latest_messages"))
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("send_text"))
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("mark_read"))
    }
}

/// Fetch the first Org conversation page and map stored kinds to Hub summaries.
pub async fn list_org_conversations<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    region: &str,
) -> Result<Vec<ConversationSummary>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .page(&listing.first_page_url(50))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(summaries_from_conversations(
        &page.conversations,
        account_id,
        ContextKind::Work,
    ))
}

fn summaries_from_conversations(
    rows: &[Value],
    account_id: &AccountId,
    context: ContextKind,
) -> Vec<ConversationSummary> {
    rows.iter()
        .filter_map(|row| summary_from_conversation(row, account_id, context))
        .collect()
}

fn summary_from_conversation(
    row: &Value,
    account_id: &AccountId,
    context: ContextKind,
) -> Option<ConversationSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if !kind.is_stored() {
        return None;
    }
    let title = row["threadProperties"]["topic"]
        .as_str()
        .filter(|topic| !topic.trim().is_empty())
        .or_else(|| row["lastMessage"]["imdisplayname"].as_str())
        .unwrap_or("")
        .to_string();
    let latest_line = row["lastMessage"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let unread_count = row["properties"]["alerts"]
        .as_str()
        .and_then(|raw| raw.parse().ok())
        .or_else(|| row["properties"]["alerts"].as_u64().map(|n| n as u32))
        .unwrap_or(0);
    Some(ConversationSummary {
        id,
        account_id: account_id.clone(),
        context,
        kind,
        title,
        unread_count,
        latest_line,
        presence: None,
    })
}

fn conversation_kind(row: &Value) -> Option<ConversationKind> {
    let id = row["id"].as_str().unwrap_or("");
    if id.ends_with("@unq.gbl.spaces") {
        return Some(ConversationKind::Direct);
    }
    let thread = &row["threadProperties"];
    match thread["productThreadType"].as_str() {
        Some("OneToOneChat") => Some(ConversationKind::Direct),
        Some("Meeting") => Some(ConversationKind::MeetingChat),
        Some("Chat") => Some(ConversationKind::Group),
        Some("Bot") => Some(ConversationKind::Bot),
        Some(_) => None,
        None => match thread["threadType"].as_str() {
            Some("chat") if id.starts_with("19:") => Some(ConversationKind::Group),
            Some("meeting") => Some(ConversationKind::MeetingChat),
            Some("topic" | "space") => Some(ConversationKind::Channel),
            _ => None,
        },
    }
}
