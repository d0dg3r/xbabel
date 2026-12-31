//! Capability contracts implemented by built-in providers and IPC plugin bridges.

use crate::SendAttempt;
use crate::chat_action::{
    ChatAction, ChatActionTicket, FinishedChatAction, MessageActionSupport, ResultWaker,
};
use crate::domain::{
    AccountId, CallCommand, CallEvent, CallMediaSurface, CallStartMedia, CallState, ChannelSummary,
    ChatLine, ConversationSummary, DirectoryPerson, IncomingCallOffer, Participant, PresenceStatus,
    ReadReceipt, ScheduledMessage, SessionHealth, TypingHint, UnifiedEvent,
};
use crate::person_mail::{AddressBookEntry, MailMessage, Person};
use std::fmt;

/// Machine-readable class of a `ProviderError`; callers match this, never the message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderErrorKind {
    /// Capability the `Provider` does not implement.
    Unsupported,
    /// Surface not yet captured/researched (visible gate, e.g. Personal Wave 2).
    NotResearched,
    Other,
}

/// Uniform error returned by `Provider` capability calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderError {
    pub kind: ProviderErrorKind,
    /// Output only (diagnostics); never match on it.
    pub message: String,
}

/// How `ProviderError::unsupported` starts its text.
pub const UNSUPPORTED_PREFIX: &str = "unsupported: ";

impl ProviderError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            kind: ProviderErrorKind::Other,
            message: message.into(),
        }
    }

    pub fn with_kind(kind: ProviderErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// Clear Unsupported reply for a capability the `Provider` does not implement. The text is
    /// neutral; the **Hub** shows it in the **InterfaceLanguage**.
    pub fn unsupported(operation: &str) -> Self {
        Self::with_kind(
            ProviderErrorKind::Unsupported,
            format!("{UNSUPPORTED_PREFIX}{operation}"),
        )
    }

    /// Visible gate for a surface that is not researched yet.
    pub fn not_researched(surface: &str) -> Self {
        Self::with_kind(
            ProviderErrorKind::NotResearched,
            format!("`{surface}` is not researched yet"),
        )
    }

    /// Unsupported or not-researched: a gate the Hub treats as "capability absent".
    pub fn is_gated(&self) -> bool {
        matches!(
            self.kind,
            ProviderErrorKind::Unsupported | ProviderErrorKind::NotResearched
        )
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ProviderError {}

/// Runs one chat action on its worker. A panic inside it comes back as that action's error,
/// so the action still finishes and nothing waits for it forever.
pub fn catch_action_panic<T>(
    call: impl FnOnce() -> Result<T, ProviderError>,
) -> Result<T, ProviderError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
        .unwrap_or_else(|_| Err(ProviderError::new("Aktion intern abgebrochen")))
}

/// «Weitere laden…» pages for a provider that does not walk older pages itself (ADR-0022).
pub const CONVERSATION_ARCHIVE_PAGE_CAP: u32 = 5;

/// How far a background archive walk goes before it returns its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveWalkReach {
    /// «Weitere laden…»: the next older page only.
    NextPage,
    /// Every older page up to the oldest (the Org sync and its recheck, ADR-0033).
    EveryPage,
}

/// One finished background archive walk: the rows of every page it walked, and the error of
/// the page that ended it early. A failed page keeps the pages walked before it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchiveWalk {
    pub rows: Vec<ConversationSummary>,
    pub failed: Option<ProviderError>,
}

/// Kind of avatar or logo requested from a live [`ChatProvider`] session transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderPhotoKind {
    User,
    Team,
}

/// Self-contained background fetcher returning raw `(bytes, content_type)` for a provider photo.
pub type ProviderPhotoFetcher =
    Box<dyn FnOnce() -> Result<Option<(Vec<u8>, String)>, String> + Send>;

/// Contract for reading and replying to `Conversation`s.
pub trait ChatProvider {
    fn account_id(&self) -> &AccountId;
    fn session_health(&self) -> SessionHealth;
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError>;

