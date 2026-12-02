//! Personal Conversation list / history / send via chatsvc page-fetch on `teams.live.com`.
//! Unresearched Personal surfaces fail openly through [`personal_not_researched`].

use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use chatsvc::personal::{
    PersonalOperation, PersonalProtocol, fetch_messages, fetch_updates,
};
use serde_json::{Value, json};
use xbabel_core::{
    AccountId, CallProvider, CallState, ChannelSummary, ChatLine, ChatProvider, ContextKind,
    ConversationKind, ConversationSummary, PresenceProvider, PresenceStatus, ProviderError,
    SessionHealth,
};

/// Fetch Personal CSA updates and map stored Conversation kinds to Hub summaries.
pub async fn list_personal_conversations<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
) -> Result<Vec<ConversationSummary>, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::ListConversations)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let updates = fetch_updates(&transport)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(summaries_from_csa_chats(
        updates
            .get("chats")
            .and_then(Value::as_array)
            .map(|rows| rows.as_slice())
            .unwrap_or(&[]),
        account_id,
    ))
}

fn summaries_from_csa_chats(
    rows: &[Value],
    account_id: &AccountId,
) -> Vec<ConversationSummary> {
    rows.iter()
        .filter_map(|row| summary_from_csa_chat(row, account_id))
        .collect()
}

fn summary_from_csa_chat(row: &Value, account_id: &AccountId) -> Option<ConversationSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if !kind.is_stored() {
        return None;
    }
    let title = row["title"]
        .as_str()
        .map(str::trim)
        .filter(|topic| !topic.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            row["members"]
                .as_array()
                .into_iter()
                .flatten()
                .find_map(|member| {
                    member["friendlyName"]
                        .as_str()
                        .or_else(|| member["displayName"].as_str())
                        .map(str::trim)
                        .filter(|name| !name.is_empty())
                        .map(str::to_owned)
                })
        })
        .or_else(|| {
            row.pointer("/lastMessage/imdisplayname")
                .or_else(|| row.pointer("/lastMessage/imDisplayName"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    let latest_line = row
        .pointer("/lastMessage/content")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let unread_count = row["unreadCount"]
        .as_u64()
        .or_else(|| row["unread"].as_bool().map(u64::from))
        .unwrap_or(0) as u32;
    Some(ConversationSummary {
        id,
        account_id: account_id.clone(),
        context: ContextKind::Personal,
        kind,
        title,
        unread_count,
        latest_line,
        presence: None,
    })
}

/// Fetch the latest Personal messages for one Conversation via page-fetch.
pub async fn latest_personal_messages<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::ReadMessages)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let natives = fetch_messages(&transport, conversation_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(natives
        .iter()
        .filter_map(|message| {
            let id = message["id"].as_str()?.to_string();
            let body = message["content"].as_str().unwrap_or("").to_string();
            Some(ChatLine::plain(id, body))
        })
        .collect())
}

/// Send plain text on a Personal Conversation via page-fetch (no consumer token in Rust).
pub async fn send_personal_text<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    display_name: &str,
) -> Result<String, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::SendMessage)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let messages = Messages::for_personal(transport);
    let html = format!("<p>{}</p>", html_escape(text));
    messages
        .post_message(
            &ConversationRef::chat(conversation_id),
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

/// Map a chatsvc Personal `NotResearched` error into a visible Hub `ProviderError`.
pub fn personal_not_researched(operation: PersonalOperation) -> ProviderError {
    match PersonalProtocol::new().ensure_researched(operation) {
        Ok(()) => ProviderError::new(format!(
            "personal Teams operation `{}` unexpectedly open",
            operation.as_str()
        )),
        Err(err) => ProviderError::new(err.to_string()),
    }
}

/// Visible gate for Personal surfaces that are not a chatsvc `PersonalOperation` yet
/// (Channel list, cards, GIFs, ScheduledMessage).
pub fn personal_surface_not_researched(surface: &str) -> ProviderError {
    ProviderError::new(format!(
        "personal Teams operation `{surface}` is not researched yet; capture teams.live.com first"
    ))
}

/// Personal ChatProvider holding CSA-mapped summaries (Hub cache / tests).
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Vec<ConversationSummary>,
    messages: Vec<(String, Vec<ChatLine>)>,
}

impl TeamsPersonalLibraryChat {
    pub fn connected(account_id: AccountId, conversations: Vec<ConversationSummary>) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
            messages: Vec::new(),
        }
    }

    pub async fn fetch_with_transport<T: MessageTransport>(
        transport: T,
        account_id: AccountId,
    ) -> Result<Self, ProviderError> {
        let conversations = list_personal_conversations(transport, &account_id).await?;
        Ok(Self::connected(account_id, conversations))
    }

    pub fn with_messages(mut self, conversation_id: &str, lines: Vec<ChatLine>) -> Self {
        self.messages.push((conversation_id.to_owned(), lines));
        self
    }
}

impl ChatProvider for TeamsPersonalLibraryChat {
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
        self.messages
            .iter()
            .find(|(id, _)| id == conversation_id)
            .map(|(_, lines)| lines.clone())
            .ok_or_else(|| ProviderError::new(format!("keine Nachrichten für {conversation_id}")))
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        // Live write path is [`send_personal_text`] (page-fetch). Sync ChatProvider is cache-facing.
        Err(ProviderError::unsupported("send_text"))
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::ReadReceipts))
    }

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Err(personal_surface_not_researched("channel"))
    }

    fn add_reaction(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _reaction: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::React))
    }

    fn remove_reaction(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _reaction: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::React))
    }

    fn invoke_card_action(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _action_name: &str,
        _action_value_json: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_surface_not_researched("card"))
    }

    fn send_gif(
        &mut self,
        _conversation_id: &str,
        _gif_url: &str,
        _title: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_surface_not_researched("gif"))
    }
}

/// Personal Presence always fails until a capture marks the route researched.
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryPresence {
    account_id: AccountId,
}

impl TeamsPersonalLibraryPresence {
    pub fn new(account_id: AccountId) -> Self {
        Self { account_id }
    }
}

impl PresenceProvider for TeamsPersonalLibraryPresence {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
        Err(personal_not_researched(PersonalOperation::Presence))
    }

    fn presence_for_participant(
        &self,
        _participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        Err(personal_not_researched(PersonalOperation::Presence))
    }
}

/// Personal Call always fails until calling is captured on `teams.live.com`.
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryCall {
    account_id: AccountId,
}

impl TeamsPersonalLibraryCall {
    pub fn new(account_id: AccountId) -> Self {
        Self { account_id }
    }
}

impl CallProvider for TeamsPersonalLibraryCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        None
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::CallSignalling))
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::CallSignalling))
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::CallSignalling))
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::CallSignalling))
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::CallSignalling))
    }

    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::CallSignalling))
    }
}

fn conversation_kind(row: &Value) -> Option<ConversationKind> {
    let id = row["id"].as_str().unwrap_or("");
    if matches!(row["threadType"].as_str(), Some("topic" | "space")) {
        return Some(ConversationKind::Channel);
    }
    if row["isOneOnOne"].as_bool() == Some(true)
        || id.ends_with("@unq.gbl.spaces")
        || id == "48:notes"
    {
        return Some(ConversationKind::Direct);
    }
    match row["chatType"].as_str() {
        Some("meeting") => Some(ConversationKind::MeetingChat),
        Some("oneOnOne") => Some(ConversationKind::Direct),
        _ => Some(ConversationKind::Group),
    }
}
