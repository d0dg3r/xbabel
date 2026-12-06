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

/// Live Org directory seam used by [`TeamsOrgLibraryChat`] when connected to a live Session/transport.
pub trait OrgLiveDirectoryTransport: Send + Sync {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError>;

    fn open_directory_person(
        &self,
        runtime: &tokio::runtime::Handle,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError>;

    /// Presence of one direct counterpart. The id is the object id, not a mail address.
    fn lookup_participant_presence(
        &self,
        _runtime: &tokio::runtime::Handle,
        _participant_id: &str,
    ) -> Result<xbabel_core::PresenceStatus, ProviderError> {
        Err(ProviderError::unsupported("lookup_participant_presence"))
    }

    /// Fetch authenticated or public inline media bytes (image/GIF) for a message part.
    fn fetch_media_bytes(
        &self,
        _runtime: &tokio::runtime::Handle,
        _url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        Err(ProviderError::unsupported("fetch_media_bytes"))
    }
}

#[derive(Clone, Default)]
struct CarriedDirectorySearch {
    query: String,
    people: Vec<DirectoryPerson>,
}

impl CarriedDirectorySearch {
    fn apply(&mut self, query: &str, fresh: Vec<DirectoryPerson>) -> Vec<DirectoryPerson> {
        let kept = retain_directory_people(&self.query, &self.people, query, fresh);
        self.query = query.to_owned();
        self.people = kept.clone();
        kept
    }
}

/// A longer address keeps a **DirectoryPerson** already returned for its prefix when the new lookup is empty.
fn retain_directory_people(
    previous_query: &str,
    previous: &[DirectoryPerson],
    query: &str,
    mut fresh: Vec<DirectoryPerson>,
) -> Vec<DirectoryPerson> {
    let previous_query = previous_query.trim();
    let query = query.trim();
    if fresh.is_empty()
        && !previous_query.is_empty()
        && query.len() > previous_query.len()
        && query
            .to_lowercase()
            .starts_with(&previous_query.to_lowercase())
    {
        for person in previous {
            if fresh.iter().any(|existing| existing.id == person.id) {
                continue;
            }
            if directory_person_still_matches(person, query) {
                fresh.push(person.clone());
            }
        }
    }
    fresh
}

fn directory_person_still_matches(person: &DirectoryPerson, query: &str) -> bool {
    let query = query.to_lowercase();
    person
        .email
        .as_deref()
        .is_some_and(|email| email.to_lowercase().starts_with(&query))
}

/// Live Org directory transport backed by chatsvc `SubstrateSearch` and `ThreadMembers`.
pub struct OrgChatsvcDirectoryTransport<T> {
    transport: T,
    identity: SearchIdentity,
    my_user_id: String,
    region: String,
    carried: Mutex<CarriedDirectorySearch>,
}

impl<T> OrgChatsvcDirectoryTransport<T> {
    pub fn new(
        transport: T,
        identity: SearchIdentity,
        my_user_id: impl Into<String>,
        region: impl Into<String>,
    ) -> Self {
        Self {
            transport,
            identity,
            my_user_id: my_user_id.into(),
            region: region.into(),
            carried: Mutex::new(CarriedDirectorySearch::default()),
        }
    }
}

impl<T> OrgLiveDirectoryTransport for OrgChatsvcDirectoryTransport<T>
where
    T: CsaTransport + MessageTransport + Clone + Send + Sync + 'static,
{
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let transport = self.transport.clone();
        let identity = self.identity.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        let searched = query.clone();
        let fresh = run_on_runtime(runtime, move || async move {
            search_org_directory_people(transport, &account_id, identity, &searched).await
        })?;
        Ok(self
            .carried
            .lock()
            .expect("directory search")
            .apply(&query, fresh))
    }

    fn open_directory_person(
        &self,
        runtime: &tokio::runtime::Handle,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let transport = self.transport.clone();
        let person = person.clone();
        let my_user_id = self.my_user_id.clone();
        let region = self.region.clone();
        run_on_runtime(runtime, move || async move {
            open_org_directory_person(transport, &person, &my_user_id, &region).await
        })
    }
}

/// Live Org directory transport backed by a live `session::Session` (`SubstrateSearch` + `ThreadMembers`).
pub struct OrgSessionDirectoryTransport {
    session: session::Session,
    identity: SearchIdentity,
    carried: Mutex<CarriedDirectorySearch>,
}

impl OrgSessionDirectoryTransport {
    pub fn new(session: session::Session, identity: SearchIdentity) -> Self {
        Self {
            session,
            identity,
            carried: Mutex::new(CarriedDirectorySearch::default()),
        }
    }
}

impl OrgLiveDirectoryTransport for OrgSessionDirectoryTransport {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let session = self.session.clone();
        let identity = self.identity.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        let searched = query.clone();
        let fresh = run_on_runtime(runtime, move || async move {
            search_org_directory_people_for_session(&session, &account_id, identity, &searched)
                .await
        })?;
        Ok(self
            .carried
            .lock()
            .expect("directory search")
            .apply(&query, fresh))
    }

    fn open_directory_person(
        &self,
        runtime: &tokio::runtime::Handle,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let session = self.session.clone();
        let my_user_id = self.identity.user_id.clone();
        let person = person.clone();
        run_on_runtime(runtime, move || async move {
            open_org_directory_person_for_session(&session, &person, &my_user_id).await
        })
    }

    fn lookup_participant_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        participant_id: &str,
    ) -> Result<xbabel_core::PresenceStatus, ProviderError> {
        let session = self.session.clone();
        let participant_id = participant_id.to_owned();
        run_on_runtime(runtime, move || async move {
            let mut presence = crate::org_presence::TeamsOrgLibraryPresence::connected(
                AccountId("presence".into()),
                xbabel_core::PresenceStatus::Offline,
            );
            presence
                .lookup_open_direct(
                    chatsvc::cards::SessionCardTransport::new(&session),
                    &participant_id,
                )
                .await
        })
    }

    fn fetch_media_bytes(
        &self,
        runtime: &tokio::runtime::Handle,
        url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        let session = self.session.clone();
        let url = url.to_owned();
        run_on_runtime(runtime, move || async move {
            fetch_session_media_bytes(&session, session::App::Teams, &url).await
        })
    }
}

/// Fetch authenticated or public inline media bytes through the isolated Chromium session page
/// so cookies stay inside Chromium (ADR-0004). Capped at 8 MiB.
pub(crate) async fn fetch_session_media_bytes(
    session: &session::Session,
    app: session::App,
    url: &str,
) -> Result<Vec<u8>, ProviderError> {
    if !url.starts_with("https://") {
        return Err(ProviderError::new("Medien-URL muss HTTPS verwenden"));
    }
    const SCRIPT: &str = r#"
        const url = args.url;
        let resp = null;
        try {
          resp = await fetch(url, { credentials: 'include' });
        } catch (e) {
          resp = null;
        }
        if (!resp || !resp.ok) {
          try {
            const pub = await fetch(url, { credentials: 'omit' });
            if (pub && pub.ok) resp = pub;
          } catch (e) {}
        }
        if (!resp || !resp.ok) {
          return { status: resp ? resp.status : 0, b64: '' };
        }
        const buf = await resp.arrayBuffer();
        if (buf.byteLength === 0 || buf.byteLength > 8 * 1024 * 1024) {
          return { status: 413, b64: '' };
        }
        const bytes = new Uint8Array(buf);
        let binary = '';
        const chunk = 0x8000;
        for (let i = 0; i < bytes.length; i += chunk) {
          binary += String.fromCharCode.apply(null, bytes.subarray(i, i + chunk));
        }
        return { status: resp.status, b64: btoa(binary) };
    "#;
    let answer = session
        .run_page_script(app, SCRIPT, &json!({ "url": url }))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let status = answer
        .get("status")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let b64 = answer
        .get("b64")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !(200..300).contains(&status) || b64.is_empty() {
        return Err(ProviderError::new(format!(
            "Medienabruf fehlgeschlagen (HTTP {status})"
        )));
    }
    decode_base64(b64).ok_or_else(|| ProviderError::new("Ungültige Base64-Medienantwort"))
}