    /// Profile-batch failure that must not discard summaries `list_conversations` already returned.
    fn conversation_list_error(&self) -> Option<String> {
        None
    }

    /// Org sync keeps walking older pages after the newest page is visible.
    /// Other providers stay on the newest page until «Weitere laden…».
    fn syncs_older_conversation_pages(&self) -> bool {
        false
    }

    /// Conversation list without a page number.
    /// A provider that already holds older conversations overrides this.
    fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.list_conversations()
    }

    /// Next older conversations, without a page number.
    /// A provider with no older conversations stays one-shot.
    fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(Vec::new())
    }

    /// Older conversations remain that `load_more_conversations` has not returned.
    /// The Hub does not pass a page number.
    fn has_older_conversations(&self) -> bool {
        false
    }

    /// Start walking older conversations off the caller, as far as `reach` says.
    /// `false` means no background walk: the tick drops the walk, «Weitere laden…» loads on the caller.
    fn begin_background_archive_walk(&self, _reach: ArchiveWalkReach) -> bool {
        false
    }

    /// A background archive walk has been started and not taken yet.
    fn background_archive_walk_pending(&self) -> bool {
        false
    }

    /// The rows of one finished background archive walk, all pages at once, if it is ready.
    /// A failed page ends the walk; the rows of the pages before it stay in the result.
    fn take_background_archive_walk(&self) -> Option<ArchiveWalk> {
        None
    }

    /// A conversation list snapshot exists, including an empty one.
    /// The Hub does not pass a page number.
    fn has_conversation_list(&self) -> bool {
        false
    }

    /// Start an inbox refresh that returns before the network finishes.
    /// `false` means the Hub fetches on the caller.
    fn begin_background_inbox_refresh(&self) -> bool {
        false
    }

    /// A second handle on this **Provider** whose background inbox refresh runs on workers of
    /// its own and never waits on the caller. The **Hub**'s blocking-Provider wrapper (ADR-0038)
    /// asks it, so a long refresh never holds up a send. The default has none.
    fn detached_inbox(&self) -> Option<Box<dyn ChatProvider + Send>> {
        None
    }

    /// A background inbox refresh has been started and not applied yet.
    fn background_inbox_refresh_pending(&self) -> bool {
        false
    }

    /// One finished background inbox refresh, if it is ready.
    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        None
    }

    /// Ids of the **Conversation**s and **Channel**s with an unread mention of the user, or an
    /// unread reply to them, as the last list refresh read it. Never asks the server. A mention
    /// of everybody does not count. The default knows of none.
    fn mentioned_rows(&self) -> Vec<String> {
        Vec::new()
    }

    /// Image this Provider already has for a Conversation. The Hub does not fetch one.
    fn supplied_conversation_image(&self, _conversation_id: &str) -> Option<String> {
        None
    }

    /// Build a self-contained background fetcher for a user or team photo using this provider's
    /// live authenticated transport, when available.
    fn avatar_photo_fetcher(
        &self,
        _kind: ProviderPhotoKind,
        _target_id: &str,
    ) -> Option<ProviderPhotoFetcher> {
        None
    }

    /// Listing flags from the Provider. Defaults leave every Conversation visible and unmuted.
    fn conversation_pinned(&self, _conversation_id: &str) -> bool {
        false
    }

    fn conversation_muted(&self, _conversation_id: &str) -> bool {
        false
    }

    fn conversation_hidden(&self, _conversation_id: &str) -> bool {
        false
    }

    /// Somebody new started this **Conversation**, and it waits for a yes or a no.
    fn conversation_is_request(&self, _conversation_id: &str) -> bool {
        false
    }

    /// Epoch seconds of the latest message, when the Provider already has that time.
    fn latest_message_epoch_secs(&self, _conversation_id: &str) -> Option<i64> {
        None
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError>;

    /// Lines older than the current page. Defaults to unsupported.
    fn older_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Err(ProviderError::unsupported("older_messages"))
    }

    /// Start loading the latest messages of `conversation_id` off the caller.
    /// `false` means no background load: the Hub shows the load as failed and never reads on
    /// the caller.
    fn begin_background_latest_messages(&self, _conversation_id: &str) -> bool {
        false
    }

    /// One finished background load of latest messages, with its Conversation id, if it is ready.
    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        None
    }

    /// Messages on the open Conversation or Channel, without a page number.
    /// Older lines this provider already holds come first.
    /// A provider with no older lines keeps the newest lines.
    fn open_stream(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let latest = self.latest_messages(conversation_id)?;
        match self.older_messages(conversation_id) {
            Ok(older) => {
                let mut lines = older;
                lines.extend(latest);
                Ok(lines)
            }
            Err(err) if err.is_gated() => Ok(latest),
            Err(err) => Err(err),
        }
    }
    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError>;

    /// Start one chat action off the caller (ADR-0038). The ticket names it in
    /// `take_finished_chat_actions`. `None` means not started: the Hub never runs it on the
    /// caller; a send shows as not sent, another action fails as unsupported.
    fn begin_chat_action(&mut self, _action: ChatAction) -> Option<ChatActionTicket> {
        None
    }

    /// Start `action`, a send, as this try of its message. A **Provider** that can look the
    /// message up sends nothing when an earlier try arrived; the default just sends.
    fn begin_send(
        &mut self,
        action: ChatAction,
        _attempt: &SendAttempt,
    ) -> Option<ChatActionTicket> {
        self.begin_chat_action(action)
    }

    /// The message actions the **Hub** may offer on this **Provider**'s messages. The same for
    /// its whole life; which of them one message gets is the **Hub**'s decision.
    fn message_action_support(&self) -> MessageActionSupport {
        MessageActionSupport::default()
    }

    /// Every chat action that finished since the last take, each with its ticket. Never waits.
    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        Vec::new()
    }

    /// The **Hub** hands its waker when it attaches this **Provider**: call it once a finished
    /// action or background load is ready to take. The default ignores it.
    fn set_result_waker(&mut self, _waker: ResultWaker) {}

    /// Post text that names one person. Defaults to unsupported.
    fn send_mention(
        &mut self,
        _conversation_id: &str,
        _text: &str,
        _mention_mri: &str,
        _mention_name: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("send_mention"))
    }

    /// Post a reply that quotes one earlier message. Defaults to unsupported.
    fn send_reply(
        &mut self,
        _conversation_id: &str,
        _text: &str,
        _quoted_message_id: &str,
        _quoted_preview: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("send_reply"))
    }

    /// Title of a link preview. Defaults to unsupported.
    fn preview_link(&self, _url: &str) -> Result<String, ProviderError> {
        Err(ProviderError::unsupported("preview_link"))
    }

    /// Start a non-blocking media fetch for an inline image or GIF URL.
    fn begin_media_fetch(&self, _url: &str) -> bool {
        false
    }

    /// The caller no longer holds the picture of `url`: the next `begin_media_fetch` loads it again.
    fn forget_media(&self, _url: &str) {}

    /// Drain finished background media fetches `(url, Ok(bytes) | Err(reason))`.
    fn take_fetched_media(&self) -> Vec<(String, Result<Vec<u8>, String>)> {
        Vec::new()
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError>;

    /// Org **Channel** list beside **Conversation**s. Defaults to Unsupported.
    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Err(ProviderError::unsupported("list_channels"))
    }

    /// Add a reaction on a message. Defaults to Unsupported.
    fn add_reaction(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _reaction: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("add_reaction"))
    }

    /// Remove a reaction from a message. Defaults to Unsupported.
    fn remove_reaction(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _reaction: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("remove_reaction"))
    }

    /// Run an Adaptive Card action. Defaults to Unsupported.
    /// Failures must surface as `ProviderError` (visible in the Hub).
    fn invoke_card_action(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _action_name: &str,
        _action_value_json: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("invoke_card_action"))
    }

    /// Insert a GIF into a message. Defaults to Unsupported.
    fn send_gif(
        &mut self,
        _conversation_id: &str,
        _gif_url: &str,
        _title: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("send_gif"))
    }

    /// People search → **DirectoryPerson** hits. Defaults to Unsupported.
    fn search_directory_people(&self, _query: &str) -> Result<Vec<DirectoryPerson>, ProviderError> {
        Err(ProviderError::unsupported("search_directory_people"))
    }

    /// Start a people search that returns before the network finishes.
    /// `false` means the Hub searches on the caller.
    fn begin_directory_search(&self, _query: &str) -> bool {
        false
    }

    /// A background people search has been started and not applied yet.
    fn directory_search_pending(&self) -> bool {
        false
    }

    /// One finished background people search, with the query it ran, if it is ready.
    fn take_directory_search(
        &self,
    ) -> Option<(String, Result<Vec<DirectoryPerson>, ProviderError>)> {
        None
    }

    /// Ask for the other person's status when a direct opens. `false` means there is no live session.
    fn begin_direct_presence(&self, _participant_id: &str) -> bool {
        false
    }

    /// Ask for the status of several direct counterparts in one go. The default asks one by one.
    fn begin_direct_presences(&self, participant_ids: &[String]) -> bool {
        let mut started = false;
        for id in participant_ids {
            started |= self.begin_direct_presence(id);
        }
        started
    }

    /// One finished direct presence lookup, keyed by the participant id. `None` as the status
    /// means Teams answered and knows no **Presence**; a failed lookup is never handed out.
    fn take_direct_presence(&self) -> Option<(String, Option<PresenceStatus>)> {
        None
    }

    /// Opening a **DirectoryPerson** starts a **Conversation** with a **Participant**.
    /// Defaults to Unsupported.
    fn open_directory_person(
        &mut self,
        _person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        Err(ProviderError::unsupported("open_directory_person"))
    }

    /// Edit own message text. Defaults to Unsupported.
    fn edit_message(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _text: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("edit_message"))
    }

    /// Delete a message. Whether it can be restored is `MessageActionSupport::undo_delete`.
    /// Defaults to Unsupported.
    fn soft_delete_message(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("soft_delete_message"))
    }

    /// Undo a soft-delete. Defaults to Unsupported.
    fn undo_delete_message(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("undo_delete_message"))
    }

    /// Publish or clear a typing signal on a **Conversation** or **Channel**.
    /// Defaults to Unsupported.
    fn set_typing(&mut self, _conversation_id: &str, _active: bool) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("set_typing"))
    }

    /// Who is typing on the open **Conversation** or **Channel**.
    /// Defaults to Unsupported.
    fn typing_hints(&self, _conversation_id: &str) -> Result<Vec<TypingHint>, ProviderError> {
        Err(ProviderError::unsupported("typing_hints"))
    }

    /// Read receipts for messages on a **Conversation** or **Channel**.
    /// Defaults to Unsupported.
    fn read_receipts(&self, _conversation_id: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        Err(ProviderError::unsupported("read_receipts"))
    }

    /// Start loading the read receipts of `conversation_id` off the caller.
    /// `false` means no background load: the Hub shows the load as failed and never reads on
    /// the caller.
    fn begin_background_read_receipts(&self, _conversation_id: &str) -> bool {
        false
    }

    /// One finished background receipt load, with its Conversation id, if it is ready.
    fn take_background_read_receipts(
        &self,
    ) -> Option<(String, Result<Vec<ReadReceipt>, ProviderError>)> {
        None
    }

    /// Start reading the user's reminders on messages off the caller. `false` means there is
    /// nothing to read them from now.
    fn begin_background_reminders(&self) -> bool {
        false
    }

    /// The finished read of the reminders that are not completed, once.
    fn take_background_reminders(
        &self,
    ) -> Option<Result<Vec<crate::MessageReminder>, ProviderError>> {
        None
    }

    /// Time a send as a **ScheduledMessage** on a **Conversation** or **Channel**.
    /// Teams holds the clock. Defaults to Unsupported.
    fn create_scheduled_message(
        &mut self,
        _conversation_or_channel_id: &str,
        _text: &str,
        _send_at_epoch_secs: i64,
    ) -> Result<ScheduledMessage, ProviderError> {
        Err(ProviderError::unsupported("create_scheduled_message"))
    }

    /// Cancel a **ScheduledMessage** before Teams sends it. Defaults to Unsupported.
    fn cancel_scheduled_message(
        &mut self,
        _scheduled_message_id: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("cancel_scheduled_message"))
    }
}

