pub(crate) use chrono::{
    DateTime, Datelike, Duration, Local, Months, NaiveDate, TimeZone, Utc, Weekday,
};
pub(crate) use std::collections::{HashMap, HashSet};
pub(crate) use std::path::PathBuf;
pub(crate) use xbabel_calendar::caldav::{CalDavEventWrite, DiscoveredCalendar};
pub(crate) use xbabel_calendar::google::{
    GoogleCalendarInfo, GoogleEventWrite, GoogleOAuthSecret, google_calendar_source_url,
    google_secret_key,
};
pub(crate) use xbabel_calendar::ics::split_series_occurrence;
pub(crate) use xbabel_calendar::layout::{
    SimpleRepeat, conflicting_events, generate_jitsi_room_url,
};
pub(crate) use xbabel_calendar::outlook::{
    OUTLOOK_GRAPH_API_BASE, OutlookEventWrite, outlook_calendar_source_url,
};
pub(crate) use xbabel_calendar::sync::{
    SourceSyncError, SyncReport, caldav_secret_key, sync_calendar_sources, write_event_to_source,
    write_google_event_to_source, write_outlook_event_to_source,
};
pub(crate) use xbabel_core::{
    AccountId, AddressBookProvider, CONVERSATION_ARCHIVE_PAGE_CAP, CalendarSourceKind,
    CallProvider, CallState, ChannelSummary, ChatLine, ChatProvider, ContextFilter, ContextKind,
    ConversationKind, ConversationSummary, MeetingLink, MeetingPlatform, PersonId, PersonMailIndex,
    PresenceProvider, PresenceStatus, ProviderError, ProviderKind, RsvpStatus, SessionHealth,
    UnifiedEvent, detect_meeting_platform,
};
pub(crate) use xbabel_sip::{FakeSipRegistrar, SipRegistrar};
pub(crate) use xbabel_stage::MeetingStageController;
pub(crate) use xbabel_stage::chromium::stage_partition_name;
pub(crate) use xbabel_stage::reminders::{DueReminder, QuietHoursWindow, ReminderScheduler};
pub(crate) use xbabel_store::{
    AccountConfig, CalendarSourceConfig, HubConfig, HubStore, HubStoreEventCache,
    InMemorySecretStore, LocalPersonRecord, SecretStore, StoreError, save_config,
};
pub(crate) use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeetingLinkChoice {
    None,
    Jitsi,
    GoogleMeet,
    TeamsMeeting,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDraft {
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub location: Option<String>,
    pub description: Option<String>,
    pub repeat: SimpleRepeat,
    pub meeting_link: MeetingLinkChoice,
    pub extra_target_source_ids: Vec<String>,
}

/// Composer prefill after accepting a `ChatReply` **DraftProposal** (never auto-sends).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposerPrefill {
    pub conversation_id: Option<String>,
    pub body: String,
}