#[derive(Clone)]
struct OrgLiveDirectoryHandle {
    runtime: tokio::runtime::Handle,
    transport: Arc<dyn OrgLiveDirectoryTransport>,
}

impl std::fmt::Debug for OrgLiveDirectoryHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrgLiveDirectoryHandle")
            .finish_non_exhaustive()
    }
}

type OrgPageSend =
    dyn Fn(Request) -> Pin<Box<dyn Future<Output = chatsvc::Result<ApiResponse>>>> + Send + Sync;

/// Chatsvc transport kept for «Weitere laden…». The first page does not follow `backwardLink`.
#[derive(Clone)]
struct OrgPageTransport {
    send: Arc<OrgPageSend>,
}

impl std::fmt::Debug for OrgPageTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OrgPageTransport")
    }
}

impl MessageTransport for OrgPageTransport {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        (self.send)(request).await
    }
}

fn capture_page_transport<T>(transport: T) -> OrgPageTransport
where
    T: MessageTransport + Clone + Send + Sync + 'static,
{
    OrgPageTransport {
        send: Arc::new(move |request| {
            let transport = transport.clone();
            Box::pin(async move { transport.send(request).await })
        }),
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct ConversationListFlags {
    pinned: bool,
    muted: bool,
    hidden: bool,
}

struct OrgFirstPage {
    summaries: Vec<ConversationSummary>,
    next_url: Option<String>,
    activity: Vec<(String, i64)>,
    list_flags: HashMap<String, ConversationListFlags>,
}

#[derive(Debug)]
struct OrgPagingState {
    next_url: Option<String>,
    pages_loaded: u32,
    conversations: Vec<ConversationSummary>,
    /// Older pages already walked. The newest page stays in `conversations`.
    older: Vec<ConversationSummary>,
    activity: HashMap<String, i64>,
    list_flags: HashMap<String, ConversationListFlags>,
}

#[derive(Debug)]
struct OrgBackgroundInbox {
    running: AtomicBool,
    result: Mutex<Option<Result<Vec<ConversationSummary>, String>>>,
}

#[derive(Debug, Default)]
struct OrgBackgroundPresence {
    result: Mutex<Vec<FinishedDirectPresence>>,
    inflight: Mutex<HashSet<String>>,
}

type FetchedMediaEntry = (String, Result<Vec<u8>, String>);

#[derive(Debug, Default)]
struct OrgBackgroundMedia {
    result: Mutex<Vec<FetchedMediaEntry>>,
    started: Mutex<HashSet<String>>,
}

#[derive(Debug)]
struct FinishedDirectPresence {
    participant_id: String,
    presence: xbabel_core::PresenceStatus,
}

#[derive(Debug)]
struct FinishedDirectorySearch {
    query: String,
    people: Result<Vec<DirectoryPerson>, String>,
}

#[derive(Debug)]
struct OrgBackgroundDirectory {
    running: AtomicBool,
    generation: AtomicU64,
    result: Mutex<Option<FinishedDirectorySearch>>,
}

impl Default for OrgBackgroundDirectory {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            result: Mutex::new(None),
        }
    }
}

impl Default for OrgBackgroundInbox {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            result: Mutex::new(None),
        }
    }
}

#[derive(Clone, Debug)]
struct OrgPaging {
    transport: OrgPageTransport,
    runtime: tokio::runtime::Handle,
    region: String,
    state: Arc<Mutex<OrgPagingState>>,
}