/// Contract for native audio/video/SIP `Call`s.
pub trait CallProvider {
    fn account_id(&self) -> &AccountId;
    fn call_state(&self) -> Option<CallState>;

    /// Audio place is available for this Account. Defaults to false so a gate Provider stays closed.
    fn audio_call_ready(&self) -> bool {
        false
    }

    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError>;
    fn answer(&mut self) -> Result<(), ProviderError>;
    fn reject(&mut self) -> Result<(), ProviderError>;
    fn hangup(&mut self) -> Result<(), ProviderError>;
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError>;

    /// Join a scheduled Teams meeting as a native `Call`. Defaults to Unsupported.
    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("join_meeting"))
    }

    /// Join a password-locked meeting as a native `Call`. The password is held in memory only.
    /// Defaults to Unsupported.
    fn join_meeting_with_password(
        &mut self,
        _meeting_url: &str,
        _password: &str,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("join_meeting_with_password"))
    }

    /// Tiles and shared screen for the Hub **Call** surface. Defaults to none.
    fn call_media(&self) -> Option<CallMediaSurface> {
        None
    }

    /// Post a message into the meeting's own chat, the **MeetingChat** of the live **Call**.
    /// Defaults to Unsupported: only a meeting with its own chat has one.
    fn send_meeting_chat(&mut self, _text: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("send_meeting_chat"))
    }

    /// Join while the room has its own microphone and speaker: this computer starts muted and
    /// plays nothing, see `CallCommand::SetRoomSound`.
    fn join_meeting_with_room_sound(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("join_meeting_with_room_sound"))
    }

    /// Place an outgoing `Call` with explicit Audio or Video start. Defaults to `place_call` for Audio.
    fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        match media {
            CallStartMedia::Audio => self.place_call(conversation_id),
            CallStartMedia::Video => {
                Err(ProviderError::unsupported("place_call_with_media(Video)"))
            }
        }
    }

    /// Answer an incoming `Call` with Audio or Video start. Defaults to `answer`.
    fn answer_with_media(&mut self, _media: CallStartMedia) -> Result<(), ProviderError> {
        self.answer()
    }

    /// Dispatch a framework-free `CallCommand`. Defaults to Unsupported.
    fn dispatch_call_command(&mut self, _command: CallCommand) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("dispatch_call_command"))
    }

    /// Drain pending `CallEvent`s emitted by an async calling runtime.
    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        Vec::new()
    }

    /// Take one queued incoming ring without discarding other `CallEvent`s.
    fn take_incoming_offer(&mut self) -> Option<IncomingCallOffer> {
        None
    }

    /// The page of this Provider plays the ringback of a **Call** it placed, so the **Hub** stays
    /// quiet. Default providers have no page.
    fn page_plays_ringback(&self) -> bool {
        false
    }

    /// The page call was open and is now gone. Default providers have no page.
    fn page_call_ended(&mut self) -> bool {
        false
    }

    /// Current local/server-synchronized mute state.
    fn is_muted(&self) -> bool {
        false
    }

    /// Whether the local camera is currently active.
    fn active_camera(&self) -> bool {
        false
    }
}

