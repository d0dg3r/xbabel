//! Personal Conversation list / history / send via chatsvc page-fetch on `teams.live.com`.
//! Unresearched Personal surfaces fail openly through [`personal_not_researched`].

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use chatsvc::personal::{
    PersonalCookieTransport, PersonalOperation, PersonalProtocol, fetch_messages,
};
use serde_json::json;
use xbabel_core::{
    AccountId, ChannelSummary, ChatAction, ChatActionTicket, ChatLine, ChatProvider,
    ConversationSummary, DirectoryPerson, FinishedChatAction, MessageActionSupport, Participant,
    PresenceStatus, ProviderError, ReadReceipt, ScheduledMessage, SendAttempt, SessionHealth,
    TypingHint,
};

use crate::org_chat::{chat_line_from_message, run_on_runtime};
use crate::send_once::SendOnce;

mod actions;
mod changes;
mod directory;
mod gates;
mod history;
mod listing;
mod media;
mod personal_message;
mod presence;
mod profiles;
mod read;
mod voice;

pub use presence::TeamsPersonalLibraryPresence;
use presence::{PersonalPresenceBook, fetch_personal_presence};
use read::mark_personal_read;

pub use changes::PersonalMessageChange;
use changes::change_personal_message;
pub use directory::{open_personal_directory_person, search_personal_directory_people};
pub use gates::{
    personal_not_researched, personal_surface_not_researched, start_personal_realtime,
};
use listing::list_personal_conversation_listing;
pub(crate) use listing::own_personal_mri;
pub use listing::{PersonalConversationListing, list_personal_conversations};
pub(crate) use profiles::short_profile_name;

/// Live Personal `teams.live.com` page-fetch seam for [`TeamsPersonalLibraryChat`].
pub trait PersonalLivePageFetchTransport: Send + Sync {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError>;

    fn list_conversations(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        signed_in_mri: &str,
    ) -> Result<PersonalConversationListing, ProviderError>;

    fn latest_messages(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError>;

    fn send_text(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        text: &str,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError>;

    /// One consumer `getpresence` for `mris`, mapped per answered MRI.
    fn get_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        mris: &[String],
    ) -> Result<Vec<(String, Option<PresenceStatus>)>, ProviderError>;

    /// Force the own **Presence** of the signed-in **Account** (`forceavailability`).
    fn force_presence(
        &self,
        _runtime: &tokio::runtime::Handle,
        _kind: chatsvc::presence::ForcedKind,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("force_presence"))
    }

    /// Write the read horizon of a Personal **Conversation** (`consumptionhorizon`).
    fn mark_read(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        last_arrival_ms: i64,
    ) -> Result<(), ProviderError>;

    /// Edit, delete or react on one message.
    fn change_message(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        message_id: &str,
        change: PersonalMessageChange,
    ) -> Result<(), ProviderError>;

    fn fetch_media_bytes(
        &self,
        _runtime: &tokio::runtime::Handle,
        _url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        Err(ProviderError::unsupported("fetch_media_bytes"))
    }

    /// Puts a recording into the media store of the **Account**, readable by the members of the
    /// **Conversation**; answers its address.
    fn upload_voice(
        &self,
        _runtime: &tokio::runtime::Handle,
        _conversation_id: &str,
        _bytes: &[u8],
    ) -> Result<String, ProviderError> {
        Err(ProviderError::unsupported("send_voice"))
    }

    /// Posts the message for a recording that lies at `url`; answers the server message id.
    fn post_voice(
        &self,
        _runtime: &tokio::runtime::Handle,
        _conversation_id: &str,
        _url: &str,
        _seconds: u32,
        _display_name: &str,
        _attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        Err(ProviderError::unsupported("send_voice"))
    }

    /// **Avatar** bytes and content type of a consumer **Participant** (ADR-0032).
    fn fetch_participant_photo(
        &self,
        runtime: &tokio::runtime::Handle,
        mri: &str,
    ) -> Result<Option<(Vec<u8>, String)>, ProviderError>;
}

