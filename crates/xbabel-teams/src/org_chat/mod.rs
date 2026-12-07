//! Org Conversation / Channel list and thread via chatsvc (library path, no page bridge).

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chatsvc::cards::{CardActions, CardTransport, InvokeRequest, InvokeResponse};
use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use chatsvc::pins::CsaTransport;
use chatsvc::{
    ChatListing, Conversations, Receipts, ScheduledDrafts, SearchIdentity, SearchSession,
    SubstrateSearch, ThreadMembers, UserProfiles,
};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request, SPACES, Scope};
use xbabel_core::{
    AccountId, ChannelSummary, ChatLine, ChatProvider, ContextKind, ConversationKind,
    ConversationSummary, DirectoryPerson, MessagePart, Participant, ProviderError, ReadReceipt,
    ScheduledMessage, SessionHealth, TypingHint, split_message_code_blocks,
};

mod org_directory;
mod org_message;
mod org_message_io;

use org_directory::*;
use org_message::*;
use org_message_io::*;

pub use org_directory::{
    OrgLiveDirectoryTransport,
    OrgChatsvcDirectoryTransport,
    OrgSessionDirectoryTransport,
    open_org_directory_person_for_session,
    resolve_org_search_identity,
    search_org_directory_people_for_session,
};
pub(crate) use org_directory::{
    fetch_session_media_bytes,
    run_on_runtime,
};
pub use org_message::{
    open_org_directory_person,
    search_org_directory_people,
    list_org_conversations,
    list_org_channels,
    latest_org_messages,
    fetch_org_message,
    fetch_org_message_for_session,
    fetch_org_profile_photo,
};
pub use org_message_io::{
    send_org_text,
    send_org_mention,
    send_org_reply,
    edit_org_message,
    soft_delete_org_message,
    undo_delete_org_message,
    set_org_typing,
    org_read_receipts,
    add_org_reaction,
    remove_org_reaction,
    send_org_gif,
    invoke_org_card_action,
    send_org_channel_text,
    create_org_scheduled_message,
    cancel_org_scheduled_message,
    mark_org_read,
};
pub(crate) use org_message::{
    chat_line_from_message,
    decode_base64,
};
pub(crate) use org_message_io::{
    format_outgoing_chat_html,
    last_message_epochs,
};

/// Org ChatProvider backed by a chatsvc listing / thread snapshot (no Chromium).
#[derive(Debug, Clone)]
pub struct TeamsOrgLibraryChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Vec<ConversationSummary>,
    channels: Vec<ChannelSummary>,
    display_name: String,
    histories: HashMap<String, Vec<ChatLine>>,
    older_pages: HashMap<String, Vec<ChatLine>>,
    last_arrival_ms: HashMap<String, i64>,
    marked_read: Vec<String>,
    sent_texts: Vec<(String, String)>,
    scheduled_messages: Vec<ScheduledMessage>,
    history_error: Option<String>,
    send_error: Option<String>,
    mark_read_error: Option<String>,
    directory_hits: Vec<DirectoryPerson>,
    directory_search_error: Option<String>,
    my_user_id: String,
    profile_error: Option<String>,
    typing_hints: Vec<TypingHint>,
    read_receipts: Vec<ReadReceipt>,
    live_directory: Option<OrgLiveDirectoryHandle>,
    /// Present after a chatsvc list fetch. Sync without this cursor does not offer older pages.
    paging: Option<OrgPaging>,
    background_inbox: Arc<OrgBackgroundInbox>,
    background_directory: Arc<OrgBackgroundDirectory>,
    background_presence: Arc<OrgBackgroundPresence>,
    background_media: Arc<OrgBackgroundMedia>,
    canned_direct_presence: Arc<Mutex<HashMap<String, xbabel_core::PresenceStatus>>>,
    conversation_images: HashMap<String, (String, SystemTime)>,
    list_flags_override: HashMap<String, ConversationListFlags>,
}

impl TeamsOrgLibraryChat {
    /// Live attach placeholder: Offline until library listings are applied (no empty Connected stub).
    pub fn awaiting_listings(account_id: AccountId) -> Self {
        Self {
            health: SessionHealth::Offline,
            ..Self::connected(account_id, Vec::new())
        }
    }