/// The microphone of a native **Call** after the mic chain, as 16 kHz mono samples held in
/// memory only. The **Hub** starts it for a **Transcript**, stops it, and takes the samples.
pub trait CallAudioTap: Send {
    fn start(&mut self);
    fn stop(&mut self);
    /// The samples so far. The tap is empty afterwards.
    fn take(&mut self) -> Vec<i16>;
    /// How far capture has come on the tap's clock, in milliseconds of 16 kHz samples held.
    fn position_ms(&self) -> u64;
    /// The tap holds four hours and stopped by itself (ADR-0036).
    fn reached_cap(&self) -> bool;
}

/// Offline cache seam used by calendar sync. Persistence stays in `xbabel-store`.
pub trait EventCache {
    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), ProviderError>;
}

/// Contract for Read/Write `CalendarSource`s.
pub trait CalendarProvider {
    fn account_id(&self) -> &AccountId;
    fn list_events(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, ProviderError>;
}

/// Contract for publishing and observing `PresenceStatus`.
pub trait PresenceProvider {
    fn account_id(&self) -> &AccountId;
    fn current_presence(&self) -> Result<PresenceStatus, ProviderError>;

    /// Presence for a **Participant** while the Session is up. Defaults to Unsupported.
    fn presence_for_participant(
        &self,
        _participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        Err(ProviderError::unsupported("presence_for_participant"))
    }