/// Live Personal page-fetch transport wrapping any `chatsvc::messages::MessageTransport`.
pub struct PersonalChatsvcPageFetchTransport<T> {
    transport: T,
}

impl<T> PersonalChatsvcPageFetchTransport<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }
}

impl<T> PersonalLivePageFetchTransport for PersonalChatsvcPageFetchTransport<T>
where
    T: MessageTransport + Clone + Send + Sync + 'static,
{
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let transport = self.transport.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        run_on_runtime(runtime, move || async move {
            search_personal_directory_people(transport, &account_id, &query).await
        })
    }

    fn list_conversations(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        signed_in_mri: &str,
    ) -> Result<PersonalConversationListing, ProviderError> {
        let transport = self.transport.clone();
        let account_id = account_id.clone();
        let signed_in_mri = signed_in_mri.to_owned();
        run_on_runtime(runtime, move || async move {
            list_personal_conversation_listing(transport, &account_id, &signed_in_mri).await
        })
    }

    fn latest_messages(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let transport = self.transport.clone();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(runtime, move || async move {
            latest_personal_messages(transport, &conversation_id).await
        })
    }

    fn send_text(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        text: &str,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        let transport = SendOnce::new(self.transport.clone(), attempt);
        let conversation_id = conversation_id.to_owned();
        let text = text.to_owned();
        let display_name = display_name.to_owned();
        run_on_runtime(runtime, move || async move {
            send_personal_text(transport, &conversation_id, &text, &display_name).await
        })
    }

    fn post_voice(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        url: &str,
        seconds: u32,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        let transport = SendOnce::new(self.transport.clone(), attempt);
        voice::post(
            runtime,
            move || transport,
            conversation_id,
            url,
            seconds,
            display_name,
        )
    }

    fn mark_read(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        last_arrival_ms: i64,
    ) -> Result<(), ProviderError> {
        let (transport, conversation_id) = (self.transport.clone(), conversation_id.to_owned());
        run_on_runtime(runtime, move || async move {
            mark_personal_read(transport, &conversation_id, last_arrival_ms).await
        })
    }

    fn change_message(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        message_id: &str,
        change: PersonalMessageChange,
    ) -> Result<(), ProviderError> {
        let source = self.transport.clone();
        let (conversation_id, message_id) = (conversation_id.to_owned(), message_id.to_owned());
        run_on_runtime(runtime, move || async move {
            change_personal_message(source, &conversation_id, &message_id, change).await
        })
    }

    fn get_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        mris: &[String],
    ) -> Result<Vec<(String, Option<PresenceStatus>)>, ProviderError> {
        let (transport, mris) = (self.transport.clone(), mris.to_vec());
        run_on_runtime(runtime, move || async move {
            fetch_personal_presence(&transport, &mris).await
        })
    }

    fn force_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        kind: chatsvc::presence::ForcedKind,
    ) -> Result<(), ProviderError> {
        let transport = self.transport.clone();
        run_on_runtime(runtime, move || presence::force_presence(transport, kind))
    }

    fn fetch_participant_photo(
        &self,
        runtime: &tokio::runtime::Handle,
        mri: &str,
    ) -> Result<Option<(Vec<u8>, String)>, ProviderError> {
        let (transport, mri) = (self.transport.clone(), mri.to_owned());
        run_on_runtime(runtime, move || async move {
            profiles::fetch_photo(&transport, &mri).await
        })
    }
}

/// Live Personal `teams.live.com` page-fetch transport backed by a live `session::Session`.
pub struct PersonalSessionPageFetchTransport {
    session: session::Session,
}

impl PersonalSessionPageFetchTransport {
    pub fn new(session: session::Session) -> Self {
        Self { session }
    }
}

