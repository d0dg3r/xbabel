//! Nextcloud Talk chat **Provider** (ADR-0012): fake for Hub tests + live Spreed OCS (`TalkHttpChatProvider`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use serde::Deserialize;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, SessionHealth, split_message_code_blocks,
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

/// Live Spreed OCS `ChatProvider` (Spike G / ADR-0012). `base_url` is injectable for mock HTTP in CI.
pub struct TalkHttpChatProvider {
    account_id: AccountId,
    base_url: String,
    username: String,
    app_password: String,
    context: ContextKind,
    client: reqwest::blocking::Client,
    /// User id of the signed-in user; the login name may differ from it.
    signed_in_user_id: Mutex<Option<String>>,
    /// Rooms with a mention, from the last list.
    mentioned: Mutex<Vec<String>>,
}

impl TalkHttpChatProvider {
    pub fn new(
        account_id: AccountId,
        base_url: impl Into<String>,
        username: impl Into<String>,
        app_password: impl Into<String>,
    ) -> Self {
        Self::with_context(
            account_id,
            base_url,
            username,
            app_password,
            ContextKind::Work,
        )
    }

    pub fn with_context(
        account_id: AccountId,
        base_url: impl Into<String>,
        username: impl Into<String>,
        app_password: impl Into<String>,
        context: ContextKind,
    ) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .expect("reqwest client");
        Self {
            account_id,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            username: username.into(),
            app_password: app_password.into(),
            context,
            client,
            signed_in_user_id: Mutex::new(None),
            mentioned: Mutex::default(),
        }
    }

    /// Asked once per **Provider**; a failed answer is asked again next time.
    fn signed_in_user(&self) -> Result<String, ProviderError> {
        #[derive(Debug, Deserialize)]
        struct WireUser {
            id: String,
        }
        if let Ok(stored) = self.signed_in_user_id.lock()
            && let Some(user_id) = stored.as_ref()
        {
            return Ok(user_id.clone());
        }
        let envelope: OcsEnvelope<WireUser> = self.get_ocs("/ocs/v2.php/cloud/user?format=json")?;
        if let Ok(mut stored) = self.signed_in_user_id.lock() {
            *stored = Some(envelope.ocs.data.id.clone());
        }
        Ok(envelope.ocs.data.id)
    }

    /// The request URL, if the app password may go there: https, or plain http to this
    /// machine (audit B4).
    fn credentialed_url(&self, path: &str) -> Result<String, ProviderError> {
        let url = format!("{}{path}", self.base_url);
        if xbabel_core::web_credentials::may_carry_credentials(&url) {
            Ok(url)
        } else {
            Err(ProviderError::new(
                xbabel_core::web_credentials::PLAIN_HTTP_REFUSED,
            ))
        }
    }

    fn authorization(&self) -> String {
        format!(
            "Basic {}",
            B64.encode(format!("{}:{}", self.username, self.app_password))
        )
    }

    fn get_ocs<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<T, ProviderError> {
        let url = self.credentialed_url(path)?;
        let resp = self
            .client
            .get(&url)
            .header("Authorization", self.authorization())
            .header("OCS-APIRequest", "true")
            .header("Accept", "application/json")
            .send()
            .map_err(|err| ProviderError::new(format!("talk GET {path}: {err}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .map_err(|err| ProviderError::new(format!("talk GET {path} body: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(format!(
                "talk GET {path} HTTP {status}: {text}"
            )));
        }
        serde_json::from_str(&text)
            .map_err(|err| ProviderError::new(format!("talk GET {path} json: {err}")))
    }

    fn post_ocs<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<T, ProviderError> {
        let url = self.credentialed_url(path)?;
        let mut req = self
            .client
            .post(&url)
            .header("Authorization", self.authorization())
            .header("OCS-APIRequest", "true")
            .header("Accept", "application/json");
        if let Some(json_body) = body {
            let payload = serde_json::to_string(&json_body)
                .map_err(|err| ProviderError::new(format!("talk POST {path} encode: {err}")))?;
            req = req.header("Content-Type", "application/json").body(payload);
        }
        let resp = req
            .send()
            .map_err(|err| ProviderError::new(format!("talk POST {path}: {err}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .map_err(|err| ProviderError::new(format!("talk POST {path} body: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(format!(
                "talk POST {path} HTTP {status}: {text}"
            )));
        }
        serde_json::from_str(&text)
            .map_err(|err| ProviderError::new(format!("talk POST {path} json: {err}")))
    }
}

#[derive(Debug, Deserialize)]
struct OcsEnvelope<T> {
    ocs: OcsBody<T>,
}

#[derive(Debug, Deserialize)]
struct OcsBody<T> {
    meta: OcsMeta,
    data: T,
}

#[derive(Debug, Deserialize)]
struct OcsMeta {
    #[serde(default)]
    status: String,
    #[serde(default)]
    statuscode: i64,
}

fn ocs_ok(meta: &OcsMeta) -> bool {
    meta.status == "ok" || matches!(meta.statuscode, 200 | 201)
}

impl ChatProvider for TalkHttpChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        let path = "/ocs/v2.php/apps/spreed/api/v4/room?format=json";
        match self.get_ocs::<OcsEnvelope<Vec<serde_json::Value>>>(path) {
            Ok(envelope) if ocs_ok(&envelope.ocs.meta) => SessionHealth::Connected,
            _ => SessionHealth::Offline,
        }
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        #[derive(Debug, Deserialize)]
        struct WireRoom {
            token: String,
            #[serde(default)]
            name: String,
            #[serde(rename = "type")]
            type_id: i64,
            #[serde(default, rename = "unreadMessages")]
            unread: i64,
            #[serde(default, rename = "unreadMention")]
            mention: bool,
            /// Without `@all`; servers before Talk 13 do not send it.
            #[serde(default, rename = "unreadMentionDirect")]
            direct_mention: Option<bool>,
            #[serde(default, rename = "lastMessage")]
            last_message: Option<WireLastMessage>,
        }
        #[derive(Debug, Deserialize)]
        struct WireLastMessage {
            #[serde(default)]
            message: String,
        }

        let path = "/ocs/v2.php/apps/spreed/api/v4/room?format=json";
        let envelope: OcsEnvelope<Vec<WireRoom>> = self.get_ocs(path)?;
        if !ocs_ok(&envelope.ocs.meta) {
            return Err(ProviderError::new(format!(
                "talk room list OCS status {}",
                envelope.ocs.meta.statuscode
            )));
        }
        let mut out = Vec::new();
        let mut mentioned = Vec::new();
        for room in envelope.ocs.data {
            if !keep_spreed_room_type(room.type_id) {
                continue;
            }
            let Some(kind) = map_spreed_conversation_kind(room.type_id) else {
                continue;
            };
            let title = if room.name.is_empty() {
                room.token.clone()
            } else {
                room.name
            };
            if room.direct_mention.unwrap_or(room.mention) {
                mentioned.push(room.token.clone());
            }
            let latest_line = room.last_message.map(|m| m.message).unwrap_or_default();
            out.push(ConversationSummary {
                id: room.token,
                account_id: self.account_id.clone(),
                context: self.context,
                kind,
                title,
                unread_count: room.unread.max(0) as u32,
                latest_line,
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
        }
        if let Ok(mut kept) = self.mentioned.lock() {
            *kept = mentioned;
        }
        Ok(filter_inbox_conversations(&out))
    }

    fn mentioned_rows(&self) -> Vec<String> {
        self.mentioned
            .lock()
            .map(|rows| rows.clone())
            .unwrap_or_default()
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        #[derive(Debug, Deserialize)]
        struct WireMsg {
            id: i64,
            #[serde(default)]
            message: String,
            #[serde(default, rename = "actorType")]
            actor_type: String,
            #[serde(default, rename = "actorId")]
            actor_id: String,
            #[serde(default, rename = "actorDisplayName")]
            actor_name: String,
            #[serde(default)]
            timestamp: Option<i64>,
        }

        let path = format!(
            "/ocs/v2.php/apps/spreed/api/v1/chat/{conversation_id}\
             ?format=json&lookIntoFuture=0&limit=50&setReadMarker=0"
        );
        let envelope: OcsEnvelope<Vec<WireMsg>> = self.get_ocs(&path)?;
        if !ocs_ok(&envelope.ocs.meta) {
            return Err(ProviderError::new(format!(
                "talk chat history OCS status {}",
                envelope.ocs.meta.statuscode
            )));
        }
        let signed_in = self.signed_in_user().ok();
        let mut lines: Vec<ChatLine> = envelope
            .ocs
            .data
            .into_iter()
            .map(|m| {
                let split = split_message_code_blocks(&m.message);
                let sender_id = Some(m.actor_id).filter(|id| !id.is_empty());
                let sender_name = Some(m.actor_name)
                    .filter(|name| !name.trim().is_empty())
                    .or_else(|| sender_id.clone());
                // Guests and bridged nicks are no accounts, even with the same id.
                let from_self =
                    m.actor_type == "users" && sender_id.is_some() && sender_id == signed_in;
                ChatLine {
                    root_id: None,
                    links: Vec::new(),
                    id: m.id.to_string(),
                    body: split.text,
                    parts: split.code_blocks,
                    edited: false,
                    edit_locked: false,
                    own_text: None,
                    delete_locked: false,
                    deleted: false,
                    from_self,
                    sender_id,
                    sender_name,
                    sent_epoch_secs: m.timestamp,
                }
            })
            .collect();
        lines.reverse();
        Ok(lines)
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        let path = format!("/ocs/v2.php/apps/spreed/api/v1/chat/{conversation_id}?format=json");
        let envelope: OcsEnvelope<serde_json::Value> =
            self.post_ocs(&path, Some(serde_json::json!({ "message": text })))?;
        if !ocs_ok(&envelope.ocs.meta) {
            return Err(ProviderError::new(format!(
                "talk send OCS status {}",
                envelope.ocs.meta.statuscode
            )));
        }
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        let path =
            format!("/ocs/v2.php/apps/spreed/api/v1/chat/{conversation_id}/read?format=json");
        let envelope: OcsEnvelope<Vec<serde_json::Value>> = self.post_ocs(&path, None)?;
        if !ocs_ok(&envelope.ocs.meta) {
            return Err(ProviderError::new(format!(
                "talk mark-read OCS status {}",
                envelope.ocs.meta.statuscode
            )));
        }
        Ok(())
    }
}
