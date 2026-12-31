//! Matrix chat adapter seam (ADR-0009): fake Hub provider + live `ChatProvider` over an
//! injectable session backend (CI) or `matrix-sdk` (production restore).

use matrix_sdk::authentication::matrix::MatrixSession;
use matrix_sdk::config::SyncSettings;
use matrix_sdk::room::MessagesOptions;
use matrix_sdk::ruma::api::client::receipt::create_receipt::v3::ReceiptType;
use matrix_sdk::ruma::events::receipt::ReceiptThread;
use matrix_sdk::ruma::events::room::message::RoomMessageEventContent;
use matrix_sdk::ruma::{OwnedDeviceId, OwnedRoomId, OwnedUserId};
use matrix_sdk::{Client, RoomState, SessionMeta, SessionTokens};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, SessionHealth, split_message_code_blocks,
};

/// Sync homeserver ops used by [`MatrixLiveChatProvider`] (CI fake vs `matrix-sdk`).
pub trait MatrixSessionBackend: Send {
    fn ping(&self) -> Result<(), ProviderError>;
    fn list_rooms(&self) -> Result<Vec<MatrixRoomSnapshot>, ProviderError>;
    fn latest_messages(&self, room_id: &str) -> Result<Vec<ChatLine>, ProviderError>;
    fn send_text(&mut self, room_id: &str, text: &str) -> Result<(), ProviderError>;
    fn mark_read(&mut self, room_id: &str) -> Result<(), ProviderError>;
}

/// Room row from a Matrix **Session** before Hub mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixRoomSnapshot {
    pub id: String,
    pub title: String,
    pub is_direct: bool,
    pub is_publicish: bool,
    pub unread_count: u32,
    /// The homeserver counts an unread highlight: a mention of the user.
    pub mentioned: bool,
    pub undecryptable: bool,
}

/// In-memory backend for CI (no homeserver).
#[derive(Debug, Default)]
pub struct FakeMatrixSessionBackend {
    pub ping_ok: bool,
    pub rooms: Vec<MatrixRoomSnapshot>,
    pub messages: HashMap<String, Vec<ChatLine>>,
    pub sent: Vec<(String, String)>,
    pub send_error: Option<ProviderError>,
}

impl MatrixSessionBackend for FakeMatrixSessionBackend {
    fn ping(&self) -> Result<(), ProviderError> {
        if self.ping_ok {
            Ok(())
        } else {
            Err(ProviderError::new("matrix ping failed"))
        }
    }

    fn list_rooms(&self) -> Result<Vec<MatrixRoomSnapshot>, ProviderError> {
        Ok(self.rooms.clone())
    }

    fn latest_messages(&self, room_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self.messages.get(room_id).cloned().unwrap_or_default())
    }

    fn send_text(&mut self, room_id: &str, text: &str) -> Result<(), ProviderError> {
        if let Some(err) = &self.send_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        self.sent.push((room_id.to_string(), text.to_string()));
        Ok(())
    }

    fn mark_read(&mut self, room_id: &str) -> Result<(), ProviderError> {
        if let Some(room) = self.rooms.iter_mut().find(|r| r.id == room_id) {
            room.unread_count = 0;
        }
        Ok(())
    }
}

/// Live Matrix `ChatProvider` (Spike E mapping) over a [`MatrixSessionBackend`].
pub struct MatrixLiveChatProvider {
    account_id: AccountId,
    context: ContextKind,
    backend: Box<dyn MatrixSessionBackend>,
    /// Rooms with a mention, from the last list.
    mentioned: Mutex<Vec<String>>,
}

impl MatrixLiveChatProvider {
    pub fn with_backend(
        account_id: AccountId,
        context: ContextKind,
        backend: Box<dyn MatrixSessionBackend>,
    ) -> Self {
        Self {
            account_id,
            context,
            backend,
            mentioned: Mutex::default(),
        }
    }

    /// Production path: lazy `matrix-sdk` restore from keyring + config (Spike E).
    pub fn from_restore(
        account_id: AccountId,
        context: ContextKind,
        session: MatrixRestoreSession,
    ) -> Self {
        Self::with_backend(
            account_id,
            context,
            Box::new(MatrixSdkBackend::new(session)),
        )
    }
}

/// Lazy `matrix-sdk` backend — first `ping`/`list` restores the **Session**.
pub struct MatrixSdkBackend {
    session: MatrixRestoreSession,
    runtime: tokio::runtime::Runtime,
    client: Mutex<Option<Client>>,
}