    /// Whether this Account can accept a Presence choice. The default cannot.
    fn accepts_presence_choice(&self) -> bool {
        false
    }

    /// Start publishing one Presence choice, named by `sequence`. Never waits for the Account:
    /// the answer comes back from `take_presence_choice`. A new choice replaces an older one
    /// that has not answered yet. The default cannot accept a choice and starts nothing.
    fn begin_presence_choice(&mut self, _choice: PresenceStatus, _sequence: u64) {}

    /// The answer to the last begun choice once the Account gave it: its `sequence`, and `Ok`
    /// when the Account accepted. Never waits. `None` while the publish runs or after a take.
    fn take_presence_choice(&mut self) -> Option<(u64, Result<(), ProviderError>)> {
        None
    }

    /// Keep the own Presence that a finished background read found. Never waits.
    /// `true` when a read finished since the last take. The default has no background read.
    ///
    /// Only the Teams Org **Account** reads its own Presence in the background today. The
    /// method still sits on the shared contract because the Hub holds every **Presence**
    /// provider as `dyn PresenceProvider` and takes the answers on its tick without knowing
    /// the provider kind; a downcast or a second Org-only list would split that one loop.
    fn take_own_presence(&mut self) -> bool {
        false
    }
}

/// One explicit create or replace on a single **AddressBookSource**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressBookWrite {
    pub source_id: String,
    pub display_name: String,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
}

