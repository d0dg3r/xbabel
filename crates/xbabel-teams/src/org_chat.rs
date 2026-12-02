//! Org Conversation list and thread via chatsvc (library path, no page bridge).

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use chatsvc::{ChatListing, Conversations};
use serde_json::{Value, json};
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, SessionHealth,
};

/// Org ChatProvider backed by a chatsvc listing / thread snapshot (no Chromium).
#[derive(Debug, Clone)]
pub struct TeamsOrgLibraryChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Vec<ConversationSummary>,
    display_name: String,
    threads: HashMap<String, Vec<ChatLine>>,
    last_arrival_ms: HashMap<String, i64>,
    marked_read: Vec<String>,
    sent_texts: Vec<(String, String)>,
    history_error: Option<String>,
    send_error: Option<String>,
    mark_read_error: Option<String>,
}

impl TeamsOrgLibraryChat {
    /// Connected Org ChatProvider holding already-mapped summaries (Hub refresh / tests).
    pub fn connected(account_id: AccountId, conversations: Vec<ConversationSummary>) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
            display_name: String::new(),
            threads: HashMap::new(),
            last_arrival_ms: HashMap::new(),
            marked_read: Vec::new(),
            sent_texts: Vec::new(),
            history_error: None,
            send_error: None,
            mark_read_error: None,
        }
    }

    /// Display name used when posting plain text through chatsvc.
    pub fn with_display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = display_name.into();
        self
    }

    /// Seed the latest page for one Org Conversation (Hub / provider tests).
    pub fn with_thread(
        mut self,
        conversation_id: impl Into<String>,
        lines: Vec<ChatLine>,
        last_arrival_ms: i64,
    ) -> Self {
        let conversation_id = conversation_id.into();
        self.last_arrival_ms
            .insert(conversation_id.clone(), last_arrival_ms);
        self.threads.insert(conversation_id, lines);
        self
    }

    /// Force `latest_messages` to fail while leaving the Conversation cache alone.
    pub fn with_history_error(mut self, message: impl Into<String>) -> Self {
        self.history_error = Some(message.into());
        self
    }

    /// Force `send_text` to fail while leaving the Conversation cache alone.
    pub fn with_send_error(mut self, message: impl Into<String>) -> Self {
        self.send_error = Some(message.into());
        self
    }

    /// Force `mark_read` to fail while leaving the Conversation cache alone.
    pub fn with_mark_read_error(mut self, message: impl Into<String>) -> Self {
        self.mark_read_error = Some(message.into());
        self
    }

    /// Display name used for Org sends.
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Last message arrival used for chatsvc mark-read on this Conversation.
    pub fn last_arrival_ms(&self, conversation_id: &str) -> Option<i64> {
        self.last_arrival_ms.get(conversation_id).copied()
    }

    /// Conversation ids that were marked read through this provider.
    pub fn marked_read(&self) -> &[String] {
        &self.marked_read
    }

    /// Plain-text sends recorded by this provider (conversation id, body).
    pub fn sent_texts(&self) -> &[(String, String)] {
        &self.sent_texts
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

    /// Replace the open thread from a chatsvc message page (fake transport in tests).
    pub async fn load_thread_with_transport<T: MessageTransport>(
        &mut self,
        transport: T,
        conversation_id: &str,
        region: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let lines = latest_org_messages(transport, conversation_id, region).await?;
        let last_arrival_ms = lines
            .last()
            .and_then(|line| line.id.parse().ok())
            .unwrap_or(0);
        self.last_arrival_ms
            .insert(conversation_id.to_string(), last_arrival_ms);
        self.threads
            .insert(conversation_id.to_string(), lines.clone());
        Ok(lines)
    }

    /// Plain-text send through chatsvc, then record it on this provider.
    pub async fn send_text_with_transport<T: MessageTransport>(
        &mut self,
        transport: T,
        conversation_id: &str,
        text: &str,
        region: &str,
    ) -> Result<(), ProviderError> {
        send_org_text(
            transport,
            conversation_id,
            text,
            &self.display_name,
            region,
        )
        .await?;
        self.sent_texts
            .push((conversation_id.to_string(), text.to_string()));
        Ok(())
    }

    /// Mark-read through chatsvc using the last loaded arrival, then record it.
    pub async fn mark_read_with_transport<T: MessageTransport>(
        &mut self,
        transport: T,
        conversation_id: &str,
        region: &str,
    ) -> Result<(), ProviderError> {
        let last_arrival_ms = self
            .last_arrival_ms
            .get(conversation_id)
            .copied()
            .unwrap_or(0);
        mark_org_read(transport, conversation_id, last_arrival_ms, region).await?;
        if !self.marked_read.iter().any(|id| id == conversation_id) {
            self.marked_read.push(conversation_id.to_string());
        }
        Ok(())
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

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if let Some(message) = &self.history_error {
            return Err(ProviderError::new(message.clone()));
        }
        self.threads
            .get(conversation_id)
            .cloned()
            .ok_or_else(|| ProviderError::new("Org-Conversation-Verlauf fehlt"))
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.send_error {
            return Err(ProviderError::new(message.clone()));
        }
        self.sent_texts
            .push((conversation_id.to_string(), text.to_string()));
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.mark_read_error {
            return Err(ProviderError::new(message.clone()));
        }
        if !self.marked_read.iter().any(|id| id == conversation_id) {
            self.marked_read.push(conversation_id.to_string());
        }
        Ok(())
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

const LATEST_PAGE_SIZE: usize = 50;

/// Load the newest Org message page and return Hub lines oldest-first.
pub async fn latest_org_messages<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    region: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .messages(conversation_id, None, LATEST_PAGE_SIZE)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(chat_lines_from_messages(&page.messages))
}

fn chat_lines_from_messages(messages: &[Value]) -> Vec<ChatLine> {
    messages
        .iter()
        .rev()
        .filter_map(chat_line_from_message)
        .collect()
}

fn chat_line_from_message(message: &Value) -> Option<ChatLine> {
    let id = message
        .get("id")
        .and_then(|value| value.as_str().map(str::to_owned).or_else(|| {
            value.as_i64().map(|n| n.to_string()).or_else(|| value.as_u64().map(|n| n.to_string()))
        }))?;
    let body = message
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Some(ChatLine { id, body })
}

/// Post plain text on an Org Conversation through chatsvc (escaped as RichText/Html).
pub async fn send_org_text<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    display_name: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    let html = escape_plain_text(text);
    messages
        .post_message(
            &ConversationRef::chat(conversation_id),
            &html,
            display_name,
            &json!({}),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(())
}

fn escape_plain_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Mark an Org Conversation read by writing the chatsvc consumption horizon.
pub async fn mark_org_read<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    last_arrival_ms: i64,
    region: &str,
) -> Result<(), ProviderError> {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(last_arrival_ms);
    // Same shape as chatsvc::read_horizon::read_up_to: arrival;now;0
    let horizon = format!("{last_arrival_ms};{now_ms};0");
    Conversations::with_transport(transport, region)
        .set_read_horizon(conversation_id, &horizon)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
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