impl PersonalLivePageFetchTransport for PersonalSessionPageFetchTransport {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let session = self.session.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        run_on_runtime(runtime, move || async move {
            search_personal_directory_people(
                PersonalCookieTransport::new(&session),
                &account_id,
                &query,
            )
            .await
        })
    }

    fn list_conversations(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        signed_in_mri: &str,
    ) -> Result<PersonalConversationListing, ProviderError> {
        let session = self.session.clone();
        let account_id = account_id.clone();
        let signed_in_mri = signed_in_mri.to_owned();
        run_on_runtime(runtime, move || async move {
            list_personal_conversation_listing(
                PersonalCookieTransport::new(&session),
                &account_id,
                &signed_in_mri,
            )
            .await
        })
    }

    fn latest_messages(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let session = self.session.clone();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(runtime, move || async move {
            latest_personal_messages(PersonalCookieTransport::new(&session), &conversation_id).await
        })
    }

    fn send_text(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        text: &str,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        let session = self.session.clone();
        let conversation_id = conversation_id.to_owned();
        let text = text.to_owned();
        let display_name = display_name.to_owned();
        run_on_runtime(runtime, move || async move {
            send_personal_text(
                SendOnce::new(PersonalCookieTransport::new(&session), attempt),
                &conversation_id,
                &text,
                &display_name,
            )
            .await
        })
    }

    fn upload_voice(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        bytes: &[u8],
    ) -> Result<String, ProviderError> {
        voice::upload(runtime, self.session.clone(), conversation_id, bytes)
    }

    fn post_voice(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        url: &str,
        seconds: u32,
        display_name: &str,
        attempt: SendAttempt,
    ) -> Result<String, ProviderError> {
        let transport = SendOnce::new(PersonalCookieTransport::new(&self.session), attempt);
        voice::post(
            runtime,
            move || transport,
            conversation_id,
            url,
            seconds,
            display_name,
        )
    }

    fn mark_read(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        last_arrival_ms: i64,
    ) -> Result<(), ProviderError> {
        let (session, conversation_id) = (self.session.clone(), conversation_id.to_owned());
        run_on_runtime(runtime, move || async move {
            let transport = PersonalCookieTransport::new(&session);
            mark_personal_read(transport, &conversation_id, last_arrival_ms).await
        })
    }

    fn change_message(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        message_id: &str,
        change: PersonalMessageChange,
    ) -> Result<(), ProviderError> {
        let source = self.session.clone();
        let (conversation_id, message_id) = (conversation_id.to_owned(), message_id.to_owned());
        run_on_runtime(runtime, move || async move {
            change_personal_message(
                PersonalCookieTransport::new(&source),
                &conversation_id,
                &message_id,
                change,
            )
            .await
        })
    }

    fn get_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        mris: &[String],
    ) -> Result<Vec<(String, Option<PresenceStatus>)>, ProviderError> {
        let (session, mris) = (self.session.clone(), mris.to_vec());
        run_on_runtime(runtime, move || async move {
            fetch_personal_presence(&PersonalCookieTransport::new(&session), &mris).await
        })
    }

    fn force_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        kind: chatsvc::presence::ForcedKind,
    ) -> Result<(), ProviderError> {
        let transport = PersonalCookieTransport::new(&self.session);
        run_on_runtime(runtime, move || presence::force_presence(transport, kind))
    }

    fn fetch_media_bytes(
        &self,
        runtime: &tokio::runtime::Handle,
        url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        let (session, url) = (self.session.clone(), url.to_owned());
        run_on_runtime(runtime, move || async move {
            media::fetch_media(&session, &url).await
        })
    }

    fn fetch_participant_photo(
        &self,
        runtime: &tokio::runtime::Handle,
        mri: &str,
    ) -> Result<Option<(Vec<u8>, String)>, ProviderError> {
        let (session, mri) = (self.session.clone(), mri.to_owned());
        run_on_runtime(runtime, move || async move {
            profiles::fetch_photo(&PersonalCookieTransport::new(&session), &mri).await
        })
    }
}

#[derive(Clone)]
struct PersonalLivePageFetchHandle {
    runtime: tokio::runtime::Handle,
    transport: Arc<dyn PersonalLivePageFetchTransport>,
}