pub(crate) fn run_on_runtime<Make, F, T>(handle: &tokio::runtime::Handle, make_future: Make) -> T
where
    Make: FnOnce() -> F + Send + 'static,
    F: Future<Output = T>,
    T: Send + 'static,
{
    if tokio::runtime::Handle::try_current().is_ok() {
        let handle = handle.clone();
        std::thread::spawn(move || handle.block_on(make_future()))
            .join()
            .expect("live teams worker thread panicked")
    } else {
        handle.block_on(make_future())
    }
}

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
    pub fn with_older_page(mut self, conversation_id: impl Into<String>, lines: Vec<ChatLine>) -> Self {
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
    /// Does not follow `_metadata.backwardLink`; that link is for `list_conversation_page`.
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
        let mut conversations =
            summaries_from_conversations(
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
    let mut summaries =
        summaries_from_conversations(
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
    state.pages_loaded = 1;
    state.next_url = next_url;
    state.conversations = summaries.clone();
    state.older.clear();
    state.activity.extend(activity);
    state.list_flags = list_flags;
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
        let next = {
            let state = paging.state.lock().expect("Org-Paging");
            if state.next_url.is_none() {
                return Ok(Vec::new());
            }
            state.pages_loaded + 1
        };
        self.list_conversation_page(next)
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

    fn begin_background_inbox_refresh(&self) -> bool {
        let Some(paging) = &self.paging else {
            return false;
        };
        if self
            .background_inbox
            .running
            .swap(true, Ordering::AcqRel)
        {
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
                transport,
                region,
                account_id,
                my_user_id,
            ));
            let stored = loaded.map(|page| store_org_first_page(&paging, page));
            *background.result.lock().expect("Org-Inbox") =
                Some(stored.map_err(|err| err.message));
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

    fn has_conversation_page(&self, page: u32) -> bool {
        let Some(paging) = &self.paging else {
            return false;
        };
        let state = paging.state.lock().expect("Org-Paging");
        page >= 1
            && state.pages_loaded > 0
            && (page <= state.pages_loaded
                || (page == state.pages_loaded + 1 && state.next_url.is_some()))
    }

    fn list_conversation_page(&self, page: u32) -> Result<Vec<ConversationSummary>, ProviderError> {
        if page == 1 {
            return self.refresh_first_page();
        }
        if !self.has_conversation_page(page) {
            return Err(ProviderError::new("keine weitere Org-Conversation-Seite"));
        }
        let paging = self
            .paging
            .as_ref()
            .ok_or_else(|| ProviderError::new("keine weitere Org-Conversation-Seite"))?;
        let url = {
            let state = paging.state.lock().expect("Org-Paging");
            if page != state.pages_loaded + 1 {
                return Err(ProviderError::new("keine weitere Org-Conversation-Seite"));
            }
            state
                .next_url
                .clone()
                .ok_or_else(|| ProviderError::new("keine weitere Org-Conversation-Seite"))?
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let account_id = self.account_id.clone();
        let my_user_id = self.my_user_id.clone();
        let (summaries, next_url, activity) =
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
                Ok((summaries, page.next_url, activity))
            })?;
        let mut state = paging.state.lock().expect("Org-Paging");
        state.pages_loaded = page;
        state.next_url = next_url;
        state.older.extend(summaries.iter().cloned());
        state.activity.extend(activity);
        Ok(summaries)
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
                send_org_text(
                    transport,
                    &posted_id,
                    &posted_text,
                    &display_name,
                    &region,
                )
                .await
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
                add_org_reaction(
                    transport,
                    &conversation_id,
                    &message_id,
                    &reaction,
                    &region,
                )
                .await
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

/// Opening an Org **DirectoryPerson** creates a 1:1 **Conversation** with a **Participant** using a live `session::Session`.
pub async fn open_org_directory_person_for_session(
    session: &session::Session,
    person: &DirectoryPerson,
    my_user_id: &str,
) -> Result<(ConversationSummary, Participant), ProviderError> {
    let members = ThreadMembers::new(session);
    let conversation_id = members
        .create_one_to_one(&[my_user_id.to_owned(), person.id.clone()])
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(direct_org_conversation(conversation_id, person))
}

/// Resolve the live Org user & tenant identity (`SearchIdentity`, display name) over Graph.
/// A tenant that does not grant Graph `User.Read` to the Teams web app falls back to the
/// Teams middle-tier tenant list, which carries the same user and tenant ids.
pub async fn resolve_org_search_identity(
    session: &session::Session,
) -> Result<(SearchIdentity, String), ProviderError> {
    let scope = session::Scope::graph("User.Read");
    let me = match session
        .request(
            session::Method::Get,
            "https://graph.microsoft.com/v1.0/me?$select=id,displayName",
            &scope,
            None,
        )
        .await
    {
        Ok(me) => me,
        Err(graph_err) => {
            return teams_tenant_identity(session)
                .await
                .map_err(|_| ProviderError::new(graph_err.to_string()));
        }
    };
    let user_id = me
        .body
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| ProviderError::new("Org /me antwortet ohne Benutzer-ID"))?
        .to_owned();
    let display_name = me
        .body
        .get("displayName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let tenant_id = if let Some(tenant) = session.tenant() {
        tenant.to_owned()
    } else {
        let org = session
            .request(
                session::Method::Get,
                "https://graph.microsoft.com/v1.0/organization?$select=id",
                &scope,
                None,
            )
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        org.body
            .pointer("/value/0/id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| ProviderError::new("Org /organization antwortet ohne Tenant-ID"))?
            .to_owned()
    };
    Ok((SearchIdentity { user_id, tenant_id }, display_name))
}

async fn teams_tenant_identity(
    session: &session::Session,
) -> Result<(SearchIdentity, String), ProviderError> {
    let tenants = session
        .request(
            session::Method::Get,
            "https://teams.cloud.microsoft/api/mt/emea/beta/users/tenants",
            &session::token_plane::TokenPlane::work_spaces_scope(),
            None,
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let home = tenants
        .body
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| match session.tenant() {
            Some(tenant) => row["tenantId"]
                .as_str()
                .is_some_and(|id| id.eq_ignore_ascii_case(tenant)),
            None => true,
        })
        .ok_or_else(|| ProviderError::new("Teams-Tenant-Liste ohne passenden Tenant"))?;
    let field = |name: &str| {
        home[name]
            .as_str()
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| ProviderError::new(format!("Teams-Tenant-Liste ohne {name}")))
    };
    Ok((
        SearchIdentity {
            user_id: field("userId")?,
            tenant_id: field("tenantId")?,
        },
        String::new(),
    ))
}

/// Search Org people via live `SubstrateSearch` on a `session::Session` and map hits to **DirectoryPerson**.
pub async fn search_org_directory_people_for_session(
    session: &session::Session,
    account_id: &AccountId,
    identity: SearchIdentity,
    query: &str,
) -> Result<Vec<DirectoryPerson>, ProviderError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let search = SubstrateSearch::new(session, identity);
    let search_session = SearchSession::new();
    let _ = search.init(&search_session).await;
    let suggestions = search
        .suggestions(&search_session, &suggestion_text(query))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let mut people = people_matching_typed_address(
        directory_people_from_suggestions(suggestions, account_id, query),
        query,
    );
    append_external_directory_people(&mut people, UserProfiles::new(session), account_id, query)
        .await;
    Ok(people)
}

fn direct_org_conversation(
    conversation_id: String,
    person: &DirectoryPerson,
) -> (ConversationSummary, Participant) {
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
}

fn directory_people_from_suggestions(
    suggestions: chatsvc::Suggestions,
    account_id: &AccountId,
    query: &str,
) -> Vec<DirectoryPerson> {
    suggestions
        .people
        .into_iter()
        .filter_map(|person| {
            let id = person.user_id.or(person.mri)?;
            let id = if let Some(rest) = id.strip_prefix("8:orgid:") {
                rest.rsplit(':').next().unwrap_or(rest).to_owned()
            } else if id.starts_with("8:live:") {
                id
            } else {
                id.rsplit(':').next().unwrap_or(&id).to_owned()
            };
            if id.is_empty() {
                return None;
            }
            let email = email_matching_query(&person.email_addresses, person.user_principal_name.as_deref(), query);
            if query_has_domain(query) && email.is_none() {
                return None;
            }
            Some(DirectoryPerson {
                id,
                account_id: account_id.clone(),
                display_name: person.display_name,
                email,
            })
        })
        .collect()
}

fn email_matching_query(
    email_addresses: &[String],
    user_principal_name: Option<&str>,
    query: &str,
) -> Option<String> {
    let mut addresses: Vec<String> = email_addresses.to_vec();
    if let Some(upn) = user_principal_name.filter(|upn| !upn.is_empty())
        && !addresses
            .iter()
            .any(|address| address.eq_ignore_ascii_case(upn))
    {
        addresses.push(upn.to_owned());
    }
    if query_has_domain(query) {
        let needle = query.to_lowercase();
        addresses
            .into_iter()
            .find(|address| address.to_lowercase().starts_with(&needle))
    } else {
        addresses.into_iter().next()
    }
}

fn query_has_domain(query: &str) -> bool {
    matches!(
        query.split_once('@'),
        Some((local, domain)) if !local.is_empty() && !domain.is_empty()
    )
}

/// Opening an Org **DirectoryPerson** creates a 1:1 **Conversation** with a **Participant**.
pub async fn open_org_directory_person<T: MessageTransport>(
    transport: T,
    person: &DirectoryPerson,
    my_user_id: &str,
    region: &str,
) -> Result<(ConversationSummary, Participant), ProviderError> {
    let members = ThreadMembers::with_transport(transport, region);
    let conversation_id = members
        .create_one_to_one(&[my_user_id.to_owned(), person.id.clone()])
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(direct_org_conversation(conversation_id, person))
}

/// Search Org people via Substrate suggestions and map hits to **DirectoryPerson**.
pub async fn search_org_directory_people<T: CsaTransport + Clone>(
    transport: T,
    account_id: &AccountId,
    identity: SearchIdentity,
    query: &str,
) -> Result<Vec<DirectoryPerson>, ProviderError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let search = SubstrateSearch::with_transport(
        transport.clone(),
        identity,
        "https://substrate.office.com",
    );
    let search_session = SearchSession::new();
    let suggestions = search
        .suggestions(&search_session, &suggestion_text(query))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let mut people = people_matching_typed_address(
        directory_people_from_suggestions(suggestions, account_id, query),
        query,
    );
    append_external_directory_people(
        &mut people,
        UserProfiles::with_transport(transport, chatsvc::pins::DEFAULT_REGION),
        account_id,
        query,
    )
    .await;
    Ok(people)
}

fn suggestion_text(query: &str) -> String {
    match query.split_once('@') {
        Some((local, domain)) if !local.is_empty() && !domain.is_empty() => format!("{local}@"),
        _ => query.to_owned(),
    }
}