    /// Connected Org ChatProvider holding already-mapped summaries (Hub refresh / tests).
    pub fn connected(account_id: AccountId, conversations: Vec<ConversationSummary>) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
            channels: Vec::new(),
            display_name: String::new(),
            histories: HashMap::new(),
            older_pages: HashMap::new(),
            last_arrival_ms: HashMap::new(),
            marked_read: Vec::new(),
            sent_texts: Vec::new(),
            scheduled_messages: Vec::new(),
            history_error: None,
            send_error: None,
            mark_read_error: None,
            directory_hits: Vec::new(),
            directory_search_error: None,
            my_user_id: "me".into(),
            profile_error: None,
            typing_hints: Vec::new(),
            read_receipts: Vec::new(),
            live_directory: None,
            paging: None,
            background_inbox: Arc::new(OrgBackgroundInbox::default()),
            background_directory: Arc::new(OrgBackgroundDirectory::default()),
            background_presence: Arc::new(OrgBackgroundPresence::default()),
            background_media: Arc::new(OrgBackgroundMedia::default()),
            canned_direct_presence: Arc::new(Mutex::new(HashMap::new())),
            conversation_images: HashMap::new(),
            list_flags_override: HashMap::new(),
        }
    }

    /// Pin, mute, and hide flags for a Hub list test when no live page is attached.
    pub fn with_list_flags(mut self, flags: Vec<(String, bool, bool, bool)>) -> Self {
        self.list_flags_override = flags
            .into_iter()
            .map(|(id, pinned, muted, hidden)| {
                (
                    id,
                    ConversationListFlags {
                        pinned,
                        muted,
                        hidden,
                    },
                )
            })
            .collect();
        self
    }

    /// Fetch a Graph profile photo and keep it as this Conversation's image for seven days.
    pub fn load_profile_photo(
        &mut self,
        conversation_id: &str,
        user_id: &str,
    ) -> Result<(), ProviderError> {
        const WEEK: Duration = Duration::from_secs(7 * 24 * 60 * 60);
        if let Some((_, seen)) = self.conversation_images.get(conversation_id)
            && seen.elapsed().unwrap_or(WEEK) < WEEK
        {
            return Ok(());
        }
        let Some(paging) = &self.paging else {
            return Err(ProviderError::new(
                "Org-Profilbild braucht eine Live-Verbindung",
            ));
        };
        let transport = paging.transport.clone();
        let user_id = user_id.to_owned();
        let image = run_on_runtime(&paging.runtime, move || async move {
            fetch_org_profile_photo(transport, &user_id).await
        })?;
        self.conversation_images
            .insert(conversation_id.to_owned(), (image, SystemTime::now()));
        Ok(())
    }

    fn list_flag(&self, conversation_id: &str) -> ConversationListFlags {
        if let Some(flags) = self.list_flags_override.get(conversation_id) {
            return *flags;
        }
        self.paging
            .as_ref()
            .and_then(|paging| {
                paging
                    .state
                    .lock()
                    .expect("Org-Paging")
                    .list_flags
                    .get(conversation_id)
                    .copied()
            })
            .unwrap_or_default()
    }

    /// Connected Org ChatProvider with Conversation and Channel summaries.
    pub fn connected_with_channels(
        account_id: AccountId,
        conversations: Vec<ConversationSummary>,
        channels: Vec<ChannelSummary>,
    ) -> Self {
        Self {
            channels,
            ..Self::connected(account_id, conversations)
        }
    }

    /// Seed one direct counterpart status for Hub tests (no network).
    pub fn with_canned_direct_presence(
        self,
        participant_id: impl Into<String>,
        status: xbabel_core::PresenceStatus,
    ) -> Self {
        self.canned_direct_presence
            .lock()
            .expect("canned presence")
            .insert(participant_id.into(), status);
        self
    }

    /// Attach a live Org directory transport (`SubstrateSearch` + `ThreadMembers::create_one_to_one`).
    pub fn with_live_directory(
        mut self,
        runtime: tokio::runtime::Handle,
        transport: Arc<dyn OrgLiveDirectoryTransport>,
    ) -> Self {
        self.live_directory = Some(OrgLiveDirectoryHandle { runtime, transport });
        self
    }

    /// Seed **DirectoryPerson** hits for Hub search tests (no transport).
    pub fn with_directory_hits(mut self, hits: Vec<DirectoryPerson>) -> Self {
        self.directory_hits = hits;
        self
    }

    /// Force directory search to fail while leaving Conversation lists alone.
    pub fn with_directory_search_error(mut self, message: impl Into<String>) -> Self {
        self.directory_search_error = Some(message.into());
        self
    }

    /// Local user id used when opening a **DirectoryPerson** into a 1:1 **Conversation**.
    pub fn with_my_user_id(mut self, my_user_id: impl Into<String>) -> Self {
        self.my_user_id = my_user_id.into();
        self
    }

    /// Display name used when posting plain text through chatsvc.
    pub fn with_display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = display_name.into();
        self
    }

    /// Seed the latest page for one Org Conversation or Channel (Hub / provider tests).
    pub fn with_conversation_messages(
        mut self,
        conversation_id: impl Into<String>,
        lines: Vec<ChatLine>,
        last_arrival_ms: i64,
    ) -> Self {
        let conversation_id = conversation_id.into();
        self.last_arrival_ms
            .insert(conversation_id.clone(), last_arrival_ms);
        self.histories.insert(conversation_id, lines);
        self
    }

    /// Force `latest_messages` to fail while leaving the Conversation cache alone.
    pub fn with_history_error(mut self, message: impl Into<String>) -> Self {
        self.history_error = Some(message.into());
        self
    }

    /// Force `send_text` to fail while leaving the Conversation cache alone.
    pub fn with_older_page(
        mut self,
        conversation_id: impl Into<String>,
        lines: Vec<ChatLine>,
    ) -> Self {
        self.older_pages.insert(conversation_id.into(), lines);
        self
    }

    pub fn with_send_error(mut self, message: impl Into<String>) -> Self {
        self.send_error = Some(message.into());
        self
    }

    /// Force `mark_read` to fail while leaving the Conversation cache alone.
    pub fn with_mark_read_error(mut self, message: impl Into<String>) -> Self {
        self.mark_read_error = Some(message.into());
        self
    }

    /// Record a typing hint on an open Org Conversation or Channel.
    pub fn apply_typing_hint(&mut self, hint: TypingHint) {
        self.typing_hints.retain(|row| {
            !(row.conversation_or_channel_id == hint.conversation_or_channel_id
                && row.participant_id == hint.participant_id)
        });
        self.typing_hints.push(hint);
    }

    /// Clear a typing hint for one participant on a Conversation or Channel.
    pub fn clear_typing_hint(&mut self, conversation_or_channel_id: &str, participant_id: &str) {
        self.typing_hints.retain(|row| {
            !(row.conversation_or_channel_id == conversation_or_channel_id
                && row.participant_id == participant_id)
        });
    }

    /// Append a live incoming `ChatLine` to a cached Conversation (deduped by message id).
    pub fn apply_live_message(&mut self, conversation_id: &str, line: ChatLine) {
        let lines = self
            .histories
            .entry(conversation_id.to_string())
            .or_default();
        if let Some(existing) = lines.iter_mut().find(|existing| existing.id == line.id) {
            *existing = line.clone();
        } else {
            lines.push(line.clone());
        }
        if !line.body.is_empty()
            && let Some(summary) = self
                .conversations
                .iter_mut()
                .find(|row| row.id == conversation_id)
        {
            summary.latest_line = line.body.clone();
        }
        if !line.body.is_empty()
            && let Some(paging) = &self.paging
        {
            let mut state = paging.state.lock().expect("Org-Paging");
            if let Some(summary) = state
                .conversations
                .iter_mut()
                .find(|row| row.id == conversation_id)
            {
                summary.latest_line = line.body;
            }
        }
    }

    /// Replace read receipts observed for Org threads (Hub / tests).
    pub fn with_read_receipts(mut self, receipts: Vec<ReadReceipt>) -> Self {
        self.read_receipts = receipts;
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

    /// **ScheduledMessage**s held for this Org Account (Teams owns the send clock).
    pub fn scheduled_messages(&self) -> &[ScheduledMessage] {
        &self.scheduled_messages
    }

    /// Remember a **ScheduledMessage** returned by chatsvc (Hub does not invent the clock).
    pub fn remember_scheduled_message(&mut self, message: ScheduledMessage) {
        self.scheduled_messages.retain(|row| row.id != message.id);
        self.scheduled_messages.push(message);
    }

    /// Load the first Org page through a `MessageTransport` (fake in tests).
    /// Does not follow `_metadata.backwardLink`; that link is for `load_more_conversations`.
    pub async fn fetch_with_transport<T>(
        transport: T,
        account_id: AccountId,
        region: &str,
        signed_in_mri: &str,
    ) -> Result<Self, ProviderError>
    where
        T: MessageTransport + Clone + Send + Sync + 'static,
    {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|_| ProviderError::new("Org-Paging braucht eine Tokio-Runtime"))?;
        let transport = capture_page_transport(transport);
        let listing = ChatListing::with_transport(transport.clone(), region);
        let page = listing
            .page(&listing.first_page_url(50))
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let mut conversations = summaries_from_conversations(
            &page.conversations,
            &account_id,
            ContextKind::Work,
            signed_in_mri,
        );
        let profile_error = enrich_direct_emails(
            transport.clone(),
            region,
            &page.conversations,
            &mut conversations,
            signed_in_mri,
        )
        .await
        .err()
        .map(|err| err.message);
        let title_error =
            enrich_missing_titles(transport.clone(), region, &mut conversations, signed_in_mri)
                .await
                .err()
                .map(|err| err.message);
        let channels = channel_summaries_from_conversations(&page.conversations, &account_id);
        let mut provider =
            Self::connected_with_channels(account_id, conversations.clone(), channels);
        provider.my_user_id = signed_in_mri.to_owned();
        provider.profile_error = profile_error.or(title_error);
        provider.paging = Some(OrgPaging {
            transport,
            runtime,
            region: region.to_owned(),
            state: Arc::new(Mutex::new(OrgPagingState {
                next_url: page.next_url,
                pages_loaded: 1,
                conversations: conversations.clone(),
                older: Vec::new(),
                activity: last_message_epochs(&page.conversations).collect(),
                list_flags: list_flags_from_rows(&page.conversations),
            })),
        });
        Ok(provider)
    }

    /// Live Org Session: same first-page fetch as [`Self::fetch_with_transport`], then directory search.
    /// The signed-in MRI is the directory [`SearchIdentity`], not the literal `me`.
    pub async fn attach_live_session(
        session: session::Session,
        account_id: AccountId,
        identity: SearchIdentity,
        display_name: impl Into<String>,
    ) -> Result<Self, ProviderError> {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|_| ProviderError::new("Org-Paging braucht eine Tokio-Runtime"))?;
        let signed_in_mri = identity.user_id.clone();
        let transport = SessionPageTransport {
            session: session.clone(),
        };
        let mut provider = Self::fetch_with_transport(
            transport,
            account_id,
            chatsvc::pins::DEFAULT_REGION,
            &signed_in_mri,
        )
        .await?;
        provider.display_name = display_name.into();
        provider.live_directory = Some(OrgLiveDirectoryHandle {
            runtime,
            transport: Arc::new(OrgSessionDirectoryTransport::new(session, identity)),
        });
        Ok(provider)
    }

    /// Replace the open Conversation history from a chatsvc message page (fake transport in tests).
    pub async fn load_conversation_with_transport<T: MessageTransport>(
        &mut self,
        transport: T,
        conversation_id: &str,
        region: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let lines =
            latest_org_messages_for(transport, conversation_id, region, &self.my_user_id).await?;
        let last_arrival_ms = lines
            .last()
            .and_then(|line| line.id.parse().ok())
            .unwrap_or(0);
        self.last_arrival_ms
            .insert(conversation_id.to_string(), last_arrival_ms);
        self.histories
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
        send_org_text(transport, conversation_id, text, &self.display_name, region).await?;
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

    /// Re-request the newest Org conversations and reset the older cursor. A failed fetch leaves the cache.
    pub fn refresh_newest_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.refresh_first_page()
    }

    /// Follow one `backwardLink` inside the adapter. The Hub does not pass a page number.
    fn follow_backward_link(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let paging = self.paging.as_ref().ok_or_else(|| {
            ProviderError::new("keine weitere Org-Conversation-Seite")
        })?;
        let (page, url) = {
            let state = paging.state.lock().expect("Org-Paging");
            let url = state.next_url.clone().ok_or_else(|| {
                ProviderError::new("keine weitere Org-Conversation-Seite")
            })?;
            (state.pages_loaded + 1, url)
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let account_id = self.account_id.clone();
        let my_user_id = self.my_user_id.clone();
        let (summaries, next_url, activity, list_flags) =
            run_on_runtime(&paging.runtime, move || async move {
                let page = ChatListing::with_transport(transport.clone(), &region)
                    .page(&url)
                    .await
                    .map_err(|err| ProviderError::new(err.to_string()))?;
                let mut summaries = summaries_from_conversations(
                    &page.conversations,
                    &account_id,
                    ContextKind::Work,
                    &my_user_id,
                );
                enrich_direct_emails(
                    transport.clone(),
                    &region,
                    &page.conversations,
                    &mut summaries,
                    &my_user_id,
                )
                .await?;
                enrich_missing_titles(transport, &region, &mut summaries, &my_user_id).await?;
                let activity: Vec<(String, i64)> =
                    last_message_epochs(&page.conversations).collect();
                let list_flags = list_flags_from_rows(&page.conversations);
                Ok((summaries, page.next_url, activity, list_flags))
            })?;
        let mut state = paging.state.lock().expect("Org-Paging");
        state.pages_loaded = page;
        state.next_url = next_url;
        state.older.extend(summaries.iter().cloned());
        state.activity.extend(activity);
        state.list_flags.extend(list_flags);
        Ok(summaries)
    }

    /// Re-request Org page 1 and reset the older-page cursor. A failed fetch leaves the cache.
    fn refresh_first_page(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let Some(paging) = &self.paging else {
            return Ok(self.conversations.clone());
        };
        let loaded = run_on_runtime(&paging.runtime, {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let account_id = self.account_id.clone();
            let my_user_id = self.my_user_id.clone();
            move || load_org_first_page(transport, region, account_id, my_user_id)
        })?;
        Ok(store_org_first_page(paging, loaded))
    }
}