impl std::fmt::Debug for PersonalLivePageFetchHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersonalLivePageFetchHandle")
            .finish_non_exhaustive()
    }
}

/// Fetch the latest Personal messages for one Conversation via page-fetch, oldest first.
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
    // chatsvc lists the newest message first; the Hub shows the oldest on top (as Org does).
    Ok(natives
        .iter()
        .rev()
        .filter_map(|message| chat_line_from_message(message, ""))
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
    let html = if text.contains("```") {
        crate::org_chat::format_outgoing_chat_html(text)
    } else {
        format!("<p>{}</p>", crate::org_chat::typed_lines_html(text))
    };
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

/// Personal ChatProvider holding CSA-mapped summaries (Hub cache / tests).
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Vec<ConversationSummary>,
    messages: Vec<(String, Vec<ChatLine>)>,
    directory_hits: Vec<DirectoryPerson>,
    directory_search_error: Option<String>,
    my_user_id: String,
    display_name: String,
    sent_texts: Vec<(String, String)>,
    live_page_fetch: Option<PersonalLivePageFetchHandle>,
    last_message_epochs: Arc<Mutex<HashMap<String, i64>>>,
    /// Arrival (message id, ms) of the newest loaded line per **Conversation**, for mark-read.
    last_arrival_ms: Arc<Mutex<HashMap<String, i64>>>,
    background_inbox: Arc<PersonalBackgroundInbox>,
    background_directory: Arc<PersonalBackgroundDirectory>,
    presence_book: Arc<PersonalPresenceBook>,
    background_media: Arc<PersonalBackgroundMedia>,
    finished_actions: Arc<actions::PersonalFinishedActions>,
    background_history: Arc<history::PersonalBackgroundHistory>,
}

#[derive(Debug)]
struct PersonalBackgroundInbox {
    running: AtomicBool,
    result: Mutex<Option<Result<Vec<ConversationSummary>, String>>>,
}

#[derive(Debug)]
struct FinishedPersonalDirectorySearch {
    query: String,
    people: Result<Vec<DirectoryPerson>, String>,
}

#[derive(Debug)]
struct PersonalBackgroundDirectory {
    running: AtomicBool,
    generation: AtomicU64,
    result: Mutex<Option<FinishedPersonalDirectorySearch>>,
}

impl Default for PersonalBackgroundDirectory {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            result: Mutex::new(None),
        }
    }
}

type FetchedMediaEntry = (String, Result<Vec<u8>, String>);

#[derive(Debug, Default)]
struct PersonalBackgroundMedia {
    result: Mutex<Vec<FetchedMediaEntry>>,
    started: Mutex<HashSet<String>>,
}

impl Default for PersonalBackgroundInbox {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            result: Mutex::new(None),
        }
    }
}

impl TeamsPersonalLibraryChat {
    /// Live attach placeholder: Offline until library listings are applied (no empty Connected stub).
    pub fn awaiting_listings(account_id: AccountId) -> Self {
        Self {
            health: SessionHealth::Offline,
            ..Self::connected(account_id, Vec::new())
        }
    }