impl MatrixSdkBackend {
    pub fn new(session: MatrixRestoreSession) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("matrix tokio runtime");
        Self {
            session,
            runtime,
            client: Mutex::new(None),
        }
    }

    fn ensure_client(&self) -> Result<Client, ProviderError> {
        {
            let guard = self
                .client
                .lock()
                .map_err(|_| ProviderError::new("matrix client lock"))?;
            if let Some(client) = guard.as_ref() {
                return Ok(client.clone());
            }
        }
        let session = self.session.clone();
        let client = self.runtime.block_on(async move {
            let url = url::Url::parse(&session.homeserver_url)
                .map_err(|err| ProviderError::new(format!("matrix homeserver URL: {err}")))?;
            let client = Client::builder()
                .homeserver_url(url)
                .build()
                .await
                .map_err(|err| ProviderError::new(format!("matrix client: {err}")))?;
            let matrix_session = MatrixSession {
                meta: SessionMeta {
                    user_id: session
                        .user_id
                        .parse::<OwnedUserId>()
                        .map_err(|err| ProviderError::new(format!("matrix MXID: {err}")))?,
                    device_id: OwnedDeviceId::from(session.device_id.as_str()),
                },
                tokens: SessionTokens {
                    access_token: session.access_token,
                    refresh_token: None,
                },
            };
            client
                .restore_session(matrix_session)
                .await
                .map_err(|err| ProviderError::new(format!("matrix restore_session: {err}")))?;
            let settings = SyncSettings::default().timeout(Duration::from_secs(10));
            let _ = client.sync_once(settings).await;
            Ok::<Client, ProviderError>(client)
        })?;
        let mut guard = self
            .client
            .lock()
            .map_err(|_| ProviderError::new("matrix client lock"))?;
        *guard = Some(client.clone());
        Ok(client)
    }
}

impl MatrixSessionBackend for MatrixSdkBackend {
    fn ping(&self) -> Result<(), ProviderError> {
        let client = self.ensure_client()?;
        self.runtime.block_on(async move {
            client
                .whoami()
                .await
                .map(|_| ())
                .map_err(|err| ProviderError::new(format!("matrix whoami: {err}")))
        })
    }

    fn list_rooms(&self) -> Result<Vec<MatrixRoomSnapshot>, ProviderError> {
        let client = self.ensure_client()?;
        self.runtime.block_on(async move {
            let mut out = Vec::new();
            for room in client.joined_rooms() {
                if room.state() != RoomState::Joined {
                    continue;
                }
                let is_direct = room.is_direct().await.unwrap_or(false);
                let join_rule = format!("{:?}", room.join_rule());
                let is_publicish = join_rule.to_ascii_lowercase().contains("public");
                let title = room
                    .display_name()
                    .await
                    .map(|n| n.to_string())
                    .unwrap_or_else(|_| room.room_id().to_string());
                let unread = room.unread_notification_counts();
                out.push(MatrixRoomSnapshot {
                    id: room.room_id().to_string(),
                    title,
                    is_direct,
                    is_publicish,
                    unread_count: unread.notification_count as u32,
                    mentioned: unread.highlight_count > 0,
                    // Best-effort: encrypted rooms stay listed; message path signals fallback.
                    undecryptable: false,
                });
            }
            Ok(out)
        })
    }