async fn load_org_first_page(
    transport: OrgPageTransport,
    region: String,
    account_id: AccountId,
    my_user_id: String,
) -> Result<OrgFirstPage, ProviderError> {
    let listing = ChatListing::with_transport(transport.clone(), &region);
    let url = listing.first_page_url(50);
    let page = listing
        .page(&url)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let mut summaries = summaries_from_conversations(
        &page.conversations,
        &account_id,
        ContextKind::Work,
        &my_user_id,
    );
    enrich_direct_emails(
        transport.clone(),
        &region,
        &page.conversations,
        &mut summaries,
        &my_user_id,
    )
    .await?;
    enrich_missing_titles(transport, &region, &mut summaries, &my_user_id).await?;
    let activity: Vec<(String, i64)> = last_message_epochs(&page.conversations).collect();
    let list_flags = list_flags_from_rows(&page.conversations);
    Ok(OrgFirstPage {
        summaries,
        next_url: page.next_url,
        activity,
        list_flags,
    })
}

fn store_org_first_page(paging: &OrgPaging, loaded: OrgFirstPage) -> Vec<ConversationSummary> {
    let OrgFirstPage {
        summaries,
        next_url,
        activity,
        list_flags,
    } = loaded;
    let mut state = paging.state.lock().expect("Org-Paging");
    let vanished: Vec<String> = state
        .conversations
        .iter()
        .filter(|chat| !summaries.iter().any(|row| row.id == chat.id))
        .map(|chat| chat.id.clone())
        .collect();
    for id in vanished {
        state.list_flags.remove(&id);
    }
    state.list_flags.extend(list_flags);
    state.pages_loaded = 1;
    state.next_url = next_url;
    state.conversations = summaries.clone();
    state.older.clear();
    state.activity.extend(activity);
    summaries
}