fn people_matching_typed_address(
    people: Vec<DirectoryPerson>,
    query: &str,
) -> Vec<DirectoryPerson> {
    let Some((local, domain)) = query.split_once('@') else {
        return people;
    };
    if local.is_empty() || domain.is_empty() {
        return people;
    }
    let query = query.to_lowercase();
    people
        .into_iter()
        .filter(|person| {
            person
                .email
                .as_deref()
                .is_some_and(|email| email.to_lowercase().starts_with(&query))
        })
        .collect()
}

fn query_is_external_email(query: &str) -> bool {
    let Some((_, domain)) = query.split_once('@') else {
        return false;
    };
    let Some((_, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    tld.len() >= 2 && !domain.starts_with('.') && !domain.ends_with('.')
}

async fn append_external_directory_people<T: CsaTransport>(
    people: &mut Vec<DirectoryPerson>,
    profiles: UserProfiles<T>,
    account_id: &AccountId,
    query: &str,
) {
    if !query_is_external_email(query) {
        return;
    }
    let Ok(found) = profiles.search_external(query).await else {
        return;
    };
    for profile in found {
        if profile.user_id.is_empty() || people.iter().any(|person| person.id == profile.user_id) {
            continue;
        }
        let email = profile.email.or(profile.user_principal_name);
        let display_name = profile
            .display_name
            .filter(|name| !name.is_empty())
            .or_else(|| email.clone())
            .unwrap_or_else(|| profile.user_id.clone());
        people.push(DirectoryPerson {
            id: profile.user_id,
            account_id: account_id.clone(),
            display_name,
            email,
        });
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
        "",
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

const LATEST_PAGE_SIZE: usize = 50;

/// Load the newest Org message page and return Hub lines oldest-first.
pub async fn latest_org_messages<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    region: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    latest_org_messages_for(transport, conversation_id, region, "").await
}

async fn latest_org_messages_for<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    region: &str,
    my_user_id: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .messages(conversation_id, None, LATEST_PAGE_SIZE)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(chat_lines_from_messages(&page.messages, my_user_id))
}

/// Fetch one Org message by id and convert it into a `ChatLine`.
pub async fn fetch_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    region: &str,
) -> Result<Option<ChatLine>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let message = listing
        .message(conversation_id, message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(chat_line_from_message(&message, ""))
}

/// Fetch one Org message by id using a live `session::Session`.
pub async fn fetch_org_message_for_session(
    session: &session::Session,
    conversation_id: &str,
    message_id: &str,
) -> Result<Option<ChatLine>, ProviderError> {
    let listing = ChatListing::new(session);
    let message = listing
        .message(conversation_id, message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(chat_line_from_message(&message, ""))
}

fn chat_lines_from_messages(messages: &[Value], my_user_id: &str) -> Vec<ChatLine> {
    messages
        .iter()
        .rev()
        .filter_map(|message| chat_line_from_message(message, my_user_id))
        .collect()
}

pub(crate) fn chat_line_from_message(message: &Value, my_user_id: &str) -> Option<ChatLine> {
    let message_type = message
        .get("messagetype")
        .and_then(Value::as_str)
        .unwrap_or("");
    if message_type.starts_with("ThreadActivity/") || message_type.starts_with("Control/") {
        return None;
    }
    let id = message.get("id").and_then(|value| {
        value.as_str().map(str::to_owned).or_else(|| {
            value
                .as_i64()
                .map(|n| n.to_string())
                .or_else(|| value.as_u64().map(|n| n.to_string()))
        })
    })?;
    let raw = message.get("content").and_then(Value::as_str).unwrap_or("");
    if message_type == "Event/Call" {
        return Some(ChatLine {
            id,
            body: summarize_call_event_xml(raw),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: message_from_self(message, my_user_id),
        });
    }
    if message_type.starts_with("Event/") {
        return None;
    }
    let trimmed = raw.trim_start();
    if trimmed.starts_with("<addmember")
        || trimmed.starts_with("<deletemember")
        || trimmed.starts_with("<topicupdate")
        || trimmed.starts_with("<roleupdate")
    {
        return None;
    }
    let split = split_message_code_blocks(raw);
    let mut parts = file_parts(message);
    let swift_cards = swift_card_parts(raw);
    let has_swift_card = !swift_cards.is_empty();
    parts.extend(card_parts(message));
    parts.extend(swift_cards);
    parts.extend(reaction_parts(message));
    parts.extend(gif_parts(raw));
    parts.extend(image_parts(raw));
    parts.extend(split.code_blocks);
    let edited = property_timestamp_set(message, "edittime");
    let deleted = property_timestamp_set(message, "deletetime");
    let body = if has_swift_card && raw.contains("cards.unsupported") {
        String::new()
    } else {
        plain_chat_body(&split.text)
    };
    Some(ChatLine {
        id,
        body,
        parts,
        edited,
        deleted,
        from_self: message_from_self(message, my_user_id),
    })
}

fn summarize_call_event_xml(raw: &str) -> String {
    let is_ended = raw.contains("<ended") || raw.contains("callEnded");
    let is_meeting = raw.contains("<meetingDetails");
    let kind = if is_meeting { "Besprechung" } else { "Anruf" };
    if !is_ended {
        return format!("{kind} gestartet");
    }
    let max_secs = xml_tag_values(raw, "duration")
        .into_iter()
        .filter_map(|v| v.trim().parse::<u64>().ok())
        .max();
    match max_secs {
        Some(secs) if secs >= 3600 => {
            let h = secs / 3600;
            let m = (secs % 3600) / 60;
            format!("{kind} beendet ({h} Std. {m} Min.)")
        }
        Some(secs) if secs >= 60 => {
            let m = secs / 60;
            let s = secs % 60;
            if s > 0 {
                format!("{kind} beendet ({m} Min. {s} Sek.)")
            } else {
                format!("{kind} beendet ({m} Min.)")
            }
        }
        Some(secs) if secs > 0 => format!("{kind} beendet ({secs} Sek.)"),
        _ => format!("{kind} beendet"),
    }
}

fn xml_tag_values<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(&close) else {
            break;
        };
        out.push(&after[..end]);
        rest = &after[end + close.len()..];
    }
    out
}

fn plain_chat_body(text: &str) -> String {
    if text.contains('<') {
        let with_emojis = inline_emoji_img_alts(text);
        chatsvc::strip_html(&with_emojis)
    } else {
        text.to_owned()
    }
}

fn inline_emoji_img_alts(html: &str) -> String {
    const EMOJI_MARKER: &str = "http://schema.skype.com/Emoji";
    if !html.contains(EMOJI_MARKER) {
        return html.to_owned();
    }
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find("<img") {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let Some(end) = after.find('>') else {
            out.push_str(after);
            rest = "";
            break;
        };
        let tag = &after[..=end];
        rest = &after[end + 1..];
        if tag.contains(EMOJI_MARKER) {
            if let Some(alt) = html_attr(tag, "alt") {
                out.push_str(&alt);
            }
        } else {
            out.push_str(tag);
        }
    }
    out.push_str(rest);
    out
}

fn message_from_self(message: &Value, my_user_id: &str) -> bool {
    let Some(from) = message.get("from").and_then(Value::as_str) else {
        return false;
    };
    is_signed_in_mri(from, my_user_id)
        || from
            .rsplit('/')
            .next()
            .is_some_and(|tail| is_signed_in_mri(tail, my_user_id))
}

fn property_timestamp_set(message: &Value, name: &str) -> bool {
    message
        .pointer(&format!("/properties/{name}"))
        .map(|value| match value {
            Value::String(text) => !text.is_empty() && text != "0" && text != "null",
            Value::Number(n) => n.as_i64().unwrap_or(0) > 0,
            _ => false,
        })
        .unwrap_or(false)
}