/// Event-Editor prefill after accepting a calendar **DraftProposal** (never auto-writes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventEditorPrefill {
    pub event_id: Option<String>,
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub description: Option<String>,
    pub location: Option<String>,
    pub attendee_email: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubSection {
    Today,
    Calendar,
    Chats,
    Groups,
    Channels,
    Personen,
    Calls,
    Drafts,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailIcon {
    Today,
    Calendar,
    Chats,
    Groups,
    Channels,
    Personen,
    Calls,
    Drafts,
    Settings,
}

impl RailIcon {
    /// The Lucide glyph the rail paints. Groups and **Personen** never share one.
    pub fn lucide_icon(self) -> crate::surface::LucideIcon {
        use crate::surface::LucideIcon;
        match self {
            Self::Today => LucideIcon::Sun,
            Self::Calendar => LucideIcon::Calendar,
            Self::Chats => LucideIcon::MessageSquare,
            Self::Groups => LucideIcon::MessagesSquare,
            Self::Channels => LucideIcon::Hash,
            Self::Personen => LucideIcon::Users,
            Self::Calls => LucideIcon::Phone,
            Self::Drafts => LucideIcon::FileText,
            Self::Settings => LucideIcon::Settings,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailEntry {
    pub id: &'static str,
    pub icon: RailIcon,
    pub hover_name: String,
    /// The row paints an icon. The section name is only `hover_name`.
    pub paints_text_label: bool,
    pub section: HubSection,
    /// Global `1`–`9` shortcut keycap shown in the rail hover tooltip.
    pub shortcut_digit: char,
    /// Unread/pending badge count when greater than zero.
    pub unread_count: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarView {
    Day,
    Week,
    Month,
    Agenda,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickCommand {
    NewEvent,
    JoinNextMeeting,
    SwitchContext(ContextFilter),
    SyncNow,
    JumpToday,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteItem {
    Command {
        id: &'static str,
        label: &'static str,
        hint: &'static str,
        action: QuickCommand,
    },
    Event {
        event_id: String,
        title: String,
        subtitle: String,
        has_meeting_link: bool,
    },
    Conversation {
        conversation_id: String,
        account_id: AccountId,
        title: String,
        subtitle: String,
        badge: &'static str,
    },
    Channel {
        channel_id: String,
        account_id: AccountId,
        title: String,
        subtitle: String,
        badge: &'static str,
    },
    Person {
        person_id: PersonId,
        title: String,
        subtitle: String,
        badge: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteOutcome {
    OpenNewEventEditor,
    JoinedMeeting(String),
    SwitchedContext(ContextFilter),
    TriggerSync,
    JumpedToEvent(String),
    JumpedToday,
    NoNextMeeting,
    OpenedConversation,
    OpenedChannel,
    OpenedPerson,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveStageInfo {
    pub event_id: String,
    pub title: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub link: MeetingLink,
    pub started_epoch_secs: i64,
    pub muted: bool,
}

#[derive(Default)]
struct NoopStageController;

impl MeetingStageController for NoopStageController {
    fn open_stage(
        &mut self,
        _account_id: &AccountId,
        _link: &MeetingLink,
    ) -> Result<(), ProviderError> {
        Ok(())
    }

    fn toggle_mute(&mut self) -> Result<String, ProviderError> {
        Ok(String::from("noop"))
    }

    fn close_stage(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
}

pub struct HubController {
    config: HubConfig,
    config_path: Option<PathBuf>,
    /// Model files of «Transkription»: hashes, picks, folder, downloads.
    transcript_models: settings_transcript::TranscriptModels,
    transcript_keeping: settings_transcript::TranscriptKeeping,
    /// Capture, speech runs and stored **Transcript**s of native **Call**s.
    call_transcripts: call_transcript::CallTranscripts,
    store: Box<dyn HubStore>,
    secrets: secret_presence::PresenceCachedSecrets,
    stage: Box<dyn MeetingStageController>,
    active_stage: Option<ActiveStageInfo>,
    /// The **MeetingStage** a native Jitsi **Call** falls back to when it is refused.
    jitsi_fallback: Option<ActiveStageInfo>,
    /// A native Jitsi join that waits for the user (password) or for the host.
    jitsi_wait: Option<JitsiJoinWait>,
    /// The last native Jitsi join carried a password, so a new refusal means it was wrong.
    jitsi_password_sent: bool,
    /// When the **Hub** next asks again whether the host has opened the room.
    jitsi_retry_at: Option<i64>,
    /// One line for the shell after a Jitsi fallback, taken once.
    meeting_notice: Option<String>,
    /// What the start could not use as it was, shown once as **StartNotice**s.
    start_problems: Vec<start_notice::StartProblem>,
    /// The store method of the last failed write the shell has not shown yet.
    store_failure: std::cell::Cell<Option<&'static str>>,
    /// Mute, camera and dominant speaker of the live **Call**, from the **Account** that reported them.
    call_participant_marks: Option<(AccountId, xbabel_core::CallParticipantMarks)>,
    /// Who waits in the meeting lobby of the live **Call**, from the **Account** that reported it.
    call_lobby: Option<(AccountId, Vec<xbabel_core::Participant>)>,
    /// This **Account** waiting in the meeting **Lobby** of the live **Call**.
    call_lobby_wait: Option<AccountId>,
    /// Admit failure line for the **Lobby** bar, shown until the next admit try.
    call_lobby_failure: Option<&'static str>,
    call_share_question: Option<call_share_question::PendingShare>,
    /// The whiteboard or file presented in the live **Call**, from the **Account** that reported it.
    call_presented_content: Option<(AccountId, xbabel_core::PresentedContent)>,
    /// **Hold** state of the live Teams Org 1:1 **Call**, from the **Account** that reported it.
    call_hold: Option<(AccountId, xbabel_core::CallHoldState)>,
    /// Hold or resume failure line for the cockpit, shown until the next **Hold** try.
    call_hold_failure: Option<&'static str>,
    /// Mute or recording notice of the live **Call**, from the **Account** that reported it.
    call_notice: Option<(AccountId, call_notice::CallNotice)>,
    /// Volume of the live Teams Org **Call**, once the user changed it.
    call_volume: Option<call_volume::CallVolume>,
    call_timer: Option<call_timer::CallTimer>,
    call_alone: Option<call_alone::CallAlone>,
    call_turned_off: Option<(AccountId, xbabel_core::TurnedOffForMe)>,
    /// Where people met in **Call**s come from, per **Account** and **Participant** id.
    participant_origins: HashMap<AccountId, HashMap<String, xbabel_core::ParticipantOrigin>>,
    held_call: Option<held_call::HeldCall>,
    /// The live Teams Org meeting **Call** that requires **RecordingConsent**.
    call_recording_consent: Option<AccountId>,
    /// Consent failure or «consent first» line for the **RecordingConsent** strip.
    call_recording_consent_failure: Option<&'static str>,
    /// The live Teams Org **Call** whose cloud recording is running.
    call_recording_running: Option<AccountId>,
    /// Latest audio sample of the live Teams Org **Call**.
    call_audio_sample: Option<(AccountId, xbabel_core::CallAudioSample)>,
    /// Session-only **CallReport** after a Teams Org **Call** that collected samples.
    call_report: Option<xbabel_core::CallReport>,
    /// The desktop autostart folder and the executable its entry runs; `None` in tests.
    autostart_target: Option<(std::path::PathBuf, std::path::PathBuf)>,
    /// Selected message, edit or reply mode, and the last delete of the open stream.
    message_actions: chats::MessageActionsState,
    /// Reactions shown next to their sender on the live **Call**, until they clear.
    call_reactions: call_reactions::ShownReactions,
    reminders: ReminderScheduler,
    pending_reminders: Vec<DueReminder>,
    section: HubSection,
    context_filter: ContextFilter,
    calendar_view: CalendarView,
    anchor_date: NaiveDate,
    /// Counts how often the time grid went back to its opening offset this session.
    time_grid_opening: u64,
    /// **CalendarSource**s hidden from the calendar views by the left column, this session only.
    hidden_calendar_sources: HashSet<String>,
    cached_events: Vec<UnifiedEvent>,
    cached_conversations: Vec<ConversationSummary>,
    chat_triage_tab: chats::ChatTriageTab,
    groups_triage_tab: chats::ChatTriageTab,
    channels_triage_tab: chats::ChatTriageTab,
    /// Three remembered opens, three filters, and the active rail icon and **Context**.
    stream: stream::Stream,
    selected_conversation_id: Option<String>,
    selected_conversation_account: Option<AccountId>,
    /// The row `J`/`K` stepped on that did not open, until a row opens.
    unopened_step: Option<(AccountId, String)>,
    context_inspector_open: bool,
    /// A companion widget a screen state docked for the shown layout only. The stored
    /// layout keeps it as it was until the next widget click adopts what the user sees.
    screen_state_docked: Option<xbabel_core::CompanionWidget>,
    /// A screen state is being applied: a section it shows is not saved as launch section.
    screen_state_applying: bool,
    /// The query the `palette` screen state leaves for the shell, which opens the palette with it once.
    pending_palette_query: Option<String>,
    /// Dev fixtures only: the Hub-local time of day the `calendar-week` screen state pins the
    /// calendar views' clock to, so the week grid opens at the same place every run.
    #[cfg(feature = "screenshot-fixtures")]
    calendar_clock_pin: Option<chrono::NaiveTime>,
    /// Dev fixtures only: the Teams Org **Account** the fixture **Provider**s stand in for; a
    /// live **Session** of it cannot start in the screenshot jail and must not paint an error.
    #[cfg(feature = "screenshot-fixtures")]
    dev_fixture_account: Option<AccountId>,
    /// Archive pages already listed per Account. Page 1 is the sync snapshot.
    conversation_pages_listed: HashMap<AccountId, u32>,
    /// Org accounts whose older pages are still arriving after the newest page.
    older_pages_pending: HashSet<AccountId>,
    /// Org accounts whose older pages have already been walked.
    older_pages_complete: HashSet<AccountId>,
    /// Conversation ids on the newest page of each Account. A later newest page drops the ones that left.
    newest_page_ids: HashMap<AccountId, HashSet<String>>,
    /// Tick at which each Account's finished archive is next checked against a fresh walk.
    archive_recheck_due: HashMap<AccountId, u64>,
    /// One-second ticks that asked for the Conversation list since boot.
    list_ticks: u64,
    /// Conversation ids the fresh walk has already seen for an Account.
    archive_seen: HashMap<AccountId, HashSet<String>>,
    /// Background archive walks started and not taken yet, per Account.
    archive_walks: HashMap<AccountId, chats::ArchiveWalkPurpose>,
    cached_channels: Vec<ChannelSummary>,
    chat_providers: Vec<Box<dyn ChatProvider>>,
    /// Replaced **Provider**s kept until their started actions finished.
    retired_chat_providers: Vec<Box<dyn ChatProvider>>,
    /// What the worker of each wrapped blocking **Provider** knows (ADR-0038).
    blocking_chat_reads: HashMap<AccountId, chats::BlockingProviderReads>,
    call_providers: Vec<Box<dyn CallProvider>>,
    presence_providers: Vec<Box<dyn PresenceProvider>>,
    chat_error: Option<String>,
    directory_search_error: Option<String>,
    status_error_origin: chats::StatusErrorOrigin,
    babelfish: drafts_background::BabelfishDesk,
    open_thread: Option<OpenThread>,
    /// Live lines by **Account** and row id: ids can repeat across Accounts.
    live_conversation_lines: HashMap<(AccountId, String), Vec<ChatLine>>,
    /// The first load of the latest messages of the **Call**'s **Conversation**.
    call_chat_history: chats::CallChatHistory,
    /// Minute refresh of the latest fifty lines of the open Slack **Conversation**.
    open_slack_refresh: chats::OpenSlackRefresh,
    /// Last known read receipts per **Conversation**, loaded off the UI side.
    open_read_receipts: chats::OpenReadReceipts,
    pending_sends: chats::PendingSends,
    open_history: chats::OpenHistory,
    open_actions: chats::OpenActions,
    /// The **MeetingChat** of the live Jitsi **Call**; in memory only, never stored.
    jitsi_meeting_chat: Option<ConversationSummary>,
    /// Numbers each Jitsi **Call**'s **MeetingChat**, so a new **Call** never shows old lines.
    jitsi_chat_seq: u64,
    live_typing_hints: HashMap<(AccountId, String), Vec<xbabel_core::TypingHint>>,
    /// The last reading per **Participant**; `None` when Teams knows no **Presence**.
    live_participant_presence: HashMap<(AccountId, String), Option<PresenceStatus>>,
    /// When a participant status was stored or last asked, and whether a live update set it.
    presence_seen: HashMap<(AccountId, String), (i64, bool)>,
    presence_clock: i64,
    /// Agreement of publishing Accounts immediately before the current Call.
    /// Lives only in the running Hub.
    presence_before_call: chats::PresenceBeforeCall,
    /// The user's Presence pick after at least one Account accepted it.
    /// Absent when the mark follows what the publishing Accounts report.
    presence_choice: Option<PresenceStatus>,
    /// The tray choice still being published in the background.
    presence_choice_round: chats::PresenceChoiceRound,
    /// Local hour captured when the current Call started ringing.
    ringing_local_hour: Option<u8>,
    /// Local hour of the last tick: a wake applies a finished inbox refresh at it, since the
    /// controller does not read the wall clock.
    last_tick_local_hour: Option<u8>,
    /// Local hour of the last stream refresh, reused by Slack paste and reauth.
    last_stream_local_hour: Option<u8>,
    incoming_offer: Option<(AccountId, xbabel_core::IncomingCallOffer)>,
    live_ports: HashMap<AccountId, u16>,
    observed_health: HashMap<AccountId, SessionHealth>,
    presence_by_account: HashMap<AccountId, PresenceStatus>,
    message_alerts: Vec<HubAlert>,
    call_cameras: Vec<xbabel_core::CameraDevice>,
    selected_camera: xbabel_core::DeviceChoice,
    call_mic_settings: xbabel_core::MicSettings,
    call_audio_devices: xbabel_core::DeviceLists,
    /// Devices last loaded for the **HubCallDevices** card. Separate from the live in-call selection.
    hub_listed_inputs: Vec<xbabel_core::AudioDevice>,
    /// Computer microphones, speakers, and cameras. Not an **Account** device list.
    computer_call_devices: Option<Box<dyn hub_call_devices::ComputerCallDeviceSource>>,
    /// The card cache was filled by a refresh that actually ran.
    hub_listed_devices_refreshed: bool,
    /// The active Call's audio devices were loaded by a refresh that succeeded.
    call_audio_refreshed: bool,
    /// The active Call's cameras were loaded by a refresh that succeeded.
    call_cameras_refreshed: bool,
    /// **DeviceCheck** is playing the saved devices. It does not occupy the **Call**.
    device_check_running: bool,
    /// The check ended because a **Call** rings; its camera waits for the answer.
    device_check_camera_kept: bool,
    /// A running **Call** refused the **DeviceCheck**. The check stays idle.
    device_check_blocked_by_call: bool,
    /// The **DeviceCheck** opened a camera. A computer with no camera leaves this closed.
    device_check_camera_open: bool,
    /// The **DeviceCheck** is playing a microphone through a speaker.
    device_check_audio_open: bool,
    /// A role whose permission the computer refused. The stored key stays.
    device_check_permission_role: Option<hub_call_devices::HubCallDeviceRole>,
    /// A role the computer reported busy. The saved device stays on the row.
    device_check_busy_role: Option<hub_call_devices::HubCallDeviceRole>,
    /// Live self-view mirror for the **Call** that is up. The saved mirror is separate.
    call_self_view_mirrored: bool,
    hub_listed_outputs: Vec<xbabel_core::AudioDevice>,
    hub_listed_cameras: Vec<xbabel_core::CameraDevice>,
    selected_audio_input: xbabel_core::DeviceChoice,
    selected_audio_output: xbabel_core::DeviceChoice,
    call_share_picker: xbabel_core::SharePicker,
    /// What the call-sound model plays and remembers across one **Call**.
    call_sounds: call_sounds::CallSounds,
    voice_messages: voice_message::VoiceMessages,
    conversation_participants: HashMap<String, Vec<xbabel_core::Participant>>,
    /// Live **Call**. Saved **HubCallDevices** and history stay outside.
    call: call::Call,
    /// Ticks left before a quit that hung up a **Call** ends the process.
    quit_after_hangup_ticks: Option<u8>,
    selected_event_id: Option<String>,
    selected_draft_id: Option<String>,
    composer_prefill: Option<ComposerPrefill>,
    event_editor_prefill: Option<EventEditorPrefill>,
    /// The event editor in the calendar's right column, `None` while it shows the inspector.
    calendar_editor: Option<catalog_calendar::CalendarEditor>,
    last_sync_epoch_secs: Option<i64>,
    last_mail_sync_epoch_secs: Option<i64>,
    /// Sources connected from an **Account** card that wait for their first fetch.
    connected_source_fetch: Vec<String>,
    /// The line on an **Account** card after connecting a source there failed.
    source_connect_failures: HashMap<AccountId, String>,
    /// The grant of each Google **Account**, read off the UI side and kept on every write.
    google_grants: google_grants::GoogleGrants,
    /// The error of each **MailSource** or **AddressBookSource** whose last fetch failed.
    last_mail_sync_errors: Vec<xbabel_mail::MailSyncError>,
    /// Which half of the running sync (calendar, mail) has not landed yet.
    hub_sync: hub_sync::HubSync,
    outlook_token_renewal: outlook_token_renewal::OutlookTokenRenewal,
    last_sync_errors: Vec<SourceSyncError>,
    /// Google **Account**s whose grant Google refused, with the sync time of that refusal.
    expired_google_sessions: HashMap<AccountId, i64>,
    person_mail_index: PersonMailIndex,
    /// Staged «Neu» form. Cancel drops it before any **AddressBookSource** write.
    #[cfg_attr(not(test), allow(dead_code))]
    new_person_draft: Option<people::NewPersonDraft>,
    person_sheet: Option<PersonSheet>,
    sip_registrar: Box<dyn SipRegistrar>,
    /// The Hub window is visible at launch. Hiding it does not end the process.
    hub_window_visible: bool,
    tray: Option<Box<dyn xbabel_core::Tray>>,
    hotkeys: Option<Box<dyn xbabel_core::Hotkeys>>,
    teams_runtime: Option<xbabel_teams::session::TeamsSessionManager>,
    teams_start_errors: HashMap<AccountId, String>,
    /// **Account**s whose start the shell launched; their take sets `teams_launch_notice`.
    teams_launches: HashSet<AccountId>,
    /// The «gestartet» notice of the last taken shell launch, for the shell, once.
    teams_launch_notice: Option<String>,
    /// The Graph access token last written to the keyring per **Account** in this run, with
    /// the key's write count right after that write. Memory only, never a file (ADR-0004 /
    /// ADR-0018).
    written_graph_tokens: HashMap<AccountId, (String, u64)>,
    #[cfg(test)]
    teams_session_probe: Option<Box<dyn session_lifecycle::TeamsSessionStatusProbe>>,
    teams_probe_status: HashMap<AccountId, session_lifecycle::TeamsProbeStatus>,
    live_teams_bridge: Option<Box<dyn session_lifecycle::LiveTeamsBridge>>,
    /// Why the reply to an **Invitation** event's organizer was not sent, per event id.
    invitation_reply_errors: HashMap<String, String>,
    /// Answers handed to the background, per event id, until their result lands.
    pending_answers: HashMap<String, RsvpStatus>,
    #[cfg_attr(not(test), allow(dead_code))]
    live_teams_rx: Option<tokio::sync::mpsc::UnboundedReceiver<session_lifecycle::LiveTeamsEvent>>,
    teams_msal_persisted: HashSet<AccountId>,
    /// Accounts whose SPA refresh token expired (`AADSTS700084`). The sign-in window stays up
    /// until a chat list succeeds, because the Teams URL still looks connected.
    teams_spa_reauth: HashSet<AccountId>,
    /// The sign-in window was opened because the browser was missing. A connected page must
    /// not close it, or the next gap starts the browser again.
    teams_browser_hold: HashSet<AccountId>,
    /// One window mode per Account. Absent means windowless.
    teams_window: HashMap<AccountId, session_lifecycle::TeamsWindow>,
    /// Accounts whose Chat / Presence / Call come from the library Provider (not page bridge).
    library_chat_accounts: HashSet<AccountId>,
    library_presence_accounts: HashSet<AccountId>,
    library_call_accounts: HashSet<AccountId>,
    /// Teams Personal **Account**s whose engine runs while their page still has the **Call**s.
    waiting_call_engines: HashSet<AccountId>,
    /// Latest **DirectoryPerson** search hits (linked **Person** ids are Hub-side only).
    directory_hits: Vec<chats::DirectorySearchHit>,
    /// **Personen**, **Neuer Chat**, and the text Chats, Calls, and the cockpit share.
    search: search::PeopleSearch,
    /// **Neuer Chat** replaces the conversation list until cancel or a started 1:1.
    neuer_chat_open: bool,
    personen_new_entry_open: bool,
    /// Local **DirectoryPerson** save and kept **Account**s. Chat and a **Call** report here.
    address_book: address_book::AddressBook,
    directory_dropdown_open: bool,
    /// **ScheduledMessage**s remembered from chatsvc (Hub does not run a send clock).
    scheduled_messages: Vec<xbabel_core::ScheduledMessage>,
    interface_language: InterfaceLanguage,
    hub_text_size: hub_text_size::HubTextSize,
    selected_settings_area: SettingsArea,
    selected_settings_field: Option<SettingsField>,
    selected_settings_account_id: Option<AccountId>,
    settings_search_query: String,
    settings_studio_pane: settings_catalog::SettingsStudioPaneMode,
    onboarding_connect_values: settings_catalog::OnboardingConnectFieldValues,
    connect_forms: settings_connect_attempt::ConnectForms,
    /// Slack Web API base. Production stays `https://slack.com/api`; tests point at mock HTTP.
    slack_api_base: String,
    /// Slack OAuth client id already available to the **Hub** (env or test). Never persisted here.
    slack_oauth_client_id: String,
    /// Slack OAuth client secret already available to the **Hub**. Never written to plain disk.
    slack_oauth_client_secret: String,
    /// Slack paste whose `auth.test` runs off the caller; take applies identity and add.
    slack_user_token_paste: Option<settings_slack::SlackUserTokenPaste>,
    /// Slack reauth whose `auth.test` runs off the caller; take replaces the secret.
    slack_reauthentication: Option<settings_slack::SlackReauthentication>,
    /// Boot probes of stored Slack secrets; take applies Offline or Connected.
    slack_boot_probes: Vec<settings_slack::SlackBootProbe>,
    pending_hub_backup_import: Option<Vec<u8>>,
    /// **Account** whose removal question is armed. Absent means nothing is armed.
    armed_account_removal: Option<AccountId>,
    /// Source whose removal question is armed. Absent means no source is armed.
    armed_source_removal: Option<String>,
    call_history: call_history::CallHistoryBook,
    pending_dial: Option<dial::PendingDial>,
    dial_notice: Option<String>,
    avatar_cache: xbabel_store::AvatarCache,
    avatar_in_flight: HashSet<String>,
    avatar_retry_after: HashMap<String, std::time::SystemTime>,
    cached_news_items: Vec<xbabel_core::NewsItem>,
    today_news_selected_category: Option<String>,
    today_news_show_all: bool,
    today_news_expanded: bool,
    news_refresh_requested: bool,
    news_sync_in_flight: bool,
}

mod address_book;
mod avatars;
mod calendar;
mod calendar_sync_removals;
mod call;
mod call_alone;
mod call_cockpit;
mod call_end;
mod call_history;
mod call_hold;
mod call_lobby;
mod call_notice;
mod call_organizer_limits;
mod call_origins;
mod call_reactions;
mod call_recording_consent;
mod call_report;
mod call_saved_devices;
mod call_share_question;
mod call_sounds;
mod call_tile_widths;
mod call_timer;
mod call_transcript;
mod call_volume;
mod catalog;
mod catalog_calendar;
mod chats;
pub(crate) use chats::has_local_line_id;
#[cfg(test)]
mod claims_match_tests;
mod connect_copy;
mod dial;
mod drafts;
mod drafts_background;
mod drafts_view;
mod event_answer;
pub use drafts_view::DraftsListHeader;
pub use event_answer::{EventAnswer, run_event_answer};
mod frame;
mod google_grants;
mod google_session;
pub use frame::TopbarLivePill;
mod held_call;
mod hub_backup;
mod hub_call_devices;
mod hub_sync;
mod hub_text_size;
mod interface_language;
mod invitation_answer;
mod invitations;
mod jitsi_meeting;
pub use jitsi_meeting::{JitsiJoinPrompt, JitsiJoinWait, jitsi_hub_account_id};
mod notification_sound;
mod outlook_token_renewal;
mod palette;
mod people;
mod people_list_view;
pub(crate) use people::neuer_chat_card::NeuerChatCardLine;
pub(crate) use people::personen_new_entry::PersonenNewEntry;
pub(crate) use people::{CallsPeoplePath, CallsPeopleRow, PersonenListEntry};
mod screen_state;
#[cfg(feature = "screenshot-fixtures")]
mod screenshot_fixture;
/// A release build has no dev fixtures: this stand-in keeps the seam (`calendar_clock`, the
/// fixture screen state names) with nothing behind it.
#[cfg(not(feature = "screenshot-fixtures"))]
#[path = "screenshot_fixture/release.rs"]
mod screenshot_fixture;
mod search;
mod secret_presence;
mod session_lifecycle;
mod settings;
mod settings_accounts;
mod settings_areas;
mod settings_catalog;
mod settings_connect;
mod settings_connect_attempt;
mod settings_connect_failure;
mod settings_connect_search;
mod settings_matrix;
mod settings_news_feeds;
mod settings_plugin;
mod settings_slack;
mod settings_studio;
mod settings_sync;
mod settings_talk;
mod settings_transcript;
mod source_connect;
mod stage;
mod start_notice;
mod startup;
mod store_failure;
mod stream;
mod stream_links;
pub(crate) mod stream_parts;
mod teams_call_engines;
mod teams_graph_tokens;
mod teams_session_health;
mod teams_session_start;
mod today;
mod today_news;
pub(crate) mod voice_message;

pub use avatars::{AvatarFetchSource, FetchedAvatarBytes, PendingAvatarFetch};
pub use calendar::CalendarStage;
pub use call_cockpit::{CockpitParticipantChip, CockpitWidgetPanel, CockpitWidgetPill};
pub use call_history::CallHistoryFilter;
pub use call_recording_consent::RecordingConsentView;
#[cfg(test)]
pub use call_sounds::CallSound;
pub use call_sounds::{CALL_SOUND_RATE, CallSoundPlayback};
#[cfg(test)]
pub(crate) use call_transcript::fixture as call_transcript_fixture;
pub use call_transcript::{CallTranscriptControl, TranscriptConsentView};
pub use call_volume::{CallVolumeView, room_sound::MeetingSound};
pub use catalog_calendar::{AgendaRow, CalendarRightColumn, EditorForm, EventInspector};
#[cfg(test)]
pub use chats::CallSharedScreenStage;
#[cfg_attr(not(test), allow(unused_imports))]
pub use chats::MessagePlacement;
pub use chats::{
    CallActions, CallAudioPopoverState, CallRemoteTile, CallStageLayout, CallStageViewModel,
    ChatTriageTab, HistoryMark, InspectorQuickAction, composer_text_on_enter,
    format_reaction_emoji, insert_code_fence, is_image_filename, summarize_adaptive_card,
};
#[cfg(test)]
pub use chats::{CallAudioDeviceOption, CallNoiseOption};
pub use chats::{CallCameraOption, CallShareToolbarState};
#[allow(unused_imports)]
pub use chats::{MessageAction, MessageActionKind, StreamBar};
pub use google_grants::read_google_grants;
pub use hub_call_devices::{ComputerCallDeviceList, ComputerCallDeviceSource, HubCallDeviceRole};
pub use hub_text_size::HubTextSize;
pub use interface_language::InterfaceLanguage;
pub use session_lifecycle::HubOpenMode;
#[allow(unused_imports)]
pub(crate) use session_lifecycle::{LiveTeamsEvent, TokioLiveTeamsBridge};
pub use settings_accounts::{
    SettingsAccountAction, SettingsAccountReauthenticationKind, SettingsAccountStatus,
};
pub use settings_areas::{
    SettingsArea, SettingsAreaEntry, SettingsField, SettingsPageShape, SettingsSearchHit,
};
#[allow(unused_imports)]
pub use settings_catalog::{
    OnboardingCatalogGroup, OnboardingConnectField, OnboardingConnectFieldId,
    OnboardingConnectFieldValues, OnboardingFieldFlags, OnboardingProviderCatalogEntry,
    OnboardingProviderGroup, OnboardingProviderKind, SettingsStudioPaneMode,
};
pub(crate) use settings_connect_attempt::ConnectAttempt;
pub use settings_news_feeds::SettingsNewsFeedRow;
pub use settings_studio::SettingsStudioCard;
pub use settings_transcript::{
    TranscriptPick, TranscriptRequestLanguage, TranscriptStartMode, TranscriptWriteMode,
};
pub use source_connect::{
    GoogleConsentGrant, GoogleConsentRequest, SourceConnectKind, SourceConnectStep,
};
pub(crate) use today::meeting_platform_label;
pub use today::{TodayEventTiming, TodaySlot, TodayStageLine, local_day_changed};
pub use today_news::{TODAY_NEWS_PAGE_CAP, fetch_news_feed_jobs};

use chats::{CallBanner, HubAlert, OpenThread, SessionUse};
use people::PersonSheet;

impl HubController {
    #[allow(dead_code)]
    pub fn boot(config: HubConfig, store: Box<dyn HubStore>) -> Result<Self, StoreError> {
        Self::boot_with_secrets(
            config,
            None,
            store,
            Box::new(InMemorySecretStore::default()),
        )
    }
    #[allow(dead_code)]
    pub fn boot_with_secrets(
        config: HubConfig,
        config_path: Option<PathBuf>,
        store: Box<dyn HubStore>,
        secrets: Box<dyn SecretStore>,
    ) -> Result<Self, StoreError> {
        Self::boot_with_stage(
            config,
            config_path,
            store,
            secrets,
            Box::new(NoopStageController),
        )
    }
    pub fn boot_with_stage(
        config: HubConfig,
        config_path: Option<PathBuf>,
        store: Box<dyn HubStore>,
        secrets: Box<dyn SecretStore>,
        stage: Box<dyn MeetingStageController>,
    ) -> Result<Self, StoreError> {
        let cached_events = store.list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        let cached_conversations = store.list_conversations()?;
        let stored_transcripts = xbabel_store::TranscriptStore::list_transcripts(&*store)?;
        let call_transcripts = call_transcript::CallTranscripts::new(stored_transcripts);
        let older_pages_complete = store
            .list_finished_conversation_archive_walks()?
            .into_iter()
            .collect();
        let mut conversation_pages_listed = HashMap::new();
        for chat in &cached_conversations {
            conversation_pages_listed
                .entry(chat.account_id.clone())
                .or_insert(1);
        }
        let cached_channels = store.list_channels()?;
        let stored_calls = store.list_call_history()?;
        let local_people = store.list_local_people()?;
        let cached_news_items = store.list_news_items()?;
        let hub_text_size = config.hub_text_size;
        let mut hub = Self {
            config,
            config_path,
            transcript_models: settings_transcript::TranscriptModels::new(),
            transcript_keeping: Default::default(),
            call_transcripts,
            store,
            secrets: secret_presence::PresenceCachedSecrets::new(secrets),
            stage,
            active_stage: None,
            jitsi_fallback: None,
            jitsi_wait: None,
            jitsi_password_sent: false,
            jitsi_retry_at: None,
            meeting_notice: None,
            start_problems: Vec::new(),
            store_failure: std::cell::Cell::new(None),
            call_participant_marks: None,
            call_lobby: None,
            call_lobby_wait: None,
            call_lobby_failure: None,
            call_share_question: None,
            call_presented_content: None,
            call_hold: None,
            call_hold_failure: None,
            call_notice: None,
            call_volume: None,
            call_timer: None,
            call_alone: None,
            call_turned_off: None,
            participant_origins: HashMap::new(),
            held_call: None,
            call_recording_consent: None,
            call_recording_consent_failure: None,
            call_recording_running: None,
            call_audio_sample: None,
            call_report: None,
            autostart_target: None,
            message_actions: Default::default(),
            call_reactions: Default::default(),
            reminders: ReminderScheduler::default(),
            pending_reminders: Vec::new(),
            section: HubSection::Today,
            context_filter: ContextFilter::All,
            calendar_view: CalendarView::Week,
            anchor_date: Local::now().date_naive(),
            time_grid_opening: 0,
            hidden_calendar_sources: HashSet::new(),
            cached_events,
            cached_conversations,
            chat_triage_tab: chats::ChatTriageTab::All,
            groups_triage_tab: chats::ChatTriageTab::All,
            channels_triage_tab: chats::ChatTriageTab::All,
            stream: stream::Stream::new(),
            selected_conversation_id: None,
            selected_conversation_account: None,
            unopened_step: None,
            context_inspector_open: true,
            screen_state_docked: None,
            screen_state_applying: false,
            pending_palette_query: None,
            #[cfg(feature = "screenshot-fixtures")]
            calendar_clock_pin: None,
            #[cfg(feature = "screenshot-fixtures")]
            dev_fixture_account: None,
            conversation_pages_listed,
            older_pages_pending: HashSet::new(),
            older_pages_complete,
            newest_page_ids: HashMap::new(),
            archive_recheck_due: HashMap::new(),
            list_ticks: 0,
            archive_seen: HashMap::new(),
            archive_walks: HashMap::new(),
            cached_channels,
            chat_providers: Vec::new(),
            retired_chat_providers: Vec::new(),
            blocking_chat_reads: HashMap::new(),
            call_providers: Vec::new(),
            presence_providers: Vec::new(),
            chat_error: None,
            directory_search_error: None,
            status_error_origin: chats::StatusErrorOrigin::default(),
            babelfish: Default::default(),
            open_thread: None,
            live_conversation_lines: HashMap::new(),
            call_chat_history: chats::CallChatHistory::default(),
            open_slack_refresh: chats::OpenSlackRefresh::default(),
            open_read_receipts: chats::OpenReadReceipts::default(),
            pending_sends: chats::PendingSends::default(),
            open_history: chats::OpenHistory::default(),
            open_actions: chats::OpenActions::default(),
            jitsi_meeting_chat: None,
            jitsi_chat_seq: 0,
            live_typing_hints: HashMap::new(),
            live_participant_presence: HashMap::new(),
            presence_seen: HashMap::new(),
            presence_clock: 0,
            presence_before_call: chats::PresenceBeforeCall::NoCall,
            presence_choice: None,
            presence_choice_round: chats::PresenceChoiceRound::default(),
            ringing_local_hour: None,
            last_tick_local_hour: None,
            last_stream_local_hour: None,
            incoming_offer: None,
            live_ports: HashMap::new(),
            observed_health: HashMap::new(),
            presence_by_account: HashMap::new(),
            message_alerts: Vec::new(),
            call_cameras: Vec::new(),
            selected_camera: xbabel_core::DeviceChoice::SystemDefault,
            call_mic_settings: xbabel_core::MicSettings::default(),
            call_audio_devices: xbabel_core::DeviceLists::default(),
            hub_listed_inputs: Vec::new(),
            computer_call_devices: None,
            hub_listed_devices_refreshed: false,
            call_audio_refreshed: false,
            call_cameras_refreshed: false,
            device_check_running: false,
            device_check_camera_kept: false,
            device_check_blocked_by_call: false,
            device_check_camera_open: false,
            device_check_audio_open: false,
            device_check_permission_role: None,
            device_check_busy_role: None,
            call_self_view_mirrored: true,
            hub_listed_outputs: Vec::new(),
            hub_listed_cameras: Vec::new(),
            selected_audio_input: xbabel_core::DeviceChoice::SystemDefault,
            selected_audio_output: xbabel_core::DeviceChoice::SystemDefault,
            call_share_picker: xbabel_core::SharePicker::List,
            call_sounds: call_sounds::CallSounds::default(),
            voice_messages: Default::default(),
            conversation_participants: HashMap::new(),
            call: call::Call::new(),
            quit_after_hangup_ticks: None,
            selected_event_id: None,
            selected_draft_id: None,
            composer_prefill: None,
            event_editor_prefill: None,
            calendar_editor: None,
            last_sync_epoch_secs: None,
            last_mail_sync_epoch_secs: None,
            connected_source_fetch: Vec::new(),
            source_connect_failures: HashMap::new(),
            google_grants: google_grants::GoogleGrants::default(),
            last_mail_sync_errors: Vec::new(),
            hub_sync: hub_sync::HubSync::default(),
            outlook_token_renewal: outlook_token_renewal::OutlookTokenRenewal::default(),
            last_sync_errors: Vec::new(),
            expired_google_sessions: HashMap::new(),
            person_mail_index: PersonMailIndex::default(),
            new_person_draft: None,
            person_sheet: None,
            sip_registrar: Box::new(FakeSipRegistrar::default()),
            hub_window_visible: true,
            tray: None,
            hotkeys: None,
            teams_runtime: None,
            teams_start_errors: HashMap::new(),
            teams_launches: HashSet::new(),
            teams_launch_notice: None,
            written_graph_tokens: HashMap::new(),
            #[cfg(test)]
            teams_session_probe: None,
            teams_probe_status: HashMap::new(),
            live_teams_bridge: None,
            invitation_reply_errors: HashMap::new(),
            pending_answers: HashMap::new(),
            live_teams_rx: None,
            teams_msal_persisted: HashSet::new(),
            teams_spa_reauth: HashSet::new(),
            teams_browser_hold: HashSet::new(),
            teams_window: HashMap::new(),
            library_chat_accounts: HashSet::new(),
            library_presence_accounts: HashSet::new(),
            library_call_accounts: HashSet::new(),
            waiting_call_engines: HashSet::new(),
            directory_hits: Vec::new(),
            search: search::PeopleSearch::new(),
            neuer_chat_open: false,
            personen_new_entry_open: false,
            address_book: address_book::AddressBook::holding(Vec::new()),
            directory_dropdown_open: false,
            scheduled_messages: Vec::new(),
            interface_language: InterfaceLanguage::German,
            hub_text_size,
            selected_settings_area: SettingsArea::Accounts,
            selected_settings_field: None,
            selected_settings_account_id: None,
            settings_search_query: String::new(),
            settings_studio_pane: settings_catalog::SettingsStudioPaneMode::AddProviderCatalog(
                settings_catalog::OnboardingProviderKind::TeamsOrg,
            ),
            onboarding_connect_values: settings_catalog::OnboardingConnectFieldValues::default(),
            connect_forms: Default::default(),
            slack_api_base: "https://slack.com/api".into(),
            slack_oauth_client_id: std::env::var("XBABEL_SLACK_CLIENT_ID").unwrap_or_default(),
            slack_oauth_client_secret: std::env::var("XBABEL_SLACK_CLIENT_SECRET")
                .unwrap_or_default(),
            slack_user_token_paste: None,
            slack_reauthentication: None,
            slack_boot_probes: Vec::new(),
            pending_hub_backup_import: None,
            armed_account_removal: None,
            armed_source_removal: None,
            call_history: call_history::CallHistoryBook::default(),
            pending_dial: None,
            dial_notice: None,
            avatar_cache: avatars::default_avatar_cache(),
            avatar_in_flight: HashSet::new(),
            avatar_retry_after: HashMap::new(),
            cached_news_items,
            today_news_selected_category: None,
            today_news_show_all: false,
            today_news_expanded: false,
            news_refresh_requested: false,
            news_sync_in_flight: false,
        };
        hub.restore_stored_call_history(stored_calls);
        hub.restore_local_people(local_people);
        hub.config.call_cockpit.normalize();
        hub.restore_persisted_chat_providers()?;
        hub.settings_studio_pane = hub.initial_settings_studio_pane();
        hub.section = hub.hub_launch_section();
        Ok(hub)
    }
    pub fn config(&self) -> &HubConfig {
        &self.config
    }
    pub fn secrets(&self) -> &dyn SecretStore {
        &self.secrets
    }
    #[cfg(test)]
    pub fn secrets_mut(&mut self) -> &mut dyn SecretStore {
        &mut self.secrets
    }
    pub fn section(&self) -> HubSection {
        self.section
    }
    /// A rail click: shows the section and saves it as the launch section.
    pub fn set_section(&mut self, section: HubSection) {
        self.show_section(section);
        if !self.screen_state_applying {
            let _ = self.set_hub_launch_section(section);
        }
    }

    /// Shows the section and saves nothing. Screen states open sections this way.
    pub(crate) fn show_section(&mut self, section: HubSection) {
        self.snapshot_active_icon_open();
        if self.section != section
            && (self.section == HubSection::Today || section == HubSection::Today)
        {
            self.selected_event_id = None;
        }
        if section != HubSection::Settings {
            self.stop_device_check();
        }
        if self.section != section {
            self.drop_delete_question();
        }
        self.section = section;
        self.stream.set_icon(section);
        self.publish_active_icon_open();
    }
    fn rail_hover_name(&self, section: HubSection) -> &'static str {
        match (self.interface_language, section) {
            (InterfaceLanguage::German, HubSection::Today) => "Heute",
            (InterfaceLanguage::English, HubSection::Today) => "Today",
            (InterfaceLanguage::German, HubSection::Calendar) => "Kalender",
            (InterfaceLanguage::English, HubSection::Calendar) => "Calendar",
            (_, HubSection::Chats) => "Chats",
            (InterfaceLanguage::German, HubSection::Groups) => "Gruppen",
            (InterfaceLanguage::English, HubSection::Groups) => "Groups",
            (InterfaceLanguage::German, HubSection::Channels) => "Kanäle",
            (InterfaceLanguage::English, HubSection::Channels) => "Channels",
            (InterfaceLanguage::German, HubSection::Personen) => "Personen",
            (InterfaceLanguage::English, HubSection::Personen) => "People",
            (_, HubSection::Calls) => "Calls",
            (InterfaceLanguage::German, HubSection::Drafts) => "Entwürfe",
            (InterfaceLanguage::English, HubSection::Drafts) => "Drafts",
            (InterfaceLanguage::German, HubSection::Settings) => "Einstellungen",
            (InterfaceLanguage::English, HubSection::Settings) => "Settings",
        }
    }

    pub fn area_rail(&self) -> Vec<RailEntry> {
        let rows_badge = |section| u32::try_from(self.unread_rows_in(section)).unwrap_or(u32::MAX);
        let chats_unread = rows_badge(HubSection::Chats);
        let groups_unread = rows_badge(HubSection::Groups);
        let channels_unread = rows_badge(HubSection::Channels);
        let pending_drafts = self.drafts_badge_count().unwrap_or(0) as u32;
        [
            ("nav-today", RailIcon::Today, HubSection::Today, '1'),
            ("nav-cal", RailIcon::Calendar, HubSection::Calendar, '2'),
            ("nav-chats", RailIcon::Chats, HubSection::Chats, '3'),
            ("nav-groups", RailIcon::Groups, HubSection::Groups, '4'),
            (
                "nav-channels",
                RailIcon::Channels,
                HubSection::Channels,
                '5',
            ),
            (
                "nav-personen",
                RailIcon::Personen,
                HubSection::Personen,
                '6',
            ),
            ("nav-calls", RailIcon::Calls, HubSection::Calls, '7'),
            ("nav-drafts", RailIcon::Drafts, HubSection::Drafts, '8'),
            (
                "nav-settings",
                RailIcon::Settings,
                HubSection::Settings,
                '9',
            ),
        ]
        .into_iter()
        .map(|(id, icon, section, shortcut_digit)| RailEntry {
            id,
            icon,
            hover_name: self.rail_hover_name(section).to_string(),
            paints_text_label: false,
            section,
            shortcut_digit,
            unread_count: match section {
                HubSection::Chats if chats_unread > 0 => Some(chats_unread),
                HubSection::Groups if groups_unread > 0 => Some(groups_unread),
                HubSection::Channels if channels_unread > 0 => Some(channels_unread),
                HubSection::Drafts if pending_drafts > 0 => Some(pending_drafts),
                _ => None,
            },
        })
        .collect()
    }
    pub fn context_filter(&self) -> ContextFilter {
        self.context_filter
    }

    /// Context filter on the title bar: All, Work, Personal.
    pub fn title_bar_context_filters(&self) -> [ContextFilter; 3] {
        [
            ContextFilter::All,
            ContextFilter::Work,
            ContextFilter::Personal,
        ]
    }
    pub fn set_context_filter(&mut self, filter: ContextFilter) {
        self.snapshot_active_icon_open();
        self.context_filter = filter;
        self.stream.set_context(filter);
        let still_visible = self
            .selected_event_id
            .as_deref()
            .is_some_and(|id| self.visible_events().iter().any(|ev| ev.id == id));
        if !still_visible {
            self.selected_event_id = None;
        }
        self.publish_active_icon_open();
    }
    fn refresh_from_store(&mut self) -> Result<(), StoreError> {
        self.cached_events = self
            .store
            .list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        Ok(())
    }
    /// Writes the configuration. A failed write is recorded like a failed cache write and
    /// still returned, so the caller can show it where the change was made.
    fn persist_config(&self) -> Result<(), StoreError> {
        if let Some(path) = &self.config_path {
            save_config(path, &self.config)
                .inspect_err(|err| self.note_failed_write("save_config", err))?;
        }
        Ok(())
    }
}

fn event_to_palette_item(hub: &HubController, ev: &UnifiedEvent) -> PaletteItem {
    PaletteItem::Event {
        event_id: ev.id.clone(),
        title: ev.title.clone(),
        subtitle: format_palette_subtitle(hub, ev),
        has_meeting_link: !ev.meeting_links.is_empty(),
    }
}

fn event_local_date(ev: &UnifiedEvent) -> Option<NaiveDate> {
    if let Some(day_str) = &ev.all_day_date
        && let Ok(date) = NaiveDate::parse_from_str(day_str, "%Y-%m-%d")
    {
        return Some(date);
    }
    DateTime::from_timestamp(ev.start_epoch_secs, 0).map(|dt| dt.with_timezone(&Local).date_naive())
}

fn format_palette_subtitle(hub: &HubController, ev: &UnifiedEvent) -> String {
    if let Some(day) = &ev.all_day_date {
        return hub.calendar_all_day_dated(day);
    }
    let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| hub.visible_local_stamp(dt.with_timezone(&Local)))
        .unwrap_or_else(|| ev.start_epoch_secs.to_string());
    let end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.end_epoch_secs.to_string());
    format!("{start}–{end}")
}

#[cfg(test)]
mod tests;