    pub fn connected(account_id: AccountId, conversations: Vec<ConversationSummary>) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
            messages: Vec::new(),
            directory_hits: Vec::new(),
            directory_search_error: None,
            my_user_id: "me".into(),
            display_name: String::new(),
            sent_texts: Vec::new(),
            live_page_fetch: None,
            last_message_epochs: Arc::default(),
            last_arrival_ms: Arc::default(),
            background_inbox: Arc::new(PersonalBackgroundInbox::default()),
            background_directory: Arc::new(PersonalBackgroundDirectory::default()),
            presence_book: Arc::default(),
            background_media: Arc::new(PersonalBackgroundMedia::default()),
            finished_actions: Arc::default(),
            background_history: Arc::default(),
        }
    }

    /// Plain-text sends recorded by the Hub-facing ChatProvider (page-fetch is async).
    pub fn sent_texts(&self) -> &[(String, String)] {
        &self.sent_texts
    }

    pub async fn fetch_with_transport<T: MessageTransport>(
        transport: T,
        account_id: AccountId,
        signed_in_mri: &str,
    ) -> Result<Self, ProviderError> {
        let conversations =
            list_personal_conversations(transport, &account_id, signed_in_mri).await?;
        Ok(Self::connected(account_id, conversations).with_my_user_id(signed_in_mri))
    }

    /// Place a finished background listing for the next Hub apply. Shares the inbox slot across clones.
    pub fn stage_background_listing(&self, conversations: Vec<ConversationSummary>) {
        *self.background_inbox.result.lock().expect("Personal-Inbox") = Some(Ok(conversations));
    }

    pub fn with_messages(mut self, conversation_id: &str, lines: Vec<ChatLine>) -> Self {
        self.messages.push((conversation_id.to_owned(), lines));
        self
    }

    /// Live Personal ChatProvider bound to a live `teams.live.com` `session::Session`.
    pub fn live_session(
        account_id: AccountId,
        runtime: tokio::runtime::Handle,
        session: session::Session,
    ) -> Self {
        Self::connected(account_id, Vec::new()).with_live_page_fetch(
            runtime,
            Arc::new(PersonalSessionPageFetchTransport::new(session)),
        )
    }

    /// Display name used when posting plain text on Personal `teams.live.com`.
    pub fn with_display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = display_name.into();
        self
    }

    /// Attach a live `teams.live.com` page-fetch transport for researched Personal operations.
    pub fn with_live_page_fetch(
        mut self,
        runtime: tokio::runtime::Handle,
        transport: Arc<dyn PersonalLivePageFetchTransport>,
    ) -> Self {
        self.live_page_fetch = Some(PersonalLivePageFetchHandle { runtime, transport });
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

    /// Local user id used when opening a **DirectoryPerson**.
    pub fn with_my_user_id(mut self, my_user_id: impl Into<String>) -> Self {
        self.my_user_id = my_user_id.into();
        if self.my_user_id.starts_with("8:") {
            self.presence_book.set_own_mri(&self.my_user_id);
        }
        self
    }

    /// One `getpresence` for `participant_ids` plus the own MRI; waits for the page.
    pub fn refresh_presence(&self, participant_ids: &[String]) -> Result<(), ProviderError> {
        let live = self
            .live_page_fetch
            .as_ref()
            .ok_or_else(|| ProviderError::new("keine Personal-Session für Presence"))?;
        self.presence_book
            .refresh(&live.runtime, live.transport.as_ref(), participant_ids)
    }

    /// Arrival (ms) of the newest loaded line of `conversation_id`, `0` before any load.
    fn last_arrival_of(&self, conversation_id: &str) -> i64 {
        let arrivals = self.last_arrival_ms.lock().expect("Personal-Gelesen");
        arrivals.get(conversation_id).copied().unwrap_or(0)
    }

    /// The Personal Presence provider of this **Account**, reading the same answers.
    pub fn presence(&self) -> TeamsPersonalLibraryPresence {
        TeamsPersonalLibraryPresence::sharing(
            self.account_id.clone(),
            Arc::clone(&self.presence_book),
            self.live_page_fetch
                .as_ref()
                .map(|live| (live.runtime.clone(), Arc::clone(&live.transport))),
        )
    }
}