fn property_json_array(message: &Value, name: &str) -> Vec<Value> {
    match message.pointer(&format!("/properties/{name}")) {
        Some(Value::Array(items)) => items.clone(),
        Some(Value::String(text)) => serde_json::from_str::<Vec<Value>>(text).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn file_parts(message: &Value) -> Vec<MessagePart> {
    let files = property_json_array(message, "files");
    files
        .iter()
        .filter_map(|file| {
            let name = file
                .get("fileName")
                .or_else(|| file.get("title"))
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())?
                .to_string();
            let url = file
                .pointer("/fileInfo/fileUrl")
                .and_then(Value::as_str)
                .or_else(|| file.get("objectUrl").and_then(Value::as_str))
                .filter(|url| !url.is_empty())?
                .to_string();
            Some(MessagePart::File { name, url })
        })
        .collect()
}

fn card_parts(message: &Value) -> Vec<MessagePart> {
    let cards = property_json_array(message, "cards");
    cards
        .iter()
        .filter_map(|card| {
            let card_id = card
                .get("cardClientId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let content_json = match &card["content"] {
                Value::String(text) => text.clone(),
                Value::Null => return None,
                other => other.to_string(),
            };
            Some(MessagePart::AdaptiveCard {
                card_id,
                content_json,
            })
        })
        .collect()
}

fn swift_card_parts(raw: &str) -> Vec<MessagePart> {
    let Some(at) = raw.find("<Swift") else {
        return Vec::new();
    };
    let after = &raw[at..];
    let Some(end) = after.find('>') else {
        return Vec::new();
    };
    let tag = &after[..=end];
    let Some(b64) = html_attr(tag, "b64") else {
        return Vec::new();
    };
    let Some(bytes) = decode_base64(&b64) else {
        return Vec::new();
    };
    let Ok(payload) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    let attachments = payload
        .get("attachments")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    attachments
        .iter()
        .enumerate()
        .filter_map(|(idx, att)| {
            let content = att.get("content")?;
            if content.is_null() {
                return None;
            }
            let card_id = att
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("swift-{idx}"));
            let content_json = match content {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            Some(MessagePart::AdaptiveCard {
                card_id,
                content_json,
            })
        })
        .collect()
}

pub(crate) fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    }
    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let mut out = Vec::with_capacity(cleaned.len() * 3 / 4);
    let mut i = 0;
    while i < cleaned.len() {
        let a = val(*cleaned.get(i)?)?;
        let b = val(*cleaned.get(i + 1)?)?;
        out.push((a << 2) | (b >> 4));
        if let Some(&c_byte) = cleaned.get(i + 2)
            && c_byte != b'='
        {
            let c = val(c_byte)?;
            out.push((b << 4) | (c >> 2));
            if let Some(&d_byte) = cleaned.get(i + 3)
                && d_byte != b'='
            {
                let d = val(d_byte)?;
                out.push((c << 6) | d);
            }
        }
        i += 4;
    }
    Some(out)
}

fn reaction_parts(message: &Value) -> Vec<MessagePart> {
    chatsvc::parse_message_emotions(&json!({ "messages": [message] }))
        .into_iter()
        .flat_map(|entry| entry.reactions)
        .map(|reaction| MessagePart::Reaction {
            key: reaction.key,
            user_id: reaction.user_id,
        })
        .collect()
}

fn image_parts(body: &str) -> Vec<MessagePart> {
    const GIPHY_MARKER: &str = "itemtype=\"http://schema.skype.com/Giphy\"";
    const EMOJI_MARKER: &str = "http://schema.skype.com/Emoji";
    let mut parts = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find("<img") {
        let after = &rest[at..];
        let Some(end) = after.find('>') else {
            break;
        };
        let tag = &after[..=end];
        rest = &after[end + 1..];
        if tag.contains(GIPHY_MARKER) || tag.contains(EMOJI_MARKER) {
            continue;
        }
        let url = html_attr(tag, "src").unwrap_or_default();
        if url.is_empty() {
            continue;
        }
        let alt = html_attr(tag, "alt").unwrap_or_default();
        parts.push(MessagePart::Image { url, alt });
    }
    parts
}

fn gif_parts(body: &str) -> Vec<MessagePart> {
    const MARKER: &str = "itemtype=\"http://schema.skype.com/Giphy\"";
    let mut parts = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find("<img") {
        let after = &rest[at..];
        let Some(end) = after.find('>') else {
            break;
        };
        let tag = &after[..=end];
        rest = &after[end + 1..];
        if !tag.contains(MARKER) {
            continue;
        }
        let url = html_attr(tag, "src").unwrap_or_default();
        if url.is_empty() {
            continue;
        }
        let title = html_attr(tag, "alt").unwrap_or_default();
        parts.push(MessagePart::Gif { url, title });
    }
    parts
}

fn html_attr(tag: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

/// Graph profile photo for one user, returned as a data URL. Cached by the caller for seven days.
pub async fn fetch_org_profile_photo<T: MessageTransport>(
    transport: T,
    user_id: &str,
) -> Result<String, ProviderError> {
    let url = format!(
        "https://graph.microsoft.com/v1.0/users/{user_id}/photos/240x240/$value"
    );
    let answer = transport
        .send(Request::get(url))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Org-Profilbild HTTP {}",
            answer.status
        )));
    }
    let encoded = answer
        .body
        .get("contentBase64")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ProviderError::new("Org-Profilbild ohne Inhalt"))?;
    Ok(format!("data:image/jpeg;base64,{encoded}"))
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
    let html = format_outgoing_chat_html(text);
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

/// Post Org text that names one person. The mention list is the chatsvc JSON string.
pub async fn send_org_mention<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    mention_mri: &str,
    mention_name: &str,
    display_name: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let mentions = json!([{
        "@type": "http://schema.skype.com/Mention",
        "itemid": 0,
        "mri": mention_mri,
        "mentionType": "person",
        "displayName": mention_name,
    }])
    .to_string();
    let messages = Messages::with_transport(transport, region);
    messages
        .post_message(
            &ConversationRef::chat(conversation_id),
            &escape_plain_text(text),
            display_name,
            &json!({ "mentions": mentions }),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(())
}

/// Post an Org reply. The quote is a chatsvc `messageReference` attachment.
pub async fn send_org_reply<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    quoted_message_id: &str,
    quoted_preview: &str,
    display_name: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let quote = json!({
        "messageId": quoted_message_id,
        "messagePreview": quoted_preview,
    })
    .to_string();
    let html = format!(
        "{}<attachment id=\"{quoted_message_id}\"></attachment>",
        escape_plain_text(text)
    );
    let body = json!({
        "clientmessageid": "1",
        "content": html,
        "messagetype": "RichText/Html",
        "contenttype": "text",
        "imdisplayname": display_name,
        "amsreferences": [],
        "properties": {},
        "attachments": [{
            "id": quoted_message_id,
            "contentType": "messageReference",
            "content": quote,
        }],
    });
    let url = format!(
        "https://teams.cloud.microsoft/api/chatsvc/{region}/v1/users/ME/conversations/{}/messages",
        chatsvc_path_encode(conversation_id)
    );
    let answer = transport
        .send(Request::with_body(Method::Post, url, body))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Org-Antwort HTTP {}",
            answer.status
        )));
    }
    if answer.body.get("OriginalArrivalTime").is_none() {
        return Err(ProviderError::new(
            "Org-Antwort ohne OriginalArrivalTime",
        ));
    }
    Ok(())
}

