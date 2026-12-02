//! Org Conversation and Channel lists via chatsvc (library path, no page bridge).

use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use chatsvc::ChatListing;
use serde_json::{Value, json};
use xbabel_core::{
    AccountId, ChannelSummary, ChatLine, ChatProvider, ContextKind, ConversationKind,
    ConversationSummary, ProviderError, SessionHealth,
};

/// Org ChatProvider backed by a chatsvc listing snapshot (no Chromium).
#[derive(Debug, Clone)]
pub struct TeamsOrgLibraryChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Vec<ConversationSummary>,
    channels: Vec<ChannelSummary>,
}

impl TeamsOrgLibraryChat {
    /// Connected Org ChatProvider holding already-mapped summaries (Hub refresh / tests).
    pub fn connected(account_id: AccountId, conversations: Vec<ConversationSummary>) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
            channels: Vec::new(),
        }
    }

    /// Connected Org ChatProvider with Conversation and Channel summaries.
    pub fn connected_with_channels(
        account_id: AccountId,
        conversations: Vec<ConversationSummary>,
        channels: Vec<ChannelSummary>,
    ) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
            channels,
        }
    }

    /// Load the first Org page through a `MessageTransport` (fake in tests).
    pub async fn fetch_with_transport<T: MessageTransport>(
        transport: T,
        account_id: AccountId,
        region: &str,
    ) -> Result<Self, ProviderError> {
        let listing = ChatListing::with_transport(transport, region);
        let page = listing
            .page(&listing.first_page_url(50))
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let conversations =
            summaries_from_conversations(&page.conversations, &account_id, ContextKind::Work);
        let channels = channel_summaries_from_conversations(&page.conversations, &account_id);
        Ok(Self::connected_with_channels(
            account_id,
            conversations,
            channels,
        ))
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

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Ok(self.channels.clone())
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

/// Fetch the first Org page and map Channel threads to Hub `ChannelSummary` rows.
pub async fn list_org_channels<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    region: &str,
) -> Result<Vec<ChannelSummary>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .page(&listing.first_page_url(50))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(channel_summaries_from_conversations(
        &page.conversations,
        account_id,
    ))
}

/// Load the newest Org Channel posts and replies as Hub `ChatLine`s.
pub async fn latest_org_channel_messages<T: MessageTransport>(
    transport: T,
    region: &str,
    channel_id: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .messages(channel_id, None, 50)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(page
        .messages
        .iter()
        .filter_map(|message| {
            let id = message["id"].as_str()?.to_string();
            let body = message["content"].as_str().unwrap_or("").to_string();
            Some(ChatLine { id, body })
        })
        .collect())
}

/// Post plain text into an Org Channel (root post).
pub async fn send_org_channel_text<T: MessageTransport>(
    transport: T,
    region: &str,
    channel_id: &str,
    text: &str,
    display_name: &str,
) -> Result<String, ProviderError> {
    let messages = Messages::with_transport(transport, region);
    let html = format!("<p>{}</p>", html_escape(text));
    messages
        .post_message(
            &ConversationRef::channel_root(channel_id),
            &html,
            display_name,
            &json!({}),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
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
    let title = topic_title(row);
    let latest_line = latest_line(row);
    let unread_count = unread_count(row);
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

fn channel_summaries_from_conversations(
    rows: &[Value],
    account_id: &AccountId,
) -> Vec<ChannelSummary> {
    rows.iter()
        .filter_map(|row| channel_summary_from_conversation(row, account_id))
        .collect()
}

fn channel_summary_from_conversation(
    row: &Value,
    account_id: &AccountId,
) -> Option<ChannelSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if kind != ConversationKind::Channel {
        return None;
    }
    Some(ChannelSummary {
        id,
        account_id: account_id.clone(),
        title: topic_title(row),
        unread_count: unread_count(row),
        latest_line: latest_line(row),
    })
}

fn topic_title(row: &Value) -> String {
    row["threadProperties"]["topic"]
        .as_str()
        .filter(|topic| !topic.trim().is_empty())
        .or_else(|| row["lastMessage"]["imdisplayname"].as_str())
        .unwrap_or("")
        .to_string()
}

fn latest_line(row: &Value) -> String {
    row["lastMessage"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

fn unread_count(row: &Value) -> u32 {
    row["properties"]["alerts"]
        .as_str()
        .and_then(|raw| raw.parse().ok())
        .or_else(|| row["properties"]["alerts"].as_u64().map(|n| n as u32))
        .unwrap_or(0)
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