impl ChatProvider for TeamsOrgLibraryChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn conversation_pinned(&self, conversation_id: &str) -> bool {
        self.list_flag(conversation_id).pinned
    }

    fn conversation_muted(&self, conversation_id: &str) -> bool {
        self.list_flag(conversation_id).muted
    }

    fn conversation_hidden(&self, conversation_id: &str) -> bool {
        self.list_flag(conversation_id).hidden
    }

    fn supplied_conversation_image(&self, conversation_id: &str) -> Option<String> {
        self.conversation_images
            .get(conversation_id)
            .map(|(image, _)| image.clone())
    }

    fn begin_media_fetch(&self, url: &str) -> bool {
        if !url.starts_with("https://") {
            return false;
        }
        let Some(live) = &self.live_directory else {
            return false;
        };
        {
            let mut started = self.background_media.started.lock().expect("Org-Media");
            if !started.insert(url.to_owned()) {
                return false;
            }
        }
        let transport = Arc::clone(&live.transport);
        let runtime = live.runtime.clone();
        let url = url.to_owned();
        let background = Arc::clone(&self.background_media);
        std::thread::spawn(move || {
            let fetched = transport
                .fetch_media_bytes(&runtime, &url)
                .map_err(|err| err.message);
            background
                .result
                .lock()
                .expect("Org-Media")
                .push((url, fetched));
        });
        true
    }

    fn take_fetched_media(&self) -> Vec<(String, Result<Vec<u8>, String>)> {
        std::mem::take(&mut *self.background_media.result.lock().expect("Org-Media"))
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        if let Some(paging) = &self.paging {
            return Ok(paging
                .state
                .lock()
                .expect("Org-Paging")
                .conversations
                .clone());
        }
        Ok(self.conversations.clone())
    }

    fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let Some(paging) = &self.paging else {
            return self.list_conversations();
        };
        let state = paging.state.lock().expect("Org-Paging");
        let mut listed = state.conversations.clone();
        listed.extend(state.older.iter().cloned());
        Ok(listed)
    }

    fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let Some(paging) = &self.paging else {
            return Ok(Vec::new());
        };
        if paging
            .state
            .lock()
            .expect("Org-Paging")
            .next_url
            .is_none()
        {
            return Ok(Vec::new());
        }
        self.follow_backward_link()
    }

    fn conversation_list_error(&self) -> Option<String> {
        self.profile_error.clone()
    }

    fn syncs_older_conversation_pages(&self) -> bool {
        true
    }

    fn has_older_conversations(&self) -> bool {
        let Some(paging) = &self.paging else {
            return false;
        };
        paging
            .state
            .lock()
            .expect("Org-Paging")
            .next_url
            .is_some()
    }

    fn has_conversation_list(&self) -> bool {
        self.paging.as_ref().is_some_and(|paging| {
            paging
                .state
                .lock()
                .expect("Org-Paging")
                .pages_loaded
                > 0
        })
    }

    fn begin_background_inbox_refresh(&self) -> bool {
        let Some(paging) = &self.paging else {
            return false;
        };
        if self.background_inbox.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let account_id = self.account_id.clone();
        let my_user_id = self.my_user_id.clone();
        let paging = paging.clone();
        let background = Arc::clone(&self.background_inbox);
        let runtime = paging.runtime.clone();
        std::thread::spawn(move || {
            let loaded = runtime.block_on(load_org_first_page(
                transport, region, account_id, my_user_id,
            ));
            let stored = loaded.map(|page| store_org_first_page(&paging, page));
            *background.result.lock().expect("Org-Inbox") = Some(stored.map_err(|err| err.message));
            background.running.store(false, Ordering::Release);
        });
        true
    }

    fn background_inbox_refresh_pending(&self) -> bool {
        self.background_inbox.running.load(Ordering::Acquire)
            || self
                .background_inbox
                .result
                .lock()
                .expect("Org-Inbox")
                .is_some()
    }

    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        self.background_inbox
            .result
            .lock()
            .expect("Org-Inbox")
            .take()
            .map(|result| result.map_err(ProviderError::new))
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.last_arrival_ms
            .get(conversation_id)
            .copied()
            .map(|arrival_ms| arrival_ms / 1000)
            .or_else(|| {
                let paging = self.paging.as_ref()?;
                let state = paging.state.lock().expect("Org-Paging");
                state.activity.get(conversation_id).copied()
            })
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if let Some(message) = &self.history_error {
            return Err(ProviderError::new(message.clone()));
        }
        if let Some(lines) = self.histories.get(conversation_id) {
            return Ok(lines.clone());
        }
        let Some(paging) = &self.paging else {
            return Err(ProviderError::new("Org-Conversation-Verlauf fehlt"));
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let my_user_id = self.my_user_id.clone();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(&paging.runtime, move || async move {
            latest_org_messages_for(transport, &conversation_id, &region, &my_user_id).await
        })
    }

    fn older_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if let Some(lines) = self.older_pages.get(conversation_id) {
            return Ok(lines.clone());
        }
        let Some(paging) = &self.paging else {
            return Err(ProviderError::unsupported("older_messages"));
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let my_user_id = self.my_user_id.clone();
        let before_ms = self.last_arrival_ms.get(conversation_id).copied();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(&paging.runtime, move || async move {
            let page = ChatListing::with_transport(transport, &region)
                .messages(&conversation_id, before_ms, 20)
                .await
                .map_err(|err| ProviderError::new(err.to_string()))?;
            Ok(chat_lines_from_messages(&page.messages, &my_user_id))
        })
    }

    fn open_stream(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let latest = self.latest_messages(conversation_id)?;
        let Some(older) = self.older_pages.get(conversation_id) else {
            return Ok(latest);
        };
        let mut lines = older.clone();
        lines.extend(latest);
        Ok(lines)
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.send_error {
            return Err(ProviderError::new(message.clone()));
        }
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let display_name = self.display_name.clone();
            let conversation_id = conversation_id.to_owned();
            let text = text.to_owned();
            let posted_id = conversation_id.clone();
            let posted_text = text.clone();
            run_on_runtime(&paging.runtime, move || async move {
                send_org_text(transport, &posted_id, &posted_text, &display_name, &region).await
            })?;
            self.sent_texts.push((conversation_id, text));
            return Ok(());
        }
        self.sent_texts
            .push((conversation_id.to_string(), text.to_string()));
        Ok(())
    }

    fn send_mention(
        &mut self,
        conversation_id: &str,
        text: &str,
        mention_mri: &str,
        mention_name: &str,
    ) -> Result<(), ProviderError> {
        let Some(paging) = &self.paging else {
            return Err(ProviderError::unsupported("send_mention"));
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let display_name = self.display_name.clone();
        let conversation_id = conversation_id.to_owned();
        let text = text.to_owned();
        let mention_mri = mention_mri.to_owned();
        let mention_name = mention_name.to_owned();
        run_on_runtime(&paging.runtime, move || async move {
            send_org_mention(
                transport,
                &conversation_id,
                &text,
                &mention_mri,
                &mention_name,
                &display_name,
                &region,
            )
            .await
        })
    }

    fn send_reply(
        &mut self,
        conversation_id: &str,
        text: &str,
        quoted_message_id: &str,
        quoted_preview: &str,
    ) -> Result<(), ProviderError> {
        let Some(paging) = &self.paging else {
            return Err(ProviderError::unsupported("send_reply"));
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let display_name = self.display_name.clone();
        let conversation_id = conversation_id.to_owned();
        let text = text.to_owned();
        let quoted_message_id = quoted_message_id.to_owned();
        let quoted_preview = quoted_preview.to_owned();
        run_on_runtime(&paging.runtime, move || async move {
            send_org_reply(
                transport,
                &conversation_id,
                &text,
                &quoted_message_id,
                &quoted_preview,
                &display_name,
                &region,
            )
            .await
        })
    }

    fn preview_link(&self, url: &str) -> Result<String, ProviderError> {
        let Some(paging) = &self.paging else {
            return Err(ProviderError::unsupported("preview_link"));
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let url = url.to_owned();
        run_on_runtime(&paging.runtime, move || async move {
            let info = Messages::with_transport(transport, &region)
                .link_info(&url)
                .await
                .map_err(|err| ProviderError::new(err.to_string()))?;
            info.title
                .filter(|title| !title.is_empty())
                .ok_or_else(|| ProviderError::new("Link-Vorschau ohne Titel"))
        })
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.mark_read_error {
            return Err(ProviderError::new(message.clone()));
        }
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let last_arrival_ms = self
                .last_arrival_ms
                .get(conversation_id)
                .copied()
                .unwrap_or(0);
            let posted_id = conversation_id.to_owned();
            run_on_runtime(&paging.runtime, move || async move {
                mark_org_read(transport, &posted_id, last_arrival_ms, &region).await
            })?;
        }
        if !self.marked_read.iter().any(|id| id == conversation_id) {
            self.marked_read.push(conversation_id.to_string());
        }
        Ok(())
    }

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Ok(self.channels.clone())
    }

    fn add_reaction(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let conversation_id = conversation_id.to_owned();
            let message_id = message_id.to_owned();
            let reaction = reaction.to_owned();
            run_on_runtime(&paging.runtime, move || async move {
                add_org_reaction(transport, &conversation_id, &message_id, &reaction, &region).await
            })?;
            return Ok(());
        }
        let Some(lines) = self.histories.get_mut(conversation_id) else {
            return Err(ProviderError::new(
                "Org-Reaktion braucht geladene Nachrichten; Hub nutzt add_org_reaction",
            ));
        };
        let Some(line) = lines.iter_mut().find(|line| line.id == message_id) else {
            return Err(ProviderError::new("Org-Nachricht für Reaktion fehlt"));
        };
        line.parts.push(MessagePart::Reaction {
            key: reaction.to_string(),
            user_id: Some(self.my_user_id.clone()),
        });
        Ok(())
    }

    fn remove_reaction(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        let Some(lines) = self.histories.get_mut(conversation_id) else {
            return Err(ProviderError::new(
                "Org-Reaktion braucht geladene Nachrichten; Hub nutzt remove_org_reaction",
            ));
        };
        let Some(line) = lines.iter_mut().find(|line| line.id == message_id) else {
            return Err(ProviderError::new("Org-Nachricht für Reaktion fehlt"));
        };
        line.parts.retain(|part| {
            !matches!(
                part,
                MessagePart::Reaction { key, user_id }
                    if key == reaction && user_id.as_deref() == Some(self.my_user_id.as_str())
            )
        });
        Ok(())
    }

    fn invoke_card_action(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        action_name: &str,
        _action_value_json: &str,
    ) -> Result<(), ProviderError> {
        let Some(lines) = self.histories.get(conversation_id) else {
            return Err(ProviderError::new(
                "Org-Kartenaktion braucht geladene Nachrichten; Hub nutzt invoke_org_card_action",
            ));
        };
        if !lines.iter().any(|line| line.id == message_id) {
            return Err(ProviderError::new("Org-Nachricht für Kartenaktion fehlt"));
        }
        if action_name.is_empty() {
            return Err(ProviderError::new("Org-Kartenaktion ohne Namen"));
        }
        // Sync path only validates the open history; live invoke goes through chatsvc.
        Ok(())
    }

    fn send_gif(
        &mut self,
        conversation_id: &str,
        gif_url: &str,
        title: &str,
    ) -> Result<(), ProviderError> {
        if !self.histories.contains_key(conversation_id)
            && !self
                .conversations
                .iter()
                .any(|row| row.id == conversation_id)
            && !self.channels.iter().any(|row| row.id == conversation_id)
        {
            return Err(ProviderError::new(
                "Org-GIF braucht offene Conversation/Channel; Hub nutzt send_org_gif",
            ));
        }
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let display_name = self.display_name.clone();
            let conversation_id = conversation_id.to_owned();
            let gif_url = gif_url.to_owned();
            let title = title.to_owned();
            run_on_runtime(&paging.runtime, move || async move {
                send_org_gif(
                    transport,
                    &conversation_id,
                    &gif_url,
                    &title,
                    &display_name,
                    &region,
                )
                .await
            })?;
        }
        let lines = self
            .histories
            .entry(conversation_id.to_string())
            .or_default();
        lines.push(ChatLine {
            id: format!("gif-{}", lines.len() + 1),
            body: title.to_string(),
            parts: vec![MessagePart::Gif {
                url: gif_url.to_string(),
                title: title.to_string(),
            }],
            edited: false,
            deleted: false,
            from_self: true,
        });
        Ok(())
    }

    fn search_directory_people(&self, query: &str) -> Result<Vec<DirectoryPerson>, ProviderError> {
        if let Some(message) = &self.directory_search_error {
            return Err(ProviderError::new(message.clone()));
        }
        if let Some(live) = &self.live_directory {
            return live
                .transport
                .search_directory_people(&live.runtime, &self.account_id, query);
        }
        Ok(self.directory_hits.clone())
    }

    fn begin_directory_search(&self, query: &str) -> bool {
        let Some(live) = &self.live_directory else {
            return false;
        };
        let generation = self
            .background_directory
            .generation
            .fetch_add(1, Ordering::AcqRel)
            + 1;
        self.background_directory
            .running
            .store(true, Ordering::Release);
        let transport = Arc::clone(&live.transport);
        let runtime = live.runtime.clone();
        let account_id = self.account_id.clone();
        let query = query.to_owned();
        let background = Arc::clone(&self.background_directory);
        std::thread::spawn(move || {
            let found = transport.search_directory_people(&runtime, &account_id, &query);
            let mut slot = background.result.lock().expect("Org-Directory");
            if background.generation.load(Ordering::Acquire) == generation {
                *slot = Some(FinishedDirectorySearch {
                    query,
                    people: found.map_err(|err| err.message),
                });
                background.running.store(false, Ordering::Release);
            }
        });
        true
    }

    fn directory_search_pending(&self) -> bool {
        self.background_directory.running.load(Ordering::Acquire)
            || self
                .background_directory
                .result
                .lock()
                .expect("Org-Directory")
                .is_some()
    }

    fn take_directory_search(
        &self,
    ) -> Option<(String, Result<Vec<DirectoryPerson>, ProviderError>)> {
        self.background_directory
            .result
            .lock()
            .expect("Org-Directory")
            .take()
            .map(|finished| (finished.query, finished.people.map_err(ProviderError::new)))
    }

    fn begin_direct_presence(&self, participant_id: &str) -> bool {
        if let Some(presence) = self
            .canned_direct_presence
            .lock()
            .expect("canned presence")
            .get(participant_id)
            .copied()
        {
            self.background_presence
                .result
                .lock()
                .expect("Org-Presence")
                .push(FinishedDirectPresence {
                    participant_id: participant_id.to_owned(),
                    presence,
                });
            return true;
        }
        let Some(live) = &self.live_directory else {
            return false;
        };
        {
            let mut inflight = self
                .background_presence
                .inflight
                .lock()
                .expect("Org-Presence");
            if !inflight.insert(participant_id.to_owned()) {
                return true;
            }
        }
        let transport = Arc::clone(&live.transport);
        let runtime = live.runtime.clone();
        let participant_id = participant_id.to_owned();
        let background = Arc::clone(&self.background_presence);
        std::thread::spawn(move || {
            let found = transport.lookup_participant_presence(&runtime, &participant_id);
            let mut inflight = background.inflight.lock().expect("Org-Presence");
            match found {
                Ok(presence) => {
                    inflight.remove(&participant_id);
                    background
                        .result
                        .lock()
                        .expect("Org-Presence")
                        .push(FinishedDirectPresence {
                            participant_id,
                            presence,
                        });
                }
                Err(_) => {
                    inflight.remove(&participant_id);
                }
            }
        });
        true
    }

    fn take_direct_presence(&self) -> Option<(String, xbabel_core::PresenceStatus)> {
        self.background_presence
            .result
            .lock()
            .expect("Org-Presence")
            .pop()
            .map(|finished| (finished.participant_id, finished.presence))
    }

    fn open_directory_person(
        &mut self,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let (conversation, participant) = if let Some(live) = &self.live_directory {
            live.transport
                .open_directory_person(&live.runtime, person)?
        } else {
            let mut pair = [self.my_user_id.as_str(), person.id.as_str()];
            pair.sort();
            let conversation_id = format!("19:{}_{}@unq.gbl.spaces", pair[0], pair[1]);
            let participant = Participant {
                id: person.id.clone(),
                display_name: person.display_name.clone(),
                email: person.email.clone(),
            };
            let conversation = ConversationSummary {
                id: conversation_id,
                account_id: person.account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: person.display_name.clone(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            };
            (conversation, participant)
        };
        if !self
            .conversations
            .iter()
            .any(|row| row.id == conversation.id)
        {
            self.conversations.push(conversation.clone());
        }
        if let Some(paging) = &self.paging {
            let mut state = paging.state.lock().expect("Org-Paging");
            if !state
                .conversations
                .iter()
                .any(|row| row.id == conversation.id)
            {
                state.conversations.push(conversation.clone());
            }
        }
        Ok((conversation, participant))
    }

    fn create_scheduled_message(
        &mut self,
        _conversation_or_channel_id: &str,
        _text: &str,
        _send_at_epoch_secs: i64,
    ) -> Result<ScheduledMessage, ProviderError> {
        Err(ProviderError::new(
            "ScheduledMessage create geht über chatsvc scheduled-draft; Hub erfindet keine Send-Uhr",
        ))
    }

    fn cancel_scheduled_message(
        &mut self,
        scheduled_message_id: &str,
    ) -> Result<(), ProviderError> {
        let before = self.scheduled_messages.len();
        self.scheduled_messages
            .retain(|row| row.id != scheduled_message_id);
        if self.scheduled_messages.len() == before {
            return Err(ProviderError::new("ScheduledMessage nicht gefunden"));
        }
        Ok(())
    }

    fn edit_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let conversation_id = conversation_id.to_owned();
            let message_id = message_id.to_owned();
            let text = text.to_owned();
            run_on_runtime(&paging.runtime, move || async move {
                edit_org_message(transport, &conversation_id, &message_id, &text, &region).await
            })?;
        }
        if let Some(lines) = self.histories.get_mut(conversation_id)
            && let Some(line) = lines.iter_mut().find(|line| line.id == message_id)
        {
            line.body = text.to_string();
            line.edited = true;
            line.deleted = false;
        }
        Ok(())
    }

    fn soft_delete_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let conversation_id = conversation_id.to_owned();
            let message_id = message_id.to_owned();
            run_on_runtime(&paging.runtime, move || async move {
                soft_delete_org_message(transport, &conversation_id, &message_id, &region).await
            })?;
        }
        if let Some(lines) = self.histories.get_mut(conversation_id)
            && let Some(line) = lines.iter_mut().find(|line| line.id == message_id)
        {
            line.deleted = true;
        }
        Ok(())
    }

    fn undo_delete_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        if let Some(lines) = self.histories.get_mut(conversation_id)
            && let Some(line) = lines.iter_mut().find(|line| line.id == message_id)
        {
            line.deleted = false;
        }
        Ok(())
    }

    fn set_typing(&mut self, conversation_id: &str, active: bool) -> Result<(), ProviderError> {
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let conversation_id = conversation_id.to_owned();
            run_on_runtime(&paging.runtime, move || async move {
                Messages::with_transport(transport, &region)
                    .send_typing(&ConversationRef::chat(&conversation_id), active)
                    .await
                    .map_err(|err| ProviderError::new(err.to_string()))
            })?;
        }
        let my_user_id = self.my_user_id.clone();
        if active {
            self.apply_typing_hint(TypingHint {
                conversation_or_channel_id: conversation_id.to_string(),
                participant_id: my_user_id,
                display_name: self.display_name.clone(),
            });
        } else {
            self.clear_typing_hint(conversation_id, &my_user_id);
        }
        Ok(())
    }

    fn typing_hints(&self, conversation_id: &str) -> Result<Vec<TypingHint>, ProviderError> {
        Ok(self
            .typing_hints
            .iter()
            .filter(|hint| hint.conversation_or_channel_id == conversation_id)
            .cloned()
            .collect())
    }

    fn read_receipts(&self, conversation_id: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        if let Some(paging) = &self.paging {
            let transport = paging.transport.clone();
            let region = paging.region.clone();
            let conversation_id = conversation_id.to_owned();
            return run_on_runtime(&paging.runtime, move || async move {
                org_read_receipts(transport, &conversation_id, &region).await
            });
        }
        Ok(self
            .read_receipts
            .iter()
            .filter(|receipt| receipt.conversation_or_channel_id == conversation_id)
            .cloned()
            .collect())
    }
}