fn chatsvc_path_encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

/// Edit own message text on an Org Conversation or Channel.
pub async fn edit_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    text: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    let html = escape_plain_text(text);
    messages
        .edit_message(&ConversationRef::chat(conversation_id), message_id, &html)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Soft-delete a message on an Org Conversation or Channel.
pub async fn soft_delete_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    messages
        .soft_delete_message(&ConversationRef::chat(conversation_id), message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Undo a soft-delete on an Org Conversation or Channel message.
pub async fn undo_delete_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    messages
        .undelete_message(&ConversationRef::chat(conversation_id), message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Publish or clear a typing signal on an Org Conversation or Channel.
pub async fn set_org_typing<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    active: bool,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    messages
        .send_typing(&ConversationRef::chat(conversation_id), active)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Read receipts for an Org Conversation or Channel via consumption horizons.
pub async fn org_read_receipts<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    region: &str,
) -> Result<Vec<ReadReceipt>, ProviderError> {
    let receipts = Receipts::with_transport(transport, region);
    let horizons = receipts
        .consumption_horizons(conversation_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(horizons
        .into_iter()
        .filter_map(|horizon| {
            let message_id = horizon.message_id?;
            Some(ReadReceipt {
                conversation_or_channel_id: conversation_id.to_string(),
                message_id,
                reader_id: strip_orgid_mri(&horizon.member_id),
            })
        })
        .collect())
}

fn strip_orgid_mri(member_id: &str) -> String {
    member_id
        .strip_prefix("8:orgid:")
        .unwrap_or(member_id)
        .to_string()
}

/// Add a reaction on an Org Conversation or Channel message.
pub async fn add_org_reaction<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    reaction: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let key = chatsvc::reaction_key(reaction)
        .ok_or_else(|| ProviderError::new(format!("unbekannte Reaktion: {reaction}")))?;
    let messages = Messages::with_transport(transport, region);
    messages
        .set_emotion(&ConversationRef::chat(conversation_id), message_id, &key)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Remove a reaction from an Org Conversation or Channel message.
pub async fn remove_org_reaction<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    reaction: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let keys = chatsvc::reaction_keys(reaction);
    if keys.is_empty() {
        return Err(ProviderError::new(format!(
            "unbekannte Reaktion: {reaction}"
        )));
    }
    let key_refs: Vec<&str> = keys.iter().map(String::as_str).collect();
    let messages = Messages::with_transport(transport, region);
    messages
        .unset_emotions(
            &ConversationRef::chat(conversation_id),
            message_id,
            &key_refs,
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Insert a GIF into an Org Conversation or Channel message.
pub async fn send_org_gif<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    gif_url: &str,
    title: &str,
    display_name: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let html = gif_html(gif_url, title);
    let messages = Messages::with_transport(transport, region);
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

fn gif_html(url: &str, title: &str) -> String {
    format!(
        "<img src=\"{}\" alt=\"{}\" itemtype=\"http://schema.skype.com/Giphy\">",
        escape_plain_text(url),
        escape_attr(title)
    )
}

fn escape_attr(text: &str) -> String {
    escape_plain_text(text).replace('"', "&quot;")
}

/// Run an Adaptive Card action on an Org Conversation or Channel message.
/// A bot failure becomes a visible `ProviderError`.
#[allow(clippy::too_many_arguments)]
pub async fn invoke_org_card_action<T: CardTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    bot_id: &str,
    app_id: &str,
    action_name: &str,
    action_value_json: &str,
    display_name: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let value: Value = serde_json::from_str(action_value_json)
        .map_err(|err| ProviderError::new(format!("Kartenaktion ungültig: {err}")))?;
    let actions = CardActions::with_transport(transport, region, region);
    let response = actions
        .invoke(InvokeRequest {
            bot_id: bot_id.to_string(),
            app_id: app_id.to_string(),
            name: action_name.to_string(),
            value,
            display_name: display_name.to_string(),
            server_message_id: message_id.to_string(),
            client_message_id: None,
            conversation_id: conversation_id.to_string(),
        })
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    match response {
        InvokeResponse::Failed {
            status_code,
            message,
        } => Err(ProviderError::new(format!(
            "Kartenaktion fehlgeschlagen ({status_code}): {message}"
        ))),
        _ => Ok(()),
    }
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
    let html = escape_plain_text(text);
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

pub(crate) fn format_outgoing_chat_html(text: &str) -> String {
    let split = split_message_code_blocks(text);
    if split.code_blocks.is_empty() {
        return escape_plain_text(text);
    }
    let mut out = String::new();
    let trimmed = split.text.trim();
    if !trimmed.is_empty() {
        out.push_str("<p>");
        out.push_str(&escape_plain_text(trimmed).replace('\n', "<br>"));
        out.push_str("</p>");
    }
    for block in split.code_blocks {
        if let MessagePart::CodeBlock { source, language } = block {
            if let Some(lang) = language
                .as_deref()
                .map(str::trim)
                .filter(|lang| !lang.is_empty() && lang.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            {
                out.push_str(&format!(
                    "<pre class=\"language-{lang}\"><code>{}</code></pre>",
                    escape_plain_text(&source)
                ));
            } else {
                out.push_str(&format!(
                    "<pre><code>{}</code></pre>",
                    escape_plain_text(&source)
                ));
            }
        }
    }
    out
}

fn escape_plain_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Create a **ScheduledMessage** on an Org **Conversation** or **Channel**.
/// Teams stores `send_at`; the Hub does not run a send clock.
pub async fn create_org_scheduled_message<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    conversation_or_channel_id: &str,
    text: &str,
    send_at_epoch_secs: i64,
    display_name: &str,
    region: &str,
) -> Result<ScheduledMessage, ProviderError> {
    let send_at = DateTime::<Utc>::from_timestamp(send_at_epoch_secs, 0)
        .ok_or_else(|| ProviderError::new("ungültige ScheduledMessage-Uhrzeit"))?;
    let html = escape_plain_text(text);
    let draft = ScheduledDrafts::with_transport(transport, region)
        .create(conversation_or_channel_id, &html, send_at, display_name)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(ScheduledMessage {
        id: draft.id,
        account_id: account_id.clone(),
        conversation_or_channel_id: conversation_or_channel_id.to_string(),
        body: text.to_string(),
        send_at_epoch_secs,
    })
}

/// Cancel a **ScheduledMessage** before Teams sends it.
pub async fn cancel_org_scheduled_message<T: MessageTransport>(
    transport: T,
    scheduled_message_id: &str,
    region: &str,
) -> Result<(), ProviderError> {
    ScheduledDrafts::with_transport(transport, region)
        .cancel(scheduled_message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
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

#[derive(Clone)]
struct SessionPageTransport {
    session: session::Session,
}

impl MessageTransport for SessionPageTransport {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        if request.url.contains("/api/mt/") {
            return CsaTransport::send(
                &chatsvc::pins::SessionTransport::with_scope(
                    &self.session,
                    Scope::new(SPACES, "user_impersonation"),
                ),
                request,
            )
            .await;
        }
        chatsvc::messages::SessionMessageTransport::new(&self.session)
            .send(request)
            .await
    }
}

struct AsCsa<T>(T);

impl<T: MessageTransport + Sync> CsaTransport for AsCsa<T> {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        MessageTransport::send(&self.0, request).await
    }
}

async fn enrich_missing_titles<T>(
    transport: T,
    region: &str,
    summaries: &mut [ConversationSummary],
    my_user_id: &str,
) -> Result<(), ProviderError>
where
    T: MessageTransport + Clone + Sync,
{
    let untitled: Vec<String> = summaries
        .iter()
        .filter(|summary| summary.title.trim().is_empty())
        .map(|summary| summary.id.clone())
        .collect();
    if untitled.is_empty() {
        return Ok(());
    }
    let listing = ChatListing::with_transport(transport.clone(), region);
    let mut profile_ids = Vec::new();
    let mut peers_by_chat = HashMap::new();
    for id in untitled {
        let thread = listing
            .thread(&id)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let peers = other_member_ids(&thread, my_user_id);
        for peer in &peers {
            if !profile_ids.contains(peer) {
                profile_ids.push(peer.clone());
            }
        }
        peers_by_chat.insert(id, peers);
    }
    if profile_ids.is_empty() {
        return Ok(());
    }
    let (org_ids, full_mris): (Vec<String>, Vec<String>) =
        profile_ids.into_iter().partition(|id| !id.contains(':'));
    let mut profiles = Vec::new();
    if !org_ids.is_empty() {
        let user_profiles = UserProfiles::with_transport(AsCsa(transport.clone()), region);
        let found = user_profiles
            .fetch(&org_ids)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let found_ids: HashSet<String> = found.iter().map(|p| p.user_id.clone()).collect();
        profiles.extend(found);
        let missing_org_ids: Vec<String> = org_ids
            .iter()
            .filter(|id| !found_ids.contains(*id))
            .cloned()
            .collect();
        if !missing_org_ids.is_empty() {
            match user_profiles.fetch_federated(&missing_org_ids).await {
                Ok(federated) => profiles.extend(federated),
                Err(_) if missing_org_ids.len() > 1 => {
                    for org_id in &missing_org_ids {
                        if let Ok(federated) = user_profiles
                            .fetch_federated(std::slice::from_ref(org_id))
                            .await
                        {
                            profiles.extend(federated);
                        }
                    }
                }
                Err(_) => {}
            }
        }
    }
    let mut live_mris = Vec::new();
    let mut bot_ids = Vec::new();
    for id in full_mris {
        if id.starts_with("8:live:") {
            live_mris.push(id);
        } else if let Some(bot_id) = id.strip_prefix("28:").filter(|s| !s.is_empty()) {
            bot_ids.push(bot_id.to_owned());
        }
    }
    if !live_mris.is_empty() {
        profiles.extend(fetch_profiles_by_mri(transport.clone(), region, &live_mris).await?);
    }
    let mut names: HashMap<String, String> = HashMap::new();
    let mut emails: HashMap<String, String> = HashMap::new();
    if !bot_ids.is_empty()
        && let Ok(bots) = chatsvc::BotProfiles::with_transport(AsCsa(transport), region)
            .fetch(&bot_ids)
            .await
    {
        for bot in bots {
            if !bot.display_name.trim().is_empty() {
                names.insert(format!("28:{}", bot.bot_id), bot.display_name);
            }
        }
    }
    for profile in profiles {
        if let Some(email) = profile.email.filter(|email| email.contains('@')) {
            emails.insert(profile.user_id.clone(), email);
        }
        if let Some(name) = profile
            .display_name
            .filter(|name| !name.trim().is_empty())
        {
            names.insert(profile.user_id, name);
        }
    }
    for summary in summaries.iter_mut() {
        let Some(peers) = peers_by_chat.get(&summary.id) else {
            continue;
        };
        if summary.kind == ConversationKind::Direct
            && let Some(peer) = peers.first()
        {
            if summary.direct_participant_id.is_none() {
                summary.direct_participant_id = Some(participant_presence_key(peer));
            }
            if summary.direct_participant_email.is_none() {
                summary.direct_participant_email = emails.get(peer).cloned();
            }
        }
        if !summary.title.trim().is_empty() {
            continue;
        }
        let title = peers
            .iter()
            .filter_map(|peer| names.get(peer))
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        if !title.is_empty() {
            summary.title = title;
        }
    }
    Ok(())
}

fn other_member_ids(thread: &Value, my_user_id: &str) -> Vec<String> {
    thread
        .get("members")
        .and_then(Value::as_array)
        .map(|members| {
            members
                .iter()
                .filter_map(|member| {
                    let mri = member
                        .get("id")
                        .and_then(Value::as_str)
                        .filter(|mri| !mri.is_empty())?;
                    if is_signed_in_mri(mri, my_user_id) {
                        return None;
                    }
                    Some(profile_key(mri))
                })
                .collect()
        })
        .unwrap_or_default()
}

async fn enrich_direct_emails<T>(
    transport: T,
    region: &str,
    rows: &[Value],
    summaries: &mut [ConversationSummary],
    my_user_id: &str,
) -> Result<(), ProviderError>
where
    T: MessageTransport + Clone + Sync,
{
    let mut org_ids = Vec::new();
    let mut live_mris = Vec::new();
    for row in rows {
        let Some(mri) = direct_peer_mri(row, my_user_id).or_else(|| {
            row.get("id")
                .and_then(Value::as_str)
                .and_then(|id| peer_id_from_roster(id, my_user_id))
        }) else {
            continue;
        };
        if mri.starts_with("8:live:") {
            if !live_mris.contains(&mri) {
                live_mris.push(mri);
            }
        } else {
            let id = object_id_from_mri(&mri);
            if !org_ids.contains(&id) {
                org_ids.push(id);
            }
        }
    }
    if org_ids.is_empty() && live_mris.is_empty() {
        return Ok(());
    }
    let mut profiles = Vec::new();
    if !org_ids.is_empty() {
        profiles.extend(
            UserProfiles::with_transport(AsCsa(transport.clone()), region)
                .fetch(&org_ids)
                .await
                .map_err(|err| ProviderError::new(err.to_string()))?,
        );
    }
    if !live_mris.is_empty() {
        profiles.extend(fetch_profiles_by_mri(transport, region, &live_mris).await?);
    }
    let mut emails: HashMap<String, String> = HashMap::new();
    let mut names: HashMap<String, String> = HashMap::new();
    for profile in profiles {
        if let Some(email) = profile.email.filter(|email| email.contains('@')) {
            emails.insert(profile.user_id.clone(), email);
        }
        if let Some(name) = profile
            .display_name
            .filter(|name| !name.trim().is_empty())
        {
            names.insert(profile.user_id, name);
        }
    }
    for summary in summaries.iter_mut() {
        if summary.kind != ConversationKind::Direct {
            continue;
        }
        let Some(row) = rows
            .iter()
            .find(|row| row["id"].as_str() == Some(summary.id.as_str()))
        else {
            continue;
        };
        let peer_mri = direct_peer_mri(row, my_user_id);
        let roster_id = peer_id_from_roster(&summary.id, my_user_id);
        summary.direct_participant_id = peer_mri
            .as_deref()
            .map(participant_presence_key)
            .or_else(|| roster_id.clone());
        let lookup_key = peer_mri
            .map(|mri| {
                if mri.starts_with("8:live:") {
                    mri
                } else {
                    object_id_from_mri(&mri)
                }
            })
            .or(roster_id);
        if let Some(key) = lookup_key {
            summary.direct_participant_email = emails.get(&key).cloned();
            if summary.title.trim().is_empty()
                && let Some(name) = names.get(&key)
            {
                summary.title = name.clone();
            }
        }
    }
    Ok(())
}

fn direct_peer_mri(row: &Value, my_user_id: &str) -> Option<String> {
    if conversation_kind(row) != Some(ConversationKind::Direct) {
        return None;
    }
    let members = row.get("members")?.as_array()?;
    members.iter().find_map(|member| {
        let mri = member
            .get("id")
            .and_then(Value::as_str)
            .or_else(|| member.get("mri").and_then(Value::as_str))
            .filter(|mri| !mri.is_empty())?;
        if is_signed_in_mri(mri, my_user_id) {
            return None;
        }
        Some(mri.to_owned())
    })
}

fn is_signed_in_mri(mri: &str, my_user_id: &str) -> bool {
    let mine = my_user_id.trim();
    !mine.is_empty() && (mri == mine || object_id_from_mri(mri) == object_id_from_mri(mine))
}

fn profile_key(mri: &str) -> String {
    mri.strip_prefix("8:orgid:")
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| mri.to_owned())
}

async fn fetch_profiles_by_mri<T: MessageTransport + Sync>(
    transport: T,
    region: &str,
    mris: &[String],
) -> Result<Vec<chatsvc::UserProfile>, ProviderError> {
    let url = format!(
        "https://teams.cloud.microsoft/api/mt/{region}/beta/users/fetchTflConsumers?edEnabled=true&includeDisabledAccounts=false"
    );
    let mut profiles = Vec::new();
    for chunk in mris.chunks(100) {
        let mut request = Request::with_body(Method::Post, url.clone(), json!(chunk));
        request.headers = vec![
            ("x-ms-client-type".to_owned(), "web".to_owned()),
            (
                "x-ms-client-version".to_owned(),
                "1415/26010100000".to_owned(),
            ),
            ("Accept".to_owned(), "application/json".to_owned()),
        ];
        let answer = transport
            .send(request)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        if answer.is_success() {
            let body = answer.body.get("resolvedUsers").unwrap_or(&answer.body);
            profiles.extend(chatsvc::user_profiles::parse_user_profiles(body));
        } else if chunk.len() > 1 {
            for mri in chunk {
                let mut single = Request::with_body(Method::Post, url.clone(), json!([mri]));
                single.headers = vec![
                    ("x-ms-client-type".to_owned(), "web".to_owned()),
                    (
                        "x-ms-client-version".to_owned(),
                        "1415/26010100000".to_owned(),
                    ),
                    ("Accept".to_owned(), "application/json".to_owned()),
                ];
                if let Ok(single_answer) = transport.send(single).await
                    && single_answer.is_success()
                {
                    let body = single_answer
                        .body
                        .get("resolvedUsers")
                        .unwrap_or(&single_answer.body);
                    profiles.extend(chatsvc::user_profiles::parse_user_profiles(body));
                }
            }
        }
    }
    Ok(profiles)
}

fn peer_id_from_roster(conversation_id: &str, my_user_id: &str) -> Option<String> {
    let roster = conversation_id
        .strip_prefix("19:")?
        .split('@')
        .next()?;
    let (left, right) = roster.split_once('_')?;
    if right.contains('_') {
        return None;
    }
    let mine = object_id_from_mri(my_user_id);
    let peer = if left == mine || left == my_user_id || left == "me" {
        right
    } else if right == mine || right == my_user_id || right == "me" {
        left
    } else {
        return None;
    };
    (!peer.is_empty() && peer != "me").then(|| peer.to_owned())
}

fn participant_presence_key(mri: &str) -> String {
    if mri.starts_with("8:live:") {
        mri.to_owned()
    } else {
        object_id_from_mri(mri)
    }
}

fn object_id_from_mri(mri: &str) -> String {
    mri.strip_prefix("8:orgid:")
        .or_else(|| mri.strip_prefix("8:live:"))
        .filter(|id| !id.is_empty())
        .unwrap_or(mri)
        .to_owned()
}

pub(crate) fn last_message_epochs(rows: &[Value]) -> impl Iterator<Item = (String, i64)> + '_ {
    rows.iter().filter_map(|row| {
        let id = row.get("id")?.as_str()?;
        let arrived = row
            .pointer("/lastMessage/originalarrivaltime")
            .or_else(|| row.pointer("/lastMessage/originalArrivalTime"))?
            .as_str()?;
        let arrived = DateTime::parse_from_rfc3339(arrived).ok()?;
        Some((id.to_owned(), arrived.timestamp()))
    })
}

fn list_flags_from_rows(rows: &[Value]) -> HashMap<String, ConversationListFlags> {
    rows.iter()
        .filter_map(|row| {
            let id = row["id"].as_str()?.to_owned();
            let pinned = row.pointer("/properties/favorite").and_then(Value::as_str) == Some("true");
            let muted = row.pointer("/properties/alerts").and_then(Value::as_str) == Some("off");
            let hidden = row.get("isHidden").and_then(Value::as_bool) == Some(true);
            Some((
                id,
                ConversationListFlags {
                    pinned,
                    muted,
                    hidden,
                },
            ))
        })
        .collect()
}

fn summaries_from_conversations(
    rows: &[Value],
    account_id: &AccountId,
    context: ContextKind,
    my_user_id: &str,
) -> Vec<ConversationSummary> {
    rows.iter()
        .filter_map(|row| summary_from_conversation(row, account_id, context, my_user_id))
        .collect()
}

fn summary_from_conversation(
    row: &Value,
    account_id: &AccountId,
    context: ContextKind,
    my_user_id: &str,
) -> Option<ConversationSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if !kind.is_stored() {
        return None;
    }
    let title = topic_title(row);
    let latest_line = latest_line(row);
    let unread_count = unread_count(row, my_user_id);
    Some(ConversationSummary {
        id,
        account_id: account_id.clone(),
        context,
        kind,
        title,
        unread_count,
        latest_line,
        latest_from_self: last_message_from_self(row, my_user_id),
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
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
        unread_count: unread_count(row, ""),
        latest_line: latest_line(row),
    })
}