/// Contacts directory for an **AddressBookSource**.
/// Listing stays the default. Create, replace, and remove name one source.
pub trait AddressBookProvider {
    fn account_id(&self) -> &AccountId;
    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError>;

    /// Create one entry on this source. Live HTTP writes stay unsupported.
    fn create_entry(&mut self, _write: AddressBookWrite) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("create_entry"))
    }

    /// Replace one entry on this source. Live HTTP writes stay unsupported.
    fn replace_entry(&mut self, _write: AddressBookWrite) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("replace_entry"))
    }

    /// Remove one entry, identified by this source and a normalized email.
    fn remove_entry(&mut self, _source_id: &str, _email: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("remove_entry"))
    }
}

/// Read-only mailbox for a **MailSource**.
pub trait MailProvider {
    fn account_id(&self) -> &AccountId;
    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, ProviderError>;
    fn fetch_body(&self, message_id: &str) -> Result<Option<String>, ProviderError>;
}

/// Offline cache seam for **Person** and **MailMessage** rows. Persistence stays in `xbabel-store`.
pub trait PersonMailCache {
    fn upsert_person(&mut self, person: &Person) -> Result<(), ProviderError>;
    fn upsert_mail_message(&mut self, message: &MailMessage) -> Result<(), ProviderError>;
}