    fn latest_messages(&self, room_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let client = self.ensure_client()?;
        let room_id = room_id.to_string();
        self.runtime.block_on(async move {
            let owned: OwnedRoomId = room_id
                .parse()
                .map_err(|err| ProviderError::new(format!("matrix room id: {err}")))?;
            let room = client
                .get_room(&owned)
                .ok_or_else(|| ProviderError::new("matrix room not joined"))?;
            let mut opts = MessagesOptions::backward();
            opts.limit = 50u32.into();
            let page = room
                .messages(opts)
                .await
                .map_err(|err| ProviderError::new(format!("matrix messages: {err}")))?;
            let mut lines = Vec::new();
            for ev in page.chunk.into_iter().rev() {
                use matrix_sdk::ruma::events::{
                    AnySyncMessageLikeEvent, AnySyncTimelineEvent, SyncMessageLikeEvent,
                };
                let Ok(AnySyncTimelineEvent::MessageLike(AnySyncMessageLikeEvent::RoomMessage(
                    SyncMessageLikeEvent::Original(msg),
                ))) = ev.raw().deserialize()
                else {
                    continue;
                };
                let body = match &msg.content.msgtype {
                    matrix_sdk::ruma::events::room::message::MessageType::Text(t) => t.body.clone(),
                    other => other.body().to_string(),
                };
                // From the members the sync stored: no request per message.
                let sender_name = room
                    .get_member_no_sync(&msg.sender)
                    .await
                    .ok()
                    .flatten()
                    .and_then(|member| member.display_name().map(str::to_string))
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| msg.sender.to_string());
                let line = ChatLine::plain(msg.event_id.to_string(), body)
                    .with_sender(Some(msg.sender.to_string()), Some(sender_name))
                    .with_from_self(client.user_id() == Some(&*msg.sender));
                lines.push(ChatLine {
                    sent_epoch_secs: Some(msg.origin_server_ts.as_secs().into()),
                    ..line
                });
            }
            if lines.is_empty() && room.encryption_state().is_encrypted() {
                return Err(ProviderError::new(MATRIX_ELEMENT_FALLBACK));
            }
            Ok(lines)
        })
    }

    fn send_text(&mut self, room_id: &str, text: &str) -> Result<(), ProviderError> {
        let client = self.ensure_client()?;
        let room_id = room_id.to_string();
        let text = text.to_string();
        self.runtime.block_on(async move {
            let owned: OwnedRoomId = room_id
                .parse()
                .map_err(|err| ProviderError::new(format!("matrix room id: {err}")))?;
            let room = client
                .get_room(&owned)
                .ok_or_else(|| ProviderError::new("matrix room not joined"))?;
            room.send(RoomMessageEventContent::text_plain(text))
                .await
                .map(|_| ())
                .map_err(|err| ProviderError::new(format!("matrix send: {err}")))
        })
    }

    fn mark_read(&mut self, room_id: &str) -> Result<(), ProviderError> {
        let client = self.ensure_client()?;
        let room_id = room_id.to_string();
        self.runtime.block_on(async move {
            let owned: OwnedRoomId = room_id
                .parse()
                .map_err(|err| ProviderError::new(format!("matrix room id: {err}")))?;
            let room = client
                .get_room(&owned)
                .ok_or_else(|| ProviderError::new("matrix room not joined"))?;
            if let Some(event_id) = room.latest_event().event_id() {
                room.send_single_receipt(ReceiptType::Read, ReceiptThread::Unthreaded, event_id)
                    .await
                    .map_err(|err| ProviderError::new(format!("matrix mark_read: {err}")))?;
            }
            Ok(())
        })
    }
}

impl ChatProvider for MatrixLiveChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        match self.backend.ping() {
            Ok(()) => SessionHealth::Connected,
            Err(_) => SessionHealth::Offline,
        }
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let rooms = self.backend.list_rooms()?;
        if let Ok(mut mentioned) = self.mentioned.lock() {
            let named = rooms.iter().filter(|room| room.mentioned);
            *mentioned = named.map(|room| room.id.clone()).collect();
        }
        let mut out = Vec::new();
        for room in rooms {
            if room.is_publicish && !room.is_direct {
                continue;
            }
            let kind = if room.is_direct {
                ConversationKind::Direct
            } else {
                ConversationKind::Group
            };
            out.push(ConversationSummary {
                id: room.id,
                account_id: self.account_id.clone(),
                context: self.context,
                kind,
                title: room.title,
                unread_count: room.unread_count,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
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
        let rooms = self.backend.list_rooms()?;
        if rooms
            .iter()
            .any(|r| r.id == conversation_id && r.undecryptable)
        {
            return Err(ProviderError::new(MATRIX_ELEMENT_FALLBACK));
        }
        Ok(self
            .backend
            .latest_messages(conversation_id)?
            .into_iter()
            .map(chat_line_with_code_blocks)
            .collect())
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        self.backend.send_text(conversation_id, text)
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.backend.mark_read(conversation_id)
    }
}

fn chat_line_with_code_blocks(line: ChatLine) -> ChatLine {
    let split = split_message_code_blocks(&line.body);
    let mut parts = line.parts;
    parts.extend(split.code_blocks);
    ChatLine {
        body: split.text,
        parts,
        ..line
    }
}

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
#[derive(Clone, PartialEq, Eq)]
pub struct MatrixRestoreSession {
    pub homeserver_url: String,
    pub user_id: String,
    pub device_id: String,
    pub access_token: String,
}

/// Leaves the secret out (audit B10).
impl std::fmt::Debug for MatrixRestoreSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MatrixRestoreSession")
            .field("homeserver_url", &self.homeserver_url)
            .field("user_id", &self.user_id)
            .field("device_id", &self.device_id)
            .finish_non_exhaustive()
    }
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
    // The access token goes only over https, or plain http to this machine (audit B4).
    if !xbabel_core::web_credentials::may_carry_credentials(homeserver_url) {
        return Err(xbabel_core::web_credentials::PLAIN_HTTP_REFUSED.into());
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