impl ChatProvider for TeamsPersonalLibraryChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn avatar_photo_fetcher(
        &self,
        kind: xbabel_core::ProviderPhotoKind,
        target_id: &str,
    ) -> Option<xbabel_core::ProviderPhotoFetcher> {
        let live = self.live_page_fetch.as_ref()?;
        (kind == xbabel_core::ProviderPhotoKind::User).then_some(())?;
        profiles::photo_fetcher(live.runtime.clone(), Arc::clone(&live.transport), target_id)
    }

    fn begin_media_fetch(&self, url: &str) -> bool {
        if !url.starts_with("https://") {
            return false;
        }
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        {
            let mut started = self
                .background_media
                .started
                .lock()
                .expect("Personal-Media");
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
                .expect("Personal-Media")
                .push((url, fetched));
        });
        true
    }

    fn forget_media(&self, url: &str) {
        let mut started = self
            .background_media
            .started
            .lock()
            .expect("Personal-Media");
        started.remove(url);
    }

    fn take_fetched_media(&self) -> Vec<(String, Result<Vec<u8>, String>)> {
        std::mem::take(&mut *self.background_media.result.lock().expect("Personal-Media"))
    }

    fn begin_direct_presence(&self, participant_id: &str) -> bool {
        self.begin_direct_presences(&[participant_id.to_owned()])
    }

    fn begin_direct_presences(&self, participant_ids: &[String]) -> bool {
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        self.presence_book.begin(
            live.runtime.clone(),
            Arc::clone(&live.transport),
            participant_ids,
        )
    }

    fn take_direct_presence(&self) -> Option<(String, Option<PresenceStatus>)> {
        self.presence_book.take_fresh()
    }

    fn begin_background_inbox_refresh(&self) -> bool {
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        if self.background_inbox.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let runtime = live.runtime.clone();
        let transport = Arc::clone(&live.transport);
        let account_id = self.account_id.clone();
        let signed_in_mri = self.my_user_id.clone();
        let epochs = Arc::clone(&self.last_message_epochs);
        let presence_book = Arc::clone(&self.presence_book);
        let background = Arc::clone(&self.background_inbox);
        std::thread::spawn(move || {
            let listed = transport.list_conversations(&runtime, &account_id, &signed_in_mri);
            let stored = match listed {
                Ok(listing) => {
                    *epochs.lock().expect("Personal-Aktivität") = listing.last_message_epochs;
                    presence_book.learn_own_mri(listing.own_mri.as_deref());
                    Ok(listing.conversations)
                }
                Err(err) => Err(err.message),
            };
            *background.result.lock().expect("Personal-Inbox") = Some(stored);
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
                .expect("Personal-Inbox")
                .is_some()
    }

    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        self.background_inbox
            .result
            .lock()
            .expect("Personal-Inbox")
            .take()
            .map(|result| result.map_err(ProviderError::new))
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        if let Some(live) = &self.live_page_fetch {
            let listing = live.transport.list_conversations(
                &live.runtime,
                &self.account_id,
                &self.my_user_id,
            )?;
            *self.last_message_epochs.lock().expect("Personal-Aktivität") =
                listing.last_message_epochs;
            self.presence_book.learn_own_mri(listing.own_mri.as_deref());
            return Ok(listing.conversations);
        }
        Ok(self.conversations.clone())
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.last_message_epochs
            .lock()
            .expect("Personal-Aktivität")
            .get(conversation_id)
            .copied()
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        self.begin_history_load(conversation_id)
    }

    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        self.take_history_load()
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if let Some(live) = &self.live_page_fetch {
            let lines = live
                .transport
                .latest_messages(&live.runtime, conversation_id)?;
            history::note_newest_arrival(&self.last_arrival_ms, conversation_id, &lines);
            return Ok(lines);
        }
        self.messages
            .iter()
            .find(|(id, _)| id == conversation_id)
            .map(|(_, lines)| lines.clone())
            .ok_or_else(|| ProviderError::new(format!("keine Nachrichten für {conversation_id}")))
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        let sent_id = if let Some(live) = &self.live_page_fetch {
            Some(live.transport.send_text(
                &live.runtime,
                conversation_id,
                text,
                &self.display_name,
                SendAttempt::first(),
            )?)
        } else {
            None
        };
        self.sent_texts
            .push((conversation_id.to_string(), text.to_string()));
        if let Some((_, lines)) = self
            .messages
            .iter_mut()
            .find(|(id, _)| id == conversation_id)
        {
            lines.push(ChatLine::plain(
                sent_id.unwrap_or_else(|| format!("local-{}", lines.len())),
                text.to_string(),
            ));
        }
        Ok(())
    }

    fn message_action_support(&self) -> MessageActionSupport {
        MessageActionSupport {
            remind: false,
            ..MessageActionSupport::ALL
        }
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        self.begin_action(action, &SendAttempt::first())
    }

    fn begin_send(
        &mut self,
        action: ChatAction,
        attempt: &SendAttempt,
    ) -> Option<ChatActionTicket> {
        self.begin_action(action, attempt)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        self.finished_actions.take()
    }

    fn set_result_waker(&mut self, waker: xbabel_core::ResultWaker) {
        self.finished_actions.set_waker(waker);
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        // Without a live page there is nothing to write to; the Hub treats this as gated.
        let Some(live) = &self.live_page_fetch else {
            return Err(ProviderError::unsupported("mark_read"));
        };
        let last_arrival_ms = self.last_arrival_of(conversation_id);
        live.transport
            .mark_read(&live.runtime, conversation_id, last_arrival_ms)
    }

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Err(personal_surface_not_researched("channel"))
    }

    fn add_reaction(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        self.change_message(
            conversation_id,
            message_id,
            PersonalMessageChange::React(reaction.into()),
        )
    }

    fn remove_reaction(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        self.change_message(
            conversation_id,
            message_id,
            PersonalMessageChange::Unreact(reaction.into()),
        )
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

    fn search_directory_people(&self, query: &str) -> Result<Vec<DirectoryPerson>, ProviderError> {
        if let Some(message) = &self.directory_search_error {
            return Err(ProviderError::new(message.clone()));
        }
        if let Some(live) = &self.live_page_fetch {
            return live
                .transport
                .search_directory_people(&live.runtime, &self.account_id, query);
        }
        Ok(self.directory_hits.clone())
    }

    fn begin_directory_search(&self, query: &str) -> bool {
        let Some(live) = &self.live_page_fetch else {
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
            let mut slot = background.result.lock().expect("Personal-Directory");
            if background.generation.load(Ordering::Acquire) == generation {
                *slot = Some(FinishedPersonalDirectorySearch {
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
                .expect("Personal-Directory")
                .is_some()
    }

    fn take_directory_search(
        &self,
    ) -> Option<(String, Result<Vec<DirectoryPerson>, ProviderError>)> {
        self.background_directory
            .result
            .lock()
            .expect("Personal-Directory")
            .take()
            .map(|finished| (finished.query, finished.people.map_err(ProviderError::new)))
    }

    fn open_directory_person(
        &mut self,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let (conversation, participant) = open_personal_directory_person(person, &self.my_user_id)?;
        if !self
            .conversations
            .iter()
            .any(|row| row.id == conversation.id)
        {
            self.conversations.push(conversation.clone());
        }
        Ok((conversation, participant))
    }

    fn edit_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        self.change_message(
            conversation_id,
            message_id,
            PersonalMessageChange::Edit(text.into()),
        )
    }

    fn soft_delete_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        self.change_message(conversation_id, message_id, PersonalMessageChange::Delete)
    }

    fn undo_delete_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        self.change_message(
            conversation_id,
            message_id,
            PersonalMessageChange::UndoDelete,
        )
    }

    fn set_typing(&mut self, _conversation_id: &str, _active: bool) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::Typing))
    }

    fn typing_hints(&self, _conversation_id: &str) -> Result<Vec<TypingHint>, ProviderError> {
        Err(personal_not_researched(PersonalOperation::Typing))
    }

    /// The other side's read state (`consumptionhorizons`) is not mapped yet.
    fn read_receipts(&self, _conversation_id: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        Err(personal_surface_not_researched("read_receipts"))
    }

    fn create_scheduled_message(
        &mut self,
        _conversation_or_channel_id: &str,
        _text: &str,
        _send_at_epoch_secs: i64,
    ) -> Result<ScheduledMessage, ProviderError> {
        Err(personal_surface_not_researched("scheduled_message"))
    }

    fn cancel_scheduled_message(
        &mut self,
        _scheduled_message_id: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_surface_not_researched("scheduled_message"))
    }
}

pub use crate::personal_call::TeamsPersonalLibraryCall;