fn last_message_from_self(row: &Value, my_user_id: &str) -> bool {
    if row["isLastMessageFromMe"].as_bool() == Some(true) {
        return true;
    }
    let from = row["lastMessage"]["from"].as_str().unwrap_or("");
    !my_user_id.is_empty()
        && (from == my_user_id || object_id_from_mri(from) == object_id_from_mri(my_user_id))
}

fn topic_title(row: &Value) -> String {
    if let Some(topic) = row["threadProperties"]["topic"]
        .as_str()
        .filter(|topic| !topic.trim().is_empty())
    {
        return topic.to_string();
    }
    // A Direct is named for the other Participant, never for whoever sent last.
    if conversation_kind(row) == Some(ConversationKind::Direct) {
        return String::new();
    }
    row["lastMessage"]["imdisplayname"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

fn latest_line(row: &Value) -> String {
    let message_type = row["lastMessage"]["messagetype"].as_str().unwrap_or("");
    if message_type.starts_with("ThreadActivity/") || message_type.starts_with("Control/") {
        return String::new();
    }
    plain_chat_body(row["lastMessage"]["content"].as_str().unwrap_or(""))
}

fn unread_count(row: &Value, my_user_id: &str) -> u32 {
    if let Some(count) = row["properties"]["alerts"]
        .as_str()
        .and_then(|raw| raw.parse().ok())
        .or_else(|| row["properties"]["alerts"].as_u64().map(|n| n as u32))
    {
        return count;
    }
    let props = &row["properties"];
    if props["consumptionhorizon"].is_string() || props["consumptionHorizonBookmark"].is_string() {
        let mine = object_id_from_mri(my_user_id);
        return u32::from(chatsvc::ReadHorizon::from_conversation(row).is_unread(&mine));
    }
    0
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
