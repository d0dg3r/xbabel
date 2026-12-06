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
    SourceSyncError, SyncReport, caldav_secret_key, rsvp_on_source, sync_calendar_sources,
    write_event_to_source, write_google_event_to_source, write_outlook_event_to_source,
};
pub(crate) use xbabel_core::{
    AccountId, AddressBookProvider, CONVERSATION_ARCHIVE_PAGE_CAP, CalendarSourceKind,
    CallProvider, CallState, ChannelSummary, ChatLine, ChatProvider, ContextFilter, ContextKind,
    ConversationKind, ConversationSummary, MeetingLink, MeetingPlatform, PersonMailIndex,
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
    store: Box<dyn HubStore>,
    secrets: Box<dyn SecretStore>,
    stage: Box<dyn MeetingStageController>,
    active_stage: Option<ActiveStageInfo>,
    reminders: ReminderScheduler,
    pending_reminders: Vec<DueReminder>,
    section: HubSection,
    context_filter: ContextFilter,
    calendar_view: CalendarView,
    anchor_date: NaiveDate,
    cached_events: Vec<UnifiedEvent>,
    cached_conversations: Vec<ConversationSummary>,
    chat_triage_tab: chats::ChatTriageTab,
    groups_triage_tab: chats::ChatTriageTab,
    /// Three remembered opens, three filters, and the active rail icon and **Context**.
    stream: stream::Stream,
    selected_conversation_id: Option<String>,
    selected_conversation_account: Option<AccountId>,
    context_inspector_open: bool,
    /// Archive pages already listed per Account. Page 1 is the sync snapshot.
    conversation_pages_listed: HashMap<AccountId, u32>,
    /// Org accounts whose older pages are still arriving after the newest page.
    older_pages_pending: HashSet<AccountId>,
    /// Org accounts whose older pages have already been walked.
    older_pages_complete: HashSet<AccountId>,
    cached_channels: Vec<ChannelSummary>,
    chat_providers: Vec<Box<dyn ChatProvider>>,
    call_providers: Vec<Box<dyn CallProvider>>,
    presence_providers: Vec<Box<dyn PresenceProvider>>,
    chat_error: Option<String>,
    directory_search_error: Option<String>,
    open_thread: Option<OpenThread>,
    live_conversation_lines: HashMap<String, Vec<ChatLine>>,
    live_typing_hints: HashMap<String, Vec<xbabel_core::TypingHint>>,
    live_participant_presence: HashMap<(AccountId, String), PresenceStatus>,
    /// When a participant status was stored, and whether a live update set it.
    presence_seen: HashMap<(AccountId, String), (i64, bool)>,
    presence_clock: i64,
    /// Agreement of publishing Accounts immediately before the current Call.
    /// Lives only in the running Hub.
    presence_before_call: chats::PresenceBeforeCall,
    /// The user's Presence pick after at least one Account accepted it.
    /// Absent when the mark follows what the publishing Accounts report.
    presence_choice: Option<PresenceStatus>,
    /// Local hour captured when the current Call started ringing.
    ringing_local_hour: Option<u8>,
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
    /// Tone the start/poll path queued for the saved speaker. No sound card.
    queued_ringtone: Option<chats::CallRingtone>,
    conversation_participants: HashMap<String, Vec<xbabel_core::Participant>>,
    /// Live **Call**. Saved **HubCallDevices** and history stay outside.
    call: call::Call,
    selected_event_id: Option<String>,
    selected_draft_id: Option<String>,
    composer_prefill: Option<ComposerPrefill>,
    event_editor_prefill: Option<EventEditorPrefill>,
    last_sync_epoch_secs: Option<i64>,
    last_mail_sync_epoch_secs: Option<i64>,
    last_sync_errors: Vec<SourceSyncError>,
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
    teams_graph_probe: Option<Box<dyn session_lifecycle::TeamsGraphProbe>>,
    teams_session_probe: Option<Box<dyn session_lifecycle::TeamsSessionStatusProbe>>,
    teams_probe_status: HashMap<AccountId, session_lifecycle::TeamsProbeStatus>,
    live_teams_bridge: Option<Box<dyn session_lifecycle::LiveTeamsBridge>>,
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
    /// Latest **DirectoryPerson** search hits (linked **Person** ids are Hub-side only).
    directory_hits: Vec<chats::DirectorySearchHit>,
    /// **Personen**, **Neuer Chat**, and the text Chats, Calls, and the cockpit share.
    search: search::PeopleSearch,
    /// **Neuer Chat** replaces the conversation list until cancel or a started 1:1.
    neuer_chat_open: bool,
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
    pending_hub_backup_import: Option<Vec<u8>>,
    /// **Account** whose removal question is armed. Absent means nothing is armed.
    armed_account_removal: Option<AccountId>,
    /// Source whose removal question is armed. Absent means no source is armed.
    armed_source_removal: Option<String>,
    call_history: call_history::CallHistoryBook,
    pending_dial: Option<dial::PendingDial>,
    dial_notice: Option<String>,
}

mod address_book;
mod calendar;
mod call;
mod call_cockpit;
mod call_history;
mod catalog;
mod catalog_calendar;
mod chats;
mod connect_copy;
mod dial;
mod drafts;
mod frame;
pub use frame::TopbarLivePill;
mod hub_backup;
mod hub_call_devices;
mod hub_text_size;
mod interface_language;
mod notification_sound;
mod palette;
mod people;
pub(crate) use people::{CallsPeoplePath, CallsPeopleRow, NeuerChatRow, PersonenListEntry};
mod search;
mod session_lifecycle;
mod settings;
mod settings_accounts;
mod settings_areas;
mod settings_catalog;
mod settings_studio;
mod settings_sync;
mod stage;
mod startup;
mod stream;
mod today;

pub use calendar::CalendarStage;
pub use call_cockpit::{CockpitParticipantChip, CockpitWidgetPanel, CockpitWidgetPill};
pub use call_history::CallHistoryFilter;
#[cfg(test)]
pub use chats::CallNoiseOption;
#[cfg_attr(not(test), allow(unused_imports))]
pub use chats::MessagePlacement;
pub use chats::{
    CallActions, CallAudioPopoverState, CallStageLayout, CallStageViewModel, ChatTriageTab,
    InspectorQuickAction, composer_text_on_enter, format_reaction_emoji, insert_code_fence,
    is_image_filename, summarize_adaptive_card,
};
#[cfg(test)]
pub use chats::{CallRemoteTile, CallSharedScreenStage};
pub use hub_call_devices::{ComputerCallDeviceList, ComputerCallDeviceSource, HubCallDeviceRole};
pub use hub_text_size::HubTextSize;
pub use interface_language::InterfaceLanguage;
pub use session_lifecycle::{CdpGraphProbe, HubOpenMode};
#[allow(unused_imports)]
pub(crate) use session_lifecycle::{LiveTeamsEvent, TokioLiveTeamsBridge};
pub use settings_accounts::{SettingsAccountAction, SettingsAccountStatus};
pub use settings_areas::{SettingsArea, SettingsAreaEntry, SettingsField, SettingsPageShape};
#[allow(unused_imports)]
pub use settings_catalog::{
    OnboardingFieldFlags, OnboardingProviderCatalogEntry, OnboardingProviderKind,
    SettingsStudioPaneMode,
};
pub use settings_studio::SettingsStudioCard;
pub use today::{TodayEventTiming, TodaySlot, TodayStageLine, local_day_changed};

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
        let hub_text_size = config.hub_text_size;
        let mut hub = Self {
            config,
            config_path,
            store,
            secrets,
            stage,
            active_stage: None,
            reminders: ReminderScheduler::default(),
            pending_reminders: Vec::new(),
            section: HubSection::Today,
            context_filter: ContextFilter::All,
            calendar_view: CalendarView::Week,
            anchor_date: Local::now().date_naive(),
            cached_events,
            cached_conversations,
            chat_triage_tab: chats::ChatTriageTab::All,
            groups_triage_tab: chats::ChatTriageTab::All,
            stream: stream::Stream::new(),
            selected_conversation_id: None,
            selected_conversation_account: None,
            context_inspector_open: true,
            conversation_pages_listed,
            older_pages_pending: HashSet::new(),
            older_pages_complete,
            cached_channels,
            chat_providers: Vec::new(),
            call_providers: Vec::new(),
            presence_providers: Vec::new(),
            chat_error: None,
            directory_search_error: None,
            open_thread: None,
            live_conversation_lines: HashMap::new(),
            live_typing_hints: HashMap::new(),
            live_participant_presence: HashMap::new(),
            presence_seen: HashMap::new(),
            presence_clock: 0,
            presence_before_call: chats::PresenceBeforeCall::NoCall,
            presence_choice: None,
            ringing_local_hour: None,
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
            queued_ringtone: None,
            conversation_participants: HashMap::new(),
            call: call::Call::new(),
            selected_event_id: None,
            selected_draft_id: None,
            composer_prefill: None,
            event_editor_prefill: None,
            last_sync_epoch_secs: None,
            last_mail_sync_epoch_secs: None,
            last_sync_errors: Vec::new(),
            person_mail_index: PersonMailIndex::default(),
            new_person_draft: None,
            person_sheet: None,
            sip_registrar: Box::new(FakeSipRegistrar::default()),
            hub_window_visible: true,
            tray: None,
            hotkeys: None,
            teams_runtime: None,
            teams_start_errors: HashMap::new(),
            teams_graph_probe: None,
            teams_session_probe: None,
            teams_probe_status: HashMap::new(),
            live_teams_bridge: None,
            live_teams_rx: None,
            teams_msal_persisted: HashSet::new(),
            teams_spa_reauth: HashSet::new(),
            teams_browser_hold: HashSet::new(),
            teams_window: HashMap::new(),
            library_chat_accounts: HashSet::new(),
            library_presence_accounts: HashSet::new(),
            library_call_accounts: HashSet::new(),
            directory_hits: Vec::new(),
            search: search::PeopleSearch::new(),
            neuer_chat_open: false,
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
            pending_hub_backup_import: None,
            armed_account_removal: None,
            armed_source_removal: None,
            call_history: call_history::CallHistoryBook::default(),
            pending_dial: None,
            dial_notice: None,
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
        &*self.secrets
    }
    pub fn secrets_mut(&mut self) -> &mut dyn SecretStore {
        &mut *self.secrets
    }
    pub fn section(&self) -> HubSection {
        self.section
    }
    pub fn set_section(&mut self, section: HubSection) {
        self.snapshot_active_icon_open();
        if self.section != section
            && (self.section == HubSection::Today || section == HubSection::Today)
        {
            self.selected_event_id = None;
        }
        if section != HubSection::Settings {
            self.stop_device_check();
        }
        self.section = section;
        self.stream.set_icon(section);
        let _ = self.set_hub_launch_section(section);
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
        let chats_unread =
            self.stream
                .unread_sum(HubSection::Chats, self.visible_conversations(), &[]);
        let groups_unread =
            self.stream
                .unread_sum(HubSection::Groups, self.visible_conversations(), &[]);
        let channel_unreads: Vec<(ContextKind, u32)> = self
            .cached_channels
            .iter()
            .map(|channel| {
                (
                    self.context_of_account(&channel.account_id),
                    channel.unread_count,
                )
            })
            .collect();
        let channels_unread =
            self.stream
                .unread_sum(HubSection::Channels, std::iter::empty(), &channel_unreads);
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
    fn persist_config(&self) -> Result<(), StoreError> {
        if let Some(path) = &self.config_path {
            save_config(path, &self.config)?;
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
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use xbabel_core::{
        AccountId, CalendarSourceKind, ContextFilter, ContextKind, ProviderKind, UnifiedEvent,
    };
    use xbabel_store::{AccountConfig, CalendarSourceConfig, HubConfig, HubStore, SqliteHubStore};

    #[test]
    fn fresh_hub_opens_on_today() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn title_bar_keeps_context_filter_all_work_and_personal() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.title_bar_context_filters(),
            [
                ContextFilter::All,
                ContextFilter::Work,
                ContextFilter::Personal,
            ]
        );
    }

    #[test]
    fn hub_reports_the_six_icon_rail_sections_in_order() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let sections: Vec<HubSection> = hub
            .area_rail()
            .into_iter()
            .map(|entry| entry.section)
            .collect();
        assert_eq!(
            sections,
            vec![
                HubSection::Today,
                HubSection::Calendar,
                HubSection::Chats,
                HubSection::Groups,
                HubSection::Channels,
                HubSection::Personen,
                HubSection::Calls,
                HubSection::Drafts,
                HubSection::Settings,
            ]
        );
    }

    #[test]
    fn icon_rail_entry_exposes_an_icon_and_a_hover_name() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let rows: Vec<(HubSection, RailIcon, String, bool)> = hub
            .area_rail()
            .into_iter()
            .map(|entry| {
                (
                    entry.section,
                    entry.icon,
                    entry.hover_name,
                    entry.paints_text_label,
                )
            })
            .collect();
        assert_eq!(
            rows,
            vec![
                (
                    HubSection::Today,
                    RailIcon::Today,
                    "Heute".to_string(),
                    false
                ),
                (
                    HubSection::Calendar,
                    RailIcon::Calendar,
                    "Kalender".to_string(),
                    false,
                ),
                (
                    HubSection::Chats,
                    RailIcon::Chats,
                    "Chats".to_string(),
                    false
                ),
                (
                    HubSection::Groups,
                    RailIcon::Groups,
                    "Gruppen".to_string(),
                    false
                ),
                (
                    HubSection::Channels,
                    RailIcon::Channels,
                    "Kanäle".to_string(),
                    false
                ),
                (
                    HubSection::Personen,
                    RailIcon::Personen,
                    "Personen".to_string(),
                    false
                ),
                (
                    HubSection::Calls,
                    RailIcon::Calls,
                    "Calls".to_string(),
                    false
                ),
                (
                    HubSection::Drafts,
                    RailIcon::Drafts,
                    "Entwürfe".to_string(),
                    false,
                ),
                (
                    HubSection::Settings,
                    RailIcon::Settings,
                    "Einstellungen".to_string(),
                    false,
                ),
            ]
        );
    }

    #[test]
    fn chats_unread_sum_is_direct_and_bot_in_the_active_context() {
        use xbabel_core::ConversationKind;

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_conversations.push(chat_summary(
            "ada",
            "work",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            2,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "bot",
            "work",
            ContextKind::Work,
            ConversationKind::Bot,
            "Bot",
            1,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "family",
            "work",
            ContextKind::Work,
            ConversationKind::Group,
            "Family",
            9,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "home",
            "personal",
            ContextKind::Personal,
            ConversationKind::Direct,
            "Home",
            4,
            "",
        ));
        hub.set_context_filter(ContextFilter::Work);
        let channels: &[(ContextKind, u32)] = &[];

        assert_eq!(
            hub.stream
                .unread_sum(HubSection::Chats, &hub.cached_conversations, channels),
            3
        );
    }

    #[test]
    fn chats_badge_sums_unread_on_its_rows_in_the_active_context() {
        use xbabel_core::{ConversationKind, ConversationSummary};

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let account = AccountId("work".into());
        let chat = |id: &str, context, kind, unread| ConversationSummary {
            id: id.into(),
            account_id: account.clone(),
            context,
            kind,
            title: id.into(),
            unread_count: unread,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.cached_conversations
            .push(chat("ada", ContextKind::Work, ConversationKind::Direct, 2));
        hub.cached_conversations
            .push(chat("bot", ContextKind::Work, ConversationKind::Bot, 1));
        hub.cached_conversations.push(chat(
            "family",
            ContextKind::Work,
            ConversationKind::Group,
            9,
        ));
        hub.cached_conversations.push(chat(
            "home",
            ContextKind::Personal,
            ConversationKind::Direct,
            4,
        ));
        hub.set_context_filter(ContextFilter::Work);

        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.unread_count, Some(3));
    }

    #[test]
    fn groups_unread_sum_is_group_and_meeting_chat_in_the_active_context() {
        use xbabel_core::ConversationKind;

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_conversations.push(chat_summary(
            "family",
            "work",
            ContextKind::Work,
            ConversationKind::Group,
            "Family",
            2,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "sprint",
            "work",
            ContextKind::Work,
            ConversationKind::MeetingChat,
            "Sprint",
            3,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "ada",
            "work",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            8,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "home",
            "personal",
            ContextKind::Personal,
            ConversationKind::Group,
            "Home",
            4,
            "",
        ));
        hub.set_context_filter(ContextFilter::Work);
        let channels: &[(ContextKind, u32)] = &[];

        assert_eq!(
            hub.stream
                .unread_sum(HubSection::Groups, &hub.cached_conversations, channels),
            5
        );
    }

    #[test]
    fn groups_badge_sums_unread_on_its_rows_in_the_active_context() {
        use xbabel_core::{ConversationKind, ConversationSummary};

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let account = AccountId("work".into());
        let chat = |id: &str, context, kind, unread| ConversationSummary {
            id: id.into(),
            account_id: account.clone(),
            context,
            kind,
            title: id.into(),
            unread_count: unread,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.cached_conversations.push(chat(
            "family",
            ContextKind::Work,
            ConversationKind::Group,
            2,
        ));
        hub.cached_conversations.push(chat(
            "sprint",
            ContextKind::Work,
            ConversationKind::MeetingChat,
            3,
        ));
        hub.cached_conversations
            .push(chat("ada", ContextKind::Work, ConversationKind::Direct, 8));
        hub.cached_conversations.push(chat(
            "home",
            ContextKind::Personal,
            ConversationKind::Group,
            4,
        ));
        hub.set_context_filter(ContextFilter::Work);

        let groups = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Groups)
            .expect("groups rail");
        assert_eq!(groups.unread_count, Some(5));
    }

    #[test]
    fn channels_unread_sum_follows_the_active_context() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let channels = [
            (ContextKind::Work, 2u32),
            (ContextKind::Work, 3),
            (ContextKind::Personal, 9),
        ];

        assert_eq!(
            hub.stream.unread_sum(
                HubSection::Channels,
                &[] as &[ConversationSummary],
                &channels
            ),
            5
        );
    }

    #[test]
    fn tray_unread_rows_add_conversations_and_channels_across_every_context() {
        use xbabel_core::ChannelSummary;

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        hub.cached_conversations.push(chat_summary(
            "ada",
            "work",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            4,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "mia",
            "personal",
            ContextKind::Personal,
            ConversationKind::Direct,
            "Mia",
            100,
            "",
        ));
        hub.cached_conversations.push(chat_summary(
            "bob",
            "work",
            ContextKind::Work,
            ConversationKind::Direct,
            "Bob",
            0,
            "",
        ));
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: AccountId("work".into()),
            title: "ops".into(),
            unread_count: 2,
            latest_line: String::new(),
        });
        hub.cached_channels.push(ChannelSummary {
            id: "family".into(),
            account_id: AccountId("personal".into()),
            title: "family".into(),
            unread_count: 0,
            latest_line: String::new(),
        });

        assert_eq!(
            hub.stream
                .tray_unread_rows(&hub.cached_conversations, &hub.cached_channels),
            3
        );
    }

    #[test]
    fn channels_badge_sums_unread_in_the_active_context() {
        use xbabel_core::ChannelSummary;

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let work = AccountId("work".into());
        let personal = AccountId("personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let channel = |account: &AccountId, id: &str, unread| ChannelSummary {
            id: id.into(),
            account_id: account.clone(),
            title: id.into(),
            unread_count: unread,
            latest_line: String::new(),
        };
        hub.cached_channels.push(channel(&work, "ops", 2));
        hub.cached_channels.push(channel(&work, "eng", 3));
        hub.cached_channels.push(channel(&personal, "family", 9));
        hub.set_context_filter(ContextFilter::Work);

        let channels = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Channels)
            .expect("channels rail");
        assert_eq!(channels.unread_count, Some(5));
    }

    #[test]
    fn channels_badge_is_absent_when_its_unread_sum_is_zero() {
        use xbabel_core::ChannelSummary;

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: AccountId("work".into()),
            title: "Ops".into(),
            unread_count: 0,
            latest_line: String::new(),
        });

        let channels = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Channels)
            .expect("channels rail");
        assert_eq!(channels.unread_count, None);
    }

    #[test]
    fn channels_icon_stays_when_the_active_context_has_no_channel() {
        use xbabel_core::ChannelSummary;

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let work = AccountId("work".into());
        let personal = AccountId("personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal,
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: work,
            title: "Ops".into(),
            unread_count: 4,
            latest_line: String::new(),
        });
        hub.set_context_filter(ContextFilter::Personal);

        let channels = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Channels)
            .expect("channels rail");
        assert_eq!(channels.unread_count, None);
    }

    #[test]
    fn groups_badge_is_absent_when_its_unread_sum_is_zero() {
        use xbabel_core::{ConversationKind, ConversationSummary};

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "family".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Family".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });

        let groups = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Groups)
            .expect("groups rail");
        assert_eq!(groups.unread_count, None);
    }

    #[test]
    fn chats_icon_unread_count_is_present_only_when_greater_than_zero() {
        use xbabel_core::{ConversationKind, ConversationSummary};

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.unread_count, None);
        assert_eq!(chats.hover_name, "Chats");

        hub.cached_conversations.push(ConversationSummary {
            id: "ada".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 2,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "bob".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Bob".into(),
            unread_count: 3,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        let chats = hub
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Chats)
            .expect("chats rail");
        assert_eq!(chats.unread_count, Some(5));
        assert_eq!(chats.hover_name, "Chats");
    }

    #[test]
    fn switching_interface_language_changes_the_rail_hover_name() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let german: Vec<(HubSection, String)> = hub
            .area_rail()
            .into_iter()
            .map(|entry| (entry.section, entry.hover_name))
            .collect();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        let english: Vec<(HubSection, String)> = hub
            .area_rail()
            .into_iter()
            .map(|entry| (entry.section, entry.hover_name))
            .collect();
        assert_eq!(
            german
                .iter()
                .map(|(section, _)| *section)
                .collect::<Vec<_>>(),
            english
                .iter()
                .map(|(section, _)| *section)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            german,
            vec![
                (HubSection::Today, "Heute".to_string()),
                (HubSection::Calendar, "Kalender".to_string()),
                (HubSection::Chats, "Chats".to_string()),
                (HubSection::Groups, "Gruppen".to_string()),
                (HubSection::Channels, "Kanäle".to_string()),
                (HubSection::Personen, "Personen".to_string()),
                (HubSection::Calls, "Calls".to_string()),
                (HubSection::Drafts, "Entwürfe".to_string()),
                (HubSection::Settings, "Einstellungen".to_string()),
            ]
        );
        assert_eq!(
            english,
            vec![
                (HubSection::Today, "Today".to_string()),
                (HubSection::Calendar, "Calendar".to_string()),
                (HubSection::Chats, "Chats".to_string()),
                (HubSection::Groups, "Groups".to_string()),
                (HubSection::Channels, "Channels".to_string()),
                (HubSection::Personen, "People".to_string()),
                (HubSection::Calls, "Calls".to_string()),
                (HubSection::Drafts, "Drafts".to_string()),
                (HubSection::Settings, "Settings".to_string()),
            ]
        );
    }

    #[test]
    fn rail_lists_heute_directly_above_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let top: Vec<(HubSection, String)> = hub
            .area_rail()
            .into_iter()
            .take(2)
            .map(|entry| (entry.section, entry.hover_name))
            .collect();
        assert_eq!(
            top,
            vec![
                (HubSection::Today, "Heute".to_string()),
                (HubSection::Calendar, "Kalender".to_string()),
            ]
        );
    }

    #[test]
    fn palette_heute_opens_today() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calendar);
        let command = PaletteItem::Command {
            id: "cmd-jump-today",
            label: "Heute",
            hint: "Navigation",
            action: QuickCommand::JumpToday,
        };
        hub.execute_palette_item(&command, 1_700_000_000)
            .expect("execute heute");
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn palette_heute_command_is_labelled_heute() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let label = hub
            .search_palette("")
            .expect("palette")
            .into_iter()
            .find_map(|item| match item {
                PaletteItem::Command {
                    action: QuickCommand::JumpToday,
                    label,
                    ..
                } => Some(label),
                _ => None,
            })
            .expect("heute command");
        assert_eq!(label, "Heute");
    }

    #[test]
    fn calendar_heute_moves_anchor_to_the_local_day() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 1, 5).unwrap());
        let now = Local.with_ymd_and_hms(2026, 6, 15, 9, 30, 0).unwrap();
        hub.jump_today(now);
        assert_eq!(
            hub.anchor_date(),
            NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
        );
    }

    #[test]
    fn calendar_heute_leaves_the_section_on_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calendar);
        let now = Local.with_ymd_and_hms(2026, 6, 15, 9, 30, 0).unwrap();
        hub.jump_today(now);
        assert_eq!(hub.section(), HubSection::Calendar);
    }

    #[test]
    fn today_reports_an_empty_unread_column_when_nothing_is_unread() {
        use xbabel_core::ConversationKind;

        let config = two_teams_config();
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&chat_summary(
                "read",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Gelesen",
                0,
                "fertig",
            ))
            .expect("upsert");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!(hub.today_unread_column().rows.is_empty());
    }

    #[test]
    fn today_unread_column_lists_only_unread_conversations() {
        use xbabel_core::ConversationKind;

        let config = two_teams_config();
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&chat_summary(
                "read",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Gelesen",
                0,
                "fertig",
            ))
            .expect("upsert read");
        store
            .upsert_conversation(&chat_summary(
                "unread",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ungelesen",
                3,
                "ping",
            ))
            .expect("upsert unread");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let column = hub.today_unread_column();
        let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, vec!["Ungelesen"]);
    }

    #[test]
    fn today_unread_column_orders_conversations_by_title() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![
                chat_summary(
                    "zeta",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Zeta",
                    1,
                    "spaeter",
                ),
                chat_summary(
                    "ada",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Ada",
                    2,
                    "zuerst",
                ),
            ]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        let column = hub.today_unread_column();
        let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, vec!["Ada", "Zeta"]);
    }

    #[test]
    fn today_unread_column_follows_the_active_context() {
        use xbabel_core::ConversationKind;

        let config = two_teams_config();
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                2,
                "arbeit",
            ))
            .expect("upsert ada");
        store
            .upsert_conversation(&chat_summary(
                "family",
                "teams:personal:2",
                ContextKind::Personal,
                ConversationKind::Group,
                "Familie",
                4,
                "privat",
            ))
            .expect("upsert family");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let column = hub.today_unread_column();
        let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, vec!["Ada"]);
    }

    #[test]
    fn today_unread_column_caps_at_five_conversations() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let conversations = ["F", "E", "D", "C", "B", "A"]
            .into_iter()
            .map(|title| {
                chat_summary(
                    title,
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    title,
                    1,
                    "zeile",
                )
            })
            .collect();
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(conversations),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        let column = hub.today_unread_column();
        let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, vec!["A", "B", "C", "D", "E"]);
    }

    #[test]
    fn today_unread_column_lists_unread_chats_and_groups_and_skips_channels() {
        use xbabel_core::{ChannelSummary, ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![
                chat_summary(
                    "ada",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Ada",
                    1,
                    "hi",
                ),
                chat_summary(
                    "bot",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Bot,
                    "Deploy",
                    2,
                    "built",
                ),
                chat_summary(
                    "team",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Group,
                    "Team",
                    3,
                    "standup",
                ),
                chat_summary(
                    "meet",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::MeetingChat,
                    "Sprint",
                    1,
                    "notes",
                ),
                chat_summary(
                    "read",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Gelesen",
                    0,
                    "fertig",
                ),
            ]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        hub.cached_channels.push(ChannelSummary {
            id: "chan-general".into(),
            account_id: AccountId("teams:org:1".into()),
            title: "General".into(),
            unread_count: 9,
            latest_line: "post".into(),
        });

        let column = hub.today_unread_column();
        let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, vec!["Ada", "Deploy", "Sprint", "Team"]);
    }

    #[test]
    fn today_omits_a_channel_from_the_unread_list() {
        use xbabel_core::ConversationKind;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_conversations.push(chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            1,
            "hi",
        ));
        hub.cached_conversations.push(chat_summary(
            "general",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Channel,
            "General",
            4,
            "stand-up",
        ));

        let column = hub.today_unread_column();
        let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, vec!["Ada"]);
    }

    #[test]
    fn today_unread_row_exposes_title_account_badge_count_and_latest_line() {
        use xbabel_core::ConversationKind;

        let config = two_teams_config();
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                4,
                "Ship it",
            ))
            .expect("upsert");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let column = hub.today_unread_column();
        let row = &column.rows[0];
        assert_eq!(
            (
                row.title.as_str(),
                row.account_badge.as_str(),
                row.unread_count,
                row.latest_line.as_str(),
            ),
            ("Ada", "Work", 4, "Ship it")
        );
    }

    #[test]
    fn today_unread_shows_direct_participant_email_from_the_provider() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let mut ada = chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            2,
            "Ship the hub",
        );
        ada.direct_participant_email = Some("ada@example.com".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![ada]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let row = hub
            .today_unread_column()
            .rows
            .into_iter()
            .next()
            .expect("unread row");
        assert_eq!(
            row.direct_participant_email.as_deref(),
            Some("ada@example.com")
        );
    }

    #[test]
    fn chats_row_shows_direct_participant_email_from_the_provider() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let mut ada = chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            2,
            "Ship the hub",
        );
        ada.direct_participant_email = Some("ada@example.com".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![ada]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let ada = hub
            .visible_conversations()
            .into_iter()
            .find(|chat| chat.id == "ada")
            .expect("ada")
            .clone();
        assert_eq!(
            HubController::direct_participant_email_line(&ada).as_deref(),
            Some("ada@example.com")
        );
    }

    #[test]
    fn chats_group_row_omits_the_address_line() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let mut team = chat_summary(
            "team",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Group,
            "Team",
            1,
            "standup",
        );
        team.direct_participant_email = Some("group@example.com".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![team]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let team = hub
            .visible_conversations()
            .into_iter()
            .find(|chat| chat.id == "team")
            .expect("team")
            .clone();
        assert_eq!(HubController::direct_participant_email_line(&team), None);
    }

    #[test]
    fn chats_direct_without_email_omits_the_address_line() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                1,
                "ping",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let ada = hub
            .visible_conversations()
            .into_iter()
            .find(|chat| chat.id == "ada")
            .expect("ada")
            .clone();
        assert_eq!(HubController::direct_participant_email_line(&ada), None);
    }

    #[test]
    fn direct_participant_email_line_reads_the_summary_in_hand() {
        let chat = ConversationSummary {
            id: "19:ada@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        };

        assert_eq!(
            HubController::direct_participant_email_line(&chat).as_deref(),
            Some("ada@example.com")
        );
    }

    #[test]
    fn today_unread_group_omits_the_address_line() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let mut team = chat_summary(
            "team",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Group,
            "Team",
            3,
            "standup",
        );
        team.direct_participant_email = Some("group@example.com".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![team]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let row = hub
            .today_unread_column()
            .rows
            .into_iter()
            .next()
            .expect("unread row");
        assert_eq!(row.direct_participant_email, None);
    }

    #[test]
    fn today_unread_direct_without_email_omits_the_address_line() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                1,
                "ping",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let row = hub
            .today_unread_column()
            .rows
            .into_iter()
            .next()
            .expect("unread row");
        assert_eq!(row.direct_participant_email, None);
    }

    #[test]
    fn today_unread_account_badge_stays_the_own_account_name() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let mut ada = chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            2,
            "Ship the hub",
        );
        ada.direct_participant_email = Some("ada@example.com".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![ada]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let row = hub
            .today_unread_column()
            .rows
            .into_iter()
            .next()
            .expect("unread row");
        assert_eq!(row.account_badge, "Work");
    }

    #[test]
    fn chats_account_badge_stays_the_own_account_name() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let mut ada = chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            2,
            "Ship the hub",
        );
        ada.direct_participant_email = Some("ada@example.com".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![ada]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        let chat = hub
            .visible_conversations()
            .into_iter()
            .find(|chat| chat.id == "ada")
            .expect("ada");
        assert_eq!(hub.account_display_name(&chat.account_id), "Work");
    }

    #[test]
    fn sixth_unread_conversation_omits_the_all_chats_action() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let conversations = ["F", "E", "D", "C", "B", "A"]
            .into_iter()
            .map(|title| {
                chat_summary(
                    title,
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    title,
                    1,
                    "zeile",
                )
            })
            .collect();
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(conversations),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        assert!(!hub.today_unread_column().show_all_chats);
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn five_or_fewer_unread_conversations_omit_the_all_chats_action() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let conversations = ["E", "D", "C", "B", "A"]
            .into_iter()
            .map(|title| {
                chat_summary(
                    title,
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    title,
                    1,
                    "zeile",
                )
            })
            .collect();
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(conversations),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        assert!(!hub.today_unread_column().show_all_chats);
    }

    #[test]
    fn a_meeting_chat_names_groups() {
        use xbabel_core::ConversationKind;

        assert_eq!(
            stream::Stream::icon_for(ConversationKind::MeetingChat),
            HubSection::Groups
        );
    }

    #[test]
    fn a_group_names_groups() {
        use xbabel_core::ConversationKind;

        assert_eq!(
            stream::Stream::icon_for(ConversationKind::Group),
            HubSection::Groups
        );
    }

    #[test]
    fn a_direct_names_chats() {
        use xbabel_core::ConversationKind;

        assert_eq!(
            stream::Stream::icon_for(ConversationKind::Direct),
            HubSection::Chats
        );
    }

    #[test]
    fn choosing_an_unread_row_opens_chats_on_that_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![
                chat_summary(
                    "ada",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Ada",
                    2,
                    "hi",
                ),
                chat_summary(
                    "bea",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Bea",
                    1,
                    "yo",
                ),
            ]),
            messages: Ok(vec![ChatLine {
                id: "m1".into(),
                body: "latest page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        let column = hub.today_unread_column();
        let bea = column
            .rows
            .iter()
            .find(|row| row.title == "Bea")
            .expect("bea row");
        hub.open_today_unread(&bea.conversation_id)
            .expect("open bea");
        assert_eq!(hub.section(), HubSection::Chats);
        assert_eq!(
            hub.open_thread()
                .map(|thread| thread.conversation_id.as_str()),
            Some("bea")
        );
    }

    #[test]
    fn opening_a_today_group_row_activates_groups_on_that_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "team",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Group,
                "Team",
                3,
                "standup",
            )]),
            messages: Ok(vec![ChatLine {
                id: "m1".into(),
                body: "latest page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        let column = hub.today_unread_column();
        let team = column
            .rows
            .iter()
            .find(|row| row.title == "Team")
            .expect("team row");

        hub.open_today_unread(&team.conversation_id)
            .expect("open team");

        assert_eq!(hub.section(), HubSection::Groups);
        assert_eq!(hub.selected_conversation_id(), Some("team"));
    }

    #[test]
    fn opening_a_today_meeting_chat_row_activates_groups_on_that_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "sprint",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::MeetingChat,
                "Sprint",
                1,
                "notes",
            )]),
            messages: Ok(vec![ChatLine {
                id: "m1".into(),
                body: "latest page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        let column = hub.today_unread_column();
        let sprint = column
            .rows
            .iter()
            .find(|row| row.title == "Sprint")
            .expect("sprint row");

        hub.open_today_unread(&sprint.conversation_id)
            .expect("open sprint");

        assert_eq!(hub.section(), HubSection::Groups);
        assert_eq!(hub.selected_conversation_id(), Some("sprint"));
    }

    #[test]
    fn opening_a_today_bot_row_activates_chats_on_that_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "deploy",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Bot,
                "Deploy",
                2,
                "built",
            )]),
            messages: Ok(vec![ChatLine {
                id: "m1".into(),
                body: "latest page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        let column = hub.today_unread_column();
        let deploy = column
            .rows
            .iter()
            .find(|row| row.title == "Deploy")
            .expect("deploy row");

        hub.open_today_unread(&deploy.conversation_id)
            .expect("open deploy");

        assert_eq!(hub.section(), HubSection::Chats);
        assert_eq!(hub.selected_conversation_id(), Some("deploy"));
    }

    #[test]
    fn palette_new_event_opens_the_calendar_editor() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.section(), HubSection::Today);
        let command = PaletteItem::Command {
            id: "cmd-new-event",
            label: "Neuer Termin",
            hint: "Kalender",
            action: QuickCommand::NewEvent,
        };
        let outcome = hub
            .execute_palette_item(&command, 1_700_000_000)
            .expect("execute new event");
        assert_eq!(
            (outcome, hub.section()),
            (PaletteOutcome::OpenNewEventEditor, HubSection::Calendar)
        );
    }

    #[test]
    fn boots_from_cache_filters_by_context_and_clears_hidden_selection() {
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-teams".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-icloud".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-1".into(),
                account_id: AccountId("work-teams".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Work".into(),
                color_hex: "#F5C542".into(),
                enabled: true,
                writable: true,
                url: String::new(),
                username: None,
            }],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let work_ev = UnifiedEvent {
            id: "ev-work".into(),
            ical_uid: None,
            title: "Sprint Planning".into(),
            start_epoch_secs: 100,
            end_epoch_secs: 200,
            source_accounts: vec![AccountId("work-teams".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        };
        let personal_ev = UnifiedEvent {
            id: "ev-pers".into(),
            ical_uid: None,
            title: "Family Dinner".into(),
            start_epoch_secs: 300,
            end_epoch_secs: 400,
            source_accounts: vec![AccountId("pers-icloud".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&work_ev).expect("upsert work");
        store
            .upsert_unified_event(&personal_ev)
            .expect("upsert personal");

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot hub");
        assert_eq!(hub.section(), HubSection::Today);
        assert_eq!(hub.context_filter(), ContextFilter::All);
        assert_eq!(hub.calendar_view(), CalendarView::Week);
        assert_eq!(hub.visible_events().len(), 2);

        hub.select_event("ev-pers");
        assert_eq!(hub.selected_event().map(|e| e.id.as_str()), Some("ev-pers"));

        hub.set_context_filter(ContextFilter::Work);
        let visible = hub.visible_events();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "ev-work");
        assert_eq!(hub.selected_event(), None);

        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(hub.visible_events().len(), 1);
        assert_eq!(hub.visible_events()[0].id, "ev-pers");

        hub.set_section(HubSection::Chats);
        hub.set_calendar_view(CalendarView::Agenda);
        assert_eq!(hub.section(), HubSection::Chats);
        assert_eq!(hub.calendar_view(), CalendarView::Agenda);
    }

    #[test]
    fn boots_cached_conversations_filters_by_context_and_keeps_palette_on_events() {
        use xbabel_core::{ConversationKind, ConversationSummary};

        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-teams".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-teams".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("hub.sqlite");
        {
            let mut store = SqliteHubStore::open(&path).expect("open store");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-ada".into(),
                    account_id: AccountId("work-teams".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 2,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                })
                .expect("upsert direct");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-family".into(),
                    account_id: AccountId("pers-teams".into()),
                    context: ContextKind::Personal,
                    kind: ConversationKind::Group,
                    title: "Family".into(),
                    unread_count: 0,
                    latest_line: "Dinner?".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                })
                .expect("upsert group");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-bot".into(),
                    account_id: AccountId("work-teams".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Bot,
                    title: "Deploy bot".into(),
                    unread_count: 1,
                    latest_line: "Build finished".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                })
                .expect("upsert bot");
            let channel = store.upsert_conversation(&ConversationSummary {
                id: "chan-general".into(),
                account_id: AccountId("work-teams".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Channel,
                title: "General".into(),
                unread_count: 4,
                latest_line: "stand-up".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
            assert!(channel.is_err(), "channels are not stored");
            let meeting = store.upsert_conversation(&ConversationSummary {
                id: "meet-chat".into(),
                account_id: AccountId("work-teams".into()),
                context: ContextKind::Work,
                kind: ConversationKind::MeetingChat,
                title: "Sprint meeting".into(),
                unread_count: 1,
                latest_line: "notes".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
            meeting.expect("meeting chat is stored");
        }

        let store = SqliteHubStore::open(&path).expect("reopen store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot hub");
        assert_eq!(
            hub.account_display_name(&AccountId("work-teams".into())),
            "Work"
        );
        let all = hub.visible_conversations();
        assert_eq!(
            all.iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace", "Deploy bot", "Family", "Sprint meeting"]
        );
        assert_eq!(all[0].unread_count, 2);
        assert_eq!(all[0].latest_line, "Ship the hub");
        assert_eq!(all[0].kind, ConversationKind::Direct);

        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace", "Deploy bot", "Sprint meeting"]
        );
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Family"]
        );

        for query in ["Ada Lovelace", "Ship the hub"] {
            let hits = hub.search_palette(query).expect("palette");
            assert!(
                hits.iter()
                    .all(|item| matches!(item, PaletteItem::Command { .. })),
                "palette stays on events and commands for {query}"
            );
        }
    }

    #[test]
    fn org_channels_list_beside_conversations_with_badge_and_empty_in_personal_context() {
        use xbabel_core::{ChannelSummary, ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("teams-personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("hub.sqlite");
        let store = SqliteHubStore::open(&path).expect("open store");
        let mut hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");

        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected_with_channels(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 1,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            vec![ChannelSummary {
                id: "19:channel-general@thread.tacv2".into(),
                account_id: AccountId("teams-org".into()),
                title: "General".into(),
                unread_count: 3,
                latest_line: "stand-up notes".into(),
            }],
        ));
        hub.refresh_live_inbox();

        assert_eq!(
            hub.account_display_name(&AccountId("teams-org".into())),
            "Arbeit"
        );
        assert!(
            hub.visible_conversations()
                .iter()
                .all(|chat| chat.id != "19:channel-general@thread.tacv2"),
            "Channel must not appear in the Conversation inbox"
        );

        let channels = hub.visible_channels();
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].id, "19:channel-general@thread.tacv2");
        assert_eq!(channels[0].title, "General");
        assert_eq!(
            hub.account_display_name(&channels[0].account_id),
            "Arbeit",
            "Channel row uses the Account badge"
        );

        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(hub.visible_channels().len(), 1);
        hub.set_context_filter(ContextFilter::Personal);
        assert!(
            hub.visible_channels().is_empty(),
            "Personal Context keeps the Channel list empty"
        );
        hub.set_context_filter(ContextFilter::All);
        assert_eq!(hub.visible_channels().len(), 1);

        drop(hub);
        let store = SqliteHubStore::open(&path).expect("reopen store");
        let hub = HubController::boot(config, Box::new(store)).expect("reboot");
        assert_eq!(
            hub.visible_channels()
                .iter()
                .map(|channel| channel.title.as_str())
                .collect::<Vec<_>>(),
            vec!["General"],
            "Org Channel summaries appear from cache at boot"
        );
    }

    fn dual_teams_hub_config() -> HubConfig {
        HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("teams-personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        }
    }

    #[test]
    fn org_library_chat_refresh_caches_conversation_summaries() {
        use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 2,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams-personal".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![ConversationSummary {
                id: "chat-family".into(),
                account_id: AccountId("teams-personal".into()),
                context: ContextKind::Personal,
                kind: ConversationKind::Group,
                title: "Family".into(),
                unread_count: 0,
                latest_line: "Dinner?".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        assert_eq!(
            hub.account_display_name(&AccountId("teams-org".into())),
            "Arbeit"
        );
        let all = hub.visible_conversations();
        assert_eq!(
            all.iter()
                .map(|chat| (
                    chat.title.as_str(),
                    chat.unread_count,
                    chat.latest_line.as_str()
                ))
                .collect::<Vec<_>>(),
            vec![
                ("Ada Lovelace", 2, "Ship the hub"),
                ("Family", 0, "Dinner?"),
            ]
        );
    }

    #[test]
    fn org_library_chat_context_filter_hides_foreign_rows() {
        use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 2,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams-personal".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![ConversationSummary {
                id: "chat-family".into(),
                account_id: AccountId("teams-personal".into()),
                context: ContextKind::Personal,
                kind: ConversationKind::Group,
                title: "Family".into(),
                unread_count: 0,
                latest_line: "Dinner?".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();

        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace"]
        );
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Family"]
        );
    }

    #[test]
    fn org_library_chat_palette_lists_no_conversations() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 2,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.refresh_live_inbox();

        for query in ["Ada Lovelace", "Ship the hub"] {
            let hits = hub.search_palette(query).expect("palette");
            assert!(
                hits.iter()
                    .all(|item| matches!(item, PaletteItem::Command { .. })),
                "palette lists no Conversations for {query}"
            );
        }
    }

    #[test]
    fn org_library_chat_summaries_appear_from_cache_at_boot() {
        use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = dual_teams_hub_config();
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("hub.sqlite");
        let store = SqliteHubStore::open(&path).expect("open store");
        let mut hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 2,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams-personal".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![ConversationSummary {
                id: "chat-family".into(),
                account_id: AccountId("teams-personal".into()),
                context: ContextKind::Personal,
                kind: ConversationKind::Group,
                title: "Family".into(),
                unread_count: 0,
                latest_line: "Dinner?".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        drop(hub);

        let store = SqliteHubStore::open(&path).expect("reopen store");
        let hub = HubController::boot(config, Box::new(store)).expect("reboot");
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace", "Family"],
            "Org library summaries appear from cache at boot"
        );
    }

    #[test]
    fn hub_rich_actions_edit_react_gif_and_typing_on_open_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, MessagePart};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine::plain("1000", "hi")],
                1000,
            )
            .with_display_name("Arbeit"),
        );
        hub.refresh_live_inbox();
        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open");

        hub.edit_open_message("19:ada_me@unq.gbl.spaces", "1000", "hello")
            .expect("edit");
        hub.add_open_reaction("19:ada_me@unq.gbl.spaces", "1000", "👍")
            .expect("react");
        hub.send_open_gif(
            "19:ada_me@unq.gbl.spaces",
            "https://media0.giphy.com/media/a/giphy.gif",
            "Wave",
        )
        .expect("gif");
        hub.set_open_typing("19:ada_me@unq.gbl.spaces", true)
            .expect("typing");
        assert_eq!(
            hub.open_typing_hints("19:ada_me@unq.gbl.spaces")
                .expect("hints")
                .len(),
            1
        );
        hub.soft_delete_open_message("19:ada_me@unq.gbl.spaces", "1000")
            .expect("soft-delete");
        hub.undo_delete_open_message("19:ada_me@unq.gbl.spaces", "1000")
            .expect("undo");
        hub.invoke_open_card_action(
            "19:ada_me@unq.gbl.spaces",
            "1000",
            "messageback",
            r#"{"ok":true}"#,
        )
        .expect("card");

        let lines = hub.open_thread().expect("open").lines.clone();
        assert!(lines.iter().any(|line| line.edited || line.body == "hello"));
        assert!(lines.iter().any(|line| {
            line.parts
                .iter()
                .any(|part| matches!(part, MessagePart::Reaction { .. } | MessagePart::Gif { .. }))
        }));
        let _ = hub.open_read_receipts("19:ada_me@unq.gbl.spaces");
    }

    #[test]
    fn hub_remembers_scheduled_message_from_chatsvc_without_send_clock() {
        use xbabel_core::ScheduledMessage;
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let message = ScheduledMessage {
            id: "d/1".into(),
            account_id: AccountId("teams-org".into()),
            conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
            body: "later".into(),
            send_at_epoch_secs: 1_700_000_000,
        };
        let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new());
        chat.remember_scheduled_message(message.clone());
        hub.attach_org_library_chat(chat);
        hub.remember_scheduled_message(message.clone());
        assert_eq!(hub.scheduled_messages(), &[message]);
        hub.cancel_scheduled_message(&AccountId("teams-org".into()), "d/1")
            .expect("cancel goes through ChatProvider after chatsvc remember");
        assert!(hub.scheduled_messages().is_empty());
    }

    #[test]
    fn hub_applies_personal_library_listings() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_personal_library_chat(TeamsPersonalLibraryChat::awaiting_listings(AccountId(
            "teams-personal".into(),
        )));
        hub.apply_personal_library_chat(TeamsPersonalLibraryChat::connected(
            AccountId("teams-personal".into()),
            vec![ConversationSummary {
                id: "19:family@thread.v2".into(),
                account_id: AccountId("teams-personal".into()),
                context: ContextKind::Personal,
                kind: ConversationKind::Group,
                title: "Family".into(),
                unread_count: 0,
                latest_line: "Dinner?".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.refresh_live_inbox();
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Family"]
        );
    }

    #[test]
    fn hub_opens_org_channel_and_sends_text() {
        use xbabel_core::{ChannelSummary, ChatLine, ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected_with_channels(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
                vec![ChannelSummary {
                    id: "19:channel-general@thread.tacv2".into(),
                    account_id: AccountId("teams-org".into()),
                    title: "General".into(),
                    unread_count: 1,
                    latest_line: "notes".into(),
                }],
            )
            .with_conversation_messages(
                "19:channel-general@thread.tacv2",
                vec![ChatLine::plain("8000", "notes")],
                8000,
            ),
        );
        hub.refresh_live_inbox();

        hub.open_channel("19:channel-general@thread.tacv2")
            .expect("Hub opens Channel posts");
        assert_eq!(
            hub.open_thread()
                .map(|thread| thread.lines[0].body.as_str()),
            Some("notes")
        );
        hub.send_channel_text("19:channel-general@thread.tacv2", "reply")
            .expect("Hub sends in Channel");
        assert_eq!(
            hub.open_thread()
                .map(|thread| thread.lines.last().map(|line| line.body.as_str())),
            Some(Some("reply"))
        );
    }

    #[test]
    fn hub_applies_library_listings_to_offline_attach() {
        use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::awaiting_listings(AccountId(
            "teams-org".into(),
        )));
        assert_eq!(
            hub.chat_provider_health(&AccountId("teams-org".into())),
            Some(SessionHealth::Offline)
        );

        hub.apply_org_library_chat(TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 1,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.refresh_live_inbox();
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace"]
        );
    }

    #[test]
    fn org_library_open_loads_latest_page_marks_read_and_quiet_hours_keep_badge() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let mut config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        config.work_quiet_hours.enabled = true;
        config.work_quiet_hours.active_start_hour = 8;
        config.work_quiet_hours.active_end_hour = 18;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 2,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine {
                    id: "1000".into(),
                    body: "Ship the hub".into(),
                    parts: Vec::new(),
                    edited: false,
                    deleted: false,
                    from_self: false,
                }],
                1000,
            ),
        );
        hub.refresh_live_inbox();

        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open Org library Conversation");
        assert_eq!(hub.open_thread().unwrap().lines[0].body, "Ship the hub");
        assert_eq!(hub.visible_conversations()[0].unread_count, 0);
        assert!(hub.chat_error().is_none());

        let alert = hub.note_new_message("19:ada_me@unq.gbl.spaces", 22);
        assert!(alert.badge);
        assert!(!alert.sound);
        assert!(!alert.desktop);
        assert_eq!(hub.visible_conversations()[0].unread_count, 1);
    }

    #[test]
    fn directory_search_links_matching_person_without_address_book_entry() {
        use xbabel_core::{
            AddressBookEntry, ConversationKind, ConversationSummary, DirectoryPerson, PersonId,
        };
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "carddav-1".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@contoso.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        let address_book_before = hub.config.address_book_sources.len();
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:existing@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Existing".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_directory_hits(vec![DirectoryPerson {
                id: "ada-id".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@contoso.example".into()),
            }]),
        );
        hub.refresh_live_inbox();

        let hits = hub
            .search_directory_people(&AccountId("teams-org".into()), "Ada")
            .expect("directory search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].directory_person.id, "ada-id");
        assert_eq!(
            hits[0].linked_person_id,
            Some(PersonId("person:ada@contoso.example".into()))
        );
        assert_eq!(
            hub.config.address_book_sources.len(),
            address_book_before,
            "DirectoryPerson must not invent an AddressBookSource entry"
        );
        assert_eq!(hub.visible_conversations()[0].title, "Existing");
    }

    #[test]
    fn directory_search_error_leaves_conversation_list_and_sets_hub_error() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:existing@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Existing".into(),
                    unread_count: 1,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_directory_search_error("substrate people down"),
        );
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Existing");

        let err = hub
            .search_directory_people(&AccountId("teams-org".into()), "Ada")
            .unwrap_err();
        assert_eq!(err.message, "substrate people down");
        assert_eq!(hub.chat_error(), Some("substrate people down"));
        assert_eq!(hub.visible_conversations()[0].title, "Existing");
        assert_eq!(hub.visible_conversations()[0].unread_count, 1);
    }

    #[test]
    fn directory_search_error_survives_the_inbox_tick() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:existing@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Existing".into(),
                    unread_count: 1,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_directory_search_error("substrate people down"),
        );
        hub.refresh_live_inbox();

        let err = hub
            .search_directory_in_context("joe@example.net")
            .unwrap_err();
        assert_eq!(err.message, "substrate people down");
        assert_eq!(hub.directory_search_error(), Some("substrate people down"));

        hub.apply_background_inbox_refresh(12);

        assert_eq!(hub.directory_search_error(), Some("substrate people down"));
        assert!(hub.chat_error().is_none());
        assert_eq!(hub.visible_conversations()[0].title, "Existing");
    }

    #[test]
    fn opening_directory_person_starts_conversation_in_hub() {
        use xbabel_core::{ConversationKind, DirectoryPerson};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
                .with_my_user_id("me")
                .with_directory_hits(vec![DirectoryPerson {
                    id: "ada-id".into(),
                    account_id: AccountId("teams-org".into()),
                    display_name: "Ada Lovelace".into(),
                    email: Some("ada@contoso.example".into()),
                }]),
        );
        let hits = hub
            .search_directory_people(&AccountId("teams-org".into()), "Ada")
            .expect("search");
        assert_eq!(hub.directory_hits().len(), 1);
        let (conversation, participant) = hub
            .open_directory_person(&hits[0].directory_person)
            .expect("open");
        assert_eq!(conversation.kind, ConversationKind::Direct);
        assert_eq!(conversation.title, "Ada Lovelace");
        assert_eq!(participant.id, "ada-id");
        assert_eq!(
            hub.open_thread()
                .map(|thread| thread.conversation_id.as_str()),
            Some(conversation.id.as_str())
        );
        assert!(
            hub.visible_conversations()
                .iter()
                .any(|row| row.id == conversation.id)
        );
    }

    #[test]
    fn background_directory_search_keeps_the_latest_query() {
        use xbabel_core::DirectoryPerson;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let search = HeldDirectorySearch::new(AccountId("teams-org".into()));
        let handle = search.clone();
        hub.attach_chat_provider(Box::new(search));

        hub.note_directory_query("ada");
        assert!(hub.begin_background_directory_search());
        hub.note_directory_query("bea");
        assert!(hub.begin_background_directory_search());
        handle.finish_oldest(vec![DirectoryPerson {
            id: "ada".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Ada".into(),
            email: Some("ada@contoso.example".into()),
        }]);
        assert!(
            !hub.apply_background_directory_search(),
            "a result for an older query must not fill the dropdown"
        );
        assert!(hub.directory_hits().is_empty());
        handle.finish_oldest(vec![DirectoryPerson {
            id: "bea".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Bea".into(),
            email: Some("bea@contoso.example".into()),
        }]);
        assert!(hub.apply_background_directory_search());
        assert_eq!(hub.directory_hits().len(), 1);
        assert_eq!(hub.directory_hits()[0].directory_person.id, "bea");
    }

    #[test]
    fn the_tick_search_shows_the_person_on_the_shared_field() {
        use xbabel_core::DirectoryPerson;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let search = HeldDirectorySearch::new(AccountId("teams-org".into()));
        let handle = search.clone();
        hub.attach_chat_provider(Box::new(search));

        hub.note_directory_query("bea");
        assert!(hub.begin_background_directory_search());
        handle.finish_oldest(vec![DirectoryPerson {
            id: "bea".into(),
            account_id: AccountId("teams-org".into()),
            display_name: "Bea".into(),
            email: Some("bea@contoso.example".into()),
        }]);
        assert!(hub.apply_background_directory_search());

        let shown = hub.calls_people_rows().iter().any(|row| {
            matches!(
                row,
                CallsPeopleRow::Directory { directory_person, .. }
                    if directory_person.id == "bea"
            )
        });
        assert!(
            shown,
            "the shared field must show the person the tick search finished"
        );
    }

    struct HeldDirectorySearch {
        inner: Arc<HeldDirectoryInner>,
    }

    struct HeldDirectoryInner {
        account_id: AccountId,
        latest: Mutex<String>,
        inflight: Mutex<VecDeque<String>>,
        ready: Mutex<Option<(String, Vec<xbabel_core::DirectoryPerson>)>>,
    }

    impl HeldDirectorySearch {
        fn new(account_id: AccountId) -> Self {
            Self {
                inner: Arc::new(HeldDirectoryInner {
                    account_id,
                    latest: Mutex::new(String::new()),
                    inflight: Mutex::new(VecDeque::new()),
                    ready: Mutex::new(None),
                }),
            }
        }

        fn finish_oldest(&self, people: Vec<xbabel_core::DirectoryPerson>) {
            let started = self
                .inner
                .inflight
                .lock()
                .expect("directory search")
                .pop_front()
                .expect("started search");
            let latest = self.inner.latest.lock().expect("directory search").clone();
            if started == latest {
                *self.inner.ready.lock().expect("directory search") = Some((started, people));
            }
        }
    }

    impl Clone for HeldDirectorySearch {
        fn clone(&self) -> Self {
            Self {
                inner: Arc::clone(&self.inner),
            }
        }
    }

    impl ChatProvider for HeldDirectorySearch {
        fn account_id(&self) -> &AccountId {
            &self.inner.account_id
        }
        fn session_health(&self) -> xbabel_core::SessionHealth {
            xbabel_core::SessionHealth::Connected
        }
        fn list_conversations(
            &self,
        ) -> Result<Vec<xbabel_core::ConversationSummary>, ProviderError> {
            Ok(Vec::new())
        }
        fn latest_messages(
            &self,
            _conversation_id: &str,
        ) -> Result<Vec<xbabel_core::ChatLine>, ProviderError> {
            Ok(Vec::new())
        }
        fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn begin_directory_search(&self, query: &str) -> bool {
            *self.inner.latest.lock().expect("directory search") = query.to_owned();
            self.inner
                .inflight
                .lock()
                .expect("directory search")
                .push_back(query.to_owned());
            true
        }
        fn take_directory_search(
            &self,
        ) -> Option<(
            String,
            Result<Vec<xbabel_core::DirectoryPerson>, ProviderError>,
        )> {
            self.inner
                .ready
                .lock()
                .expect("directory search")
                .take()
                .map(|(query, people)| (query, Ok(people)))
        }
    }

    #[test]
    fn org_directory_person_anrufen_and_video_resolve_conversation_and_dial() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, DirectoryPerson};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.note_live_session(AccountId("teams-org".into()), 9222);
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
                .with_my_user_id("me")
                .with_directory_hits(vec![DirectoryPerson {
                    id: "ada-id".into(),
                    account_id: AccountId("teams-org".into()),
                    display_name: "Ada Lovelace".into(),
                    email: Some("ada@contoso.example".into()),
                }]),
        );
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams-org".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        let hits = hub
            .search_directory_people(&AccountId("teams-org".into()), "Ada")
            .expect("search");
        let person = hits[0].directory_person.clone();

        // Audio call (Anrufen): resolves 1:1 Conversation, camera off.
        hub.call_directory_person(&person, CallStartMedia::Audio)
            .expect("audio call from directory");
        assert_eq!(hub.section(), HubSection::Calls);
        assert!(!hub.active_call_camera());
        let conv_id = hub
            .active_call_conversation_id()
            .expect("resolved 1:1 conversation id")
            .to_string();
        assert!(
            hub.visible_conversations().iter().any(|c| c.id == conv_id),
            "1:1 Conversation must be resolved before dialing"
        );
        hub.hangup_call(&AccountId("teams-org".into()))
            .expect("hangup");

        // Video call (Video): resolves 1:1 Conversation, camera on.
        hub.call_directory_person(&person, CallStartMedia::Video)
            .expect("video call from directory");
        assert!(hub.active_call_camera());
        assert_eq!(
            log.borrow().as_slice(),
            &[
                format!("place:{conv_id}"),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
                "hangup".to_string(),
                format!("place:{conv_id}"),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
            ]
        );
    }

    #[test]
    fn one_to_one_conversation_header_exposes_anrufen_and_video_actions() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, ConversationKind, ConversationSummary};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.note_live_session(AccountId("teams-org".into()), 9222);
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages("19:ada_me@unq.gbl.spaces", Vec::new(), 0),
        );
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams-org".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.refresh_live_inbox();
        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open 1:1");

        let actions = hub
            .conversation_header_call_actions("19:ada_me@unq.gbl.spaces")
            .expect("1:1 header exposes Anrufen + Video");
        assert!(actions.can_dial);
        assert_eq!(actions.audio_label, "Anrufen");
        assert_eq!(actions.video_label, "Video");

        hub.place_call_with_media("19:ada_me@unq.gbl.spaces", CallStartMedia::Video)
            .expect("dial video from 1:1 header");
        assert!(hub.active_call_camera());
        assert_eq!(hub.section(), HubSection::Calls);
    }

    #[test]
    fn mute_toggle_switches_both_directions_and_reflects_server_forced_mute() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallEvent, ConversationKind, ConversationSummary};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let account_id = AccountId("teams:org:1".into());
        hub.note_live_session(account_id.clone(), 9222);
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            account_id.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place");

        assert!(!hub.is_call_muted());
        assert_eq!(hub.call_mute_toggle_label(), "Stumm");

        // First toggle mutes, second toggle unmutes.
        assert!(hub.toggle_mute(&account_id).expect("first toggle"));
        assert!(hub.is_call_muted());
        assert_eq!(hub.call_mute_toggle_label(), "Stumm aufheben");

        assert!(!hub.toggle_mute(&account_id).expect("second toggle"));
        assert!(!hub.is_call_muted());
        assert_eq!(hub.call_mute_toggle_label(), "Stumm");

        // Server-forced mute updates Hub state and reverses the next toggle.
        hub.apply_call_event(account_id.clone(), CallEvent::Muted(true));
        assert!(hub.is_call_muted());
        assert_eq!(hub.call_mute_toggle_label(), "Stumm aufheben");
        assert!(
            !hub.toggle_mute(&account_id)
                .expect("unmute after server mute")
        );
        assert!(!hub.is_call_muted());

        assert_eq!(
            log.borrow().as_slice(),
            &[
                "place:ada".to_string(),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
                "mute:true".to_string(),
                "mute:false".to_string(),
                "mute:false".to_string(),
            ]
        );
    }

    #[test]
    fn incoming_org_call_banner_shows_caller_media_and_accept_actions() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, IncomingCallOffer, Participant};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let mut config = two_teams_config();
        config.work_quiet_hours.enabled = true;
        config.work_quiet_hours.active_start_hour = 8;
        config.work_quiet_hours.active_end_hour = 18;
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let account_id = AccountId("teams:org:1".into());
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut call = TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        );
        call.ring_incoming();
        hub.attach_org_library_call(call);
        hub.set_section(HubSection::Calendar);

        let alert = hub.receive_incoming_call_offer(
            &account_id,
            IncomingCallOffer {
                ring_id: 42,
                caller: Participant {
                    id: "8:orgid:ada".into(),
                    display_name: "Ada Lovelace".into(),
                    email: None,
                },
                conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
                video: true,
                is_group: false,
                subject: None,
            },
            22, // Quiet hours suppress sound & desktop, keep banner visible
        );
        assert!(alert.badge);
        assert!(!alert.sound);
        assert!(!alert.desktop);

        let banner = hub
            .incoming_call_banner()
            .expect("incoming banner visible during quiet hours");
        assert_eq!(banner.caller_name, "Ada Lovelace");
        assert!(banner.video);
        assert_eq!(banner.media_indicator_label, "Video");
        assert_eq!(banner.accept_audio_label, "Annehmen (Audio)");
        assert_eq!(banner.accept_video_label, "Annehmen (Video)");
        assert_eq!(banner.reject_label, "Ablehnen");
        assert!(banner.title.contains("Ada Lovelace"));

        hub.answer_call_with_media(&account_id, CallStartMedia::Video)
            .expect("answer with video");
        assert!(hub.active_call_camera());
        assert_eq!(hub.section(), HubSection::Calls);
        assert!(hub.incoming_call_banner().is_none());
    }

    #[test]
    fn navigating_hub_sections_during_active_call_shows_compact_top_bar_with_return_mute_hangup() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let account_id = AccountId("teams:org:1".into());
        hub.note_live_session(account_id.clone(), 9222);
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            account_id.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place call");
        assert_eq!(hub.section(), HubSection::Calls);
        assert!(hub.compact_active_call_bar().is_none());

        for section in [
            HubSection::Today,
            HubSection::Calendar,
            HubSection::Chats,
            HubSection::Settings,
        ] {
            hub.set_section(section);
            let bar = hub
                .compact_active_call_bar()
                .expect("compact active-Call bar must show on non-Calls sections");
            assert_eq!(bar.account_id, account_id);
            assert_eq!(bar.back_to_call_label, "Zurück zum Call");
            assert_eq!(bar.mute_toggle_label, "Stumm");
            assert_eq!(bar.hangup_label, "Auflegen");
        }

        hub.return_to_active_call();
        assert_eq!(hub.section(), HubSection::Calls);
        assert!(hub.compact_active_call_bar().is_none());
    }

    #[test]
    fn hub_call_camera_toggle_renegotiates_and_updates_german_and_english_labels() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let account_id = AccountId("teams:org:1".into());
        hub.note_live_session(account_id.clone(), 9222);
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            account_id.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place");

        assert!(!hub.active_call_camera());
        assert_eq!(hub.call_camera_toggle_label(), "Kamera ein");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        assert_eq!(hub.call_camera_toggle_label(), "Camera on");
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("de");

        assert!(hub.toggle_camera(&account_id).expect("camera on"));
        assert!(hub.active_call_camera());
        assert_eq!(hub.call_camera_toggle_label(), "Kamera aus");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        assert_eq!(hub.call_camera_toggle_label(), "Camera off");

        assert!(!hub.toggle_camera(&account_id).expect("camera off"));
        assert!(!hub.active_call_camera());
        assert_eq!(
            log.borrow().as_slice(),
            &[
                "place:ada".to_string(),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
                "camera:true".to_string(),
                "camera:false".to_string(),
            ]
        );
    }

    #[test]
    fn hub_call_camera_picker_lists_and_selects_camera_device() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CameraDevice, ConversationKind, ConversationSummary, DeviceChoice};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let account_id = AccountId("teams:org:1".into());
        hub.note_live_session(account_id.clone(), 9222);
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            account_id.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                account_id.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_cameras_fixture(vec![
                CameraDevice {
                    key: "cam-1".into(),
                    name: "Built-in Webcam".into(),
                },
                CameraDevice {
                    key: "cam-2".into(),
                    name: "Logitech Brio".into(),
                },
            ]),
        );
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place");

        let listed = hub
            .refresh_call_cameras(&account_id)
            .expect("refresh cameras");
        assert_eq!(listed.len(), 2);
        assert_eq!(hub.call_cameras(), listed.as_slice());

        let options_de = hub.call_camera_picker_options();
        assert_eq!(options_de.len(), 3);
        assert_eq!(options_de[0].choice, DeviceChoice::SystemDefault);
        assert_eq!(options_de[0].label, "Systemstandard-Kamera");
        assert!(options_de[0].selected);
        assert!(!options_de[1].selected);
        assert_eq!(options_de[1].choice, DeviceChoice::Device("cam-1".into()));
        assert_eq!(options_de[1].label, "Built-in Webcam");
        assert_eq!(options_de[2].choice, DeviceChoice::Device("cam-2".into()));
        assert_eq!(options_de[2].label, "Logitech Brio");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        let options_en = hub.call_camera_picker_options();
        assert_eq!(options_en[0].label, "System default camera");

        hub.select_call_camera(&account_id, DeviceChoice::Device("cam-2".into()))
            .expect("select cam-2");
        assert_eq!(hub.selected_camera(), &DeviceChoice::Device("cam-2".into()));
        let options_after = hub.call_camera_picker_options();
        assert!(!options_after[0].selected);
        assert!(options_after[2].selected);
        assert_eq!(
            log.borrow().as_slice(),
            &[
                "place:ada".to_string(),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
                "list_cameras".to_string(),
                "select_camera:cam-2".to_string(),
            ]
        );
    }

    #[test]
    fn hub_call_stage_shows_remote_participant_tiles_and_self_view_pip_only_when_camera_enabled() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{
            CallEvent, CallMediaSurface, CallTile, ConversationKind, ConversationSummary,
            Participant, VideoKey, VideoPicture,
        };
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let account_id = AccountId("teams:org:1".into());
        hub.note_live_session(account_id.clone(), 9222);
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            account_id.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place audio");

        hub.apply_call_event(
            account_id.clone(),
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile {
                    participant: Participant {
                        id: "8:orgid:ada".into(),
                        display_name: "Ada Lovelace".into(),
                        email: None,
                    },
                }],
                shared_screen: None,
            }),
        );
        hub.apply_call_event(
            account_id.clone(),
            CallEvent::VideoReady(vec![(
                VideoKey::Participant("8:orgid:ada".into()),
                VideoPicture {
                    width: 4,
                    height: 2,
                    bgra: vec![255; 4 * 2 * 4],
                },
            )]),
        );

        let stage_audio = hub.call_stage_view_model().expect("stage visible");
        assert_eq!(stage_audio.remote_tiles.len(), 1);
        assert_eq!(stage_audio.remote_tiles[0].display_name, "Ada Lovelace");
        assert_eq!(
            stage_audio.remote_tiles[0].video_key,
            VideoKey::Participant("8:orgid:ada".into())
        );
        assert!(stage_audio.self_view_pip.is_none());

        hub.toggle_camera(&account_id).expect("enable camera");
        let stage_video = hub.call_stage_view_model().expect("stage visible");
        let pip = stage_video.self_view_pip.expect("self view PiP visible");
        assert_eq!(pip.video_key, VideoKey::LocalCamera);
        assert!(pip.mirrored);
        assert_eq!(pip.label, "Eigene Kamera");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        let stage_en = hub.call_stage_view_model().expect("stage en");
        assert_eq!(stage_en.self_view_pip.expect("pip").label, "You");
    }

    #[test]
    fn hub_call_video_events_flush_to_call_pictures_and_drop_on_video_stopped_and_hangup() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use std::sync::Arc;
        use std::time::{Duration, Instant};
        use xbabel_core::{
            CallEvent, ConversationKind, ConversationSummary, VideoKey, VideoPicture,
        };
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        #[derive(Default)]
        struct RecordingDrops(Vec<Arc<gpui_kit::RenderImage>>);

        impl crate::call_pictures::ImageDropHook for RecordingDrops {
            fn drop_image(&mut self, image: Arc<gpui_kit::RenderImage>) {
                self.0.push(image);
            }
        }

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let account_id = AccountId("teams:org:1".into());
        hub.note_live_session(account_id.clone(), 9222);
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            account_id.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place");

        let mut pictures = crate::call_pictures::CallPictures::default();
        let mut drops = RecordingDrops::default();
        let t0 = Instant::now();
        let peer_key = VideoKey::Participant("8:orgid:ada".into());

        hub.apply_call_event(
            account_id.clone(),
            CallEvent::VideoReady(vec![
                (
                    peer_key.clone(),
                    VideoPicture {
                        width: 4,
                        height: 2,
                        bgra: vec![10; 4 * 2 * 4],
                    },
                ),
                (
                    VideoKey::LocalCamera,
                    VideoPicture {
                        width: 2,
                        height: 2,
                        bgra: vec![20; 2 * 2 * 4],
                    },
                ),
                (
                    VideoKey::Screen,
                    VideoPicture {
                        width: 4,
                        height: 4,
                        bgra: vec![30; 4 * 4 * 4],
                    },
                ),
            ]),
        );
        hub.flush_call_pictures(&mut pictures, t0, &mut drops);
        assert!(pictures.live(&peer_key, t0).is_some());
        assert!(pictures.live(&VideoKey::LocalCamera, t0).is_some());
        assert!(pictures.live(&VideoKey::Screen, t0).is_some());
        assert_eq!(drops.0.len(), 0);

        // VideoStopped forgets the peer stream and drops its RenderImage.
        hub.apply_call_event(
            account_id.clone(),
            CallEvent::VideoStopped(peer_key.clone()),
        );
        let t1 = t0 + Duration::from_millis(50);
        hub.flush_call_pictures(&mut pictures, t1, &mut drops);
        assert!(pictures.live(&peer_key, t1).is_none());
        assert_eq!(drops.0.len(), 1);

        // Hangup clears remaining textures (LocalCamera + Screen) and drops them.
        hub.hangup_call(&account_id).expect("hangup");
        let t2 = t1 + Duration::from_millis(50);
        hub.flush_call_pictures(&mut pictures, t2, &mut drops);
        assert!(pictures.live(&VideoKey::LocalCamera, t2).is_none());
        assert!(pictures.live(&VideoKey::Screen, t2).is_none());
        assert_eq!(drops.0.len(), 3);
    }

    #[test]
    fn org_library_provider_error_leaves_cache_and_sets_hub_error() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 1,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine {
                    id: "1000".into(),
                    body: "Ship the hub".into(),
                    parts: Vec::new(),
                    edited: false,
                    deleted: false,
                    from_self: false,
                }],
                1000,
            ),
        );
        hub.refresh_live_inbox();
        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open");

        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 0,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine {
                    id: "1000".into(),
                    body: "Ship the hub".into(),
                    parts: Vec::new(),
                    edited: false,
                    deleted: false,
                    from_self: false,
                }],
                1000,
            )
            .with_send_error("chatsvc send down"),
        );

        let err = hub
            .send_conversation_text("19:ada_me@unq.gbl.spaces", "ping")
            .unwrap_err();
        assert_eq!(err.message, "chatsvc send down");
        assert_eq!(hub.chat_error(), Some("chatsvc send down"));
        assert_eq!(hub.visible_conversations()[0].title, "Ada Lovelace");
        assert_eq!(
            hub.open_thread().unwrap().lines[0].body,
            "Ship the hub",
            "open thread stays after a failed send"
        );

        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 0,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_history_error("chatsvc history down"),
        );
        let err = hub
            .open_conversation("19:ada_me@unq.gbl.spaces")
            .unwrap_err();
        assert_eq!(err.message, "chatsvc history down");
        assert_eq!(hub.chat_error(), Some("chatsvc history down"));
        assert_eq!(hub.visible_conversations()[0].title, "Ada Lovelace");
    }

    #[test]
    fn org_library_send_text_appends_to_open_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                AccountId("teams-org".into()),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 0,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_display_name("Arbeit")
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine {
                    id: "1000".into(),
                    body: "Ship the hub".into(),
                    parts: Vec::new(),
                    edited: false,
                    deleted: false,
                    from_self: false,
                }],
                1000,
            ),
        );
        hub.refresh_live_inbox();
        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open");
        hub.send_conversation_text("19:ada_me@unq.gbl.spaces", "ping")
            .expect("send");
        assert_eq!(
            hub.open_thread().unwrap().lines.last().unwrap().body,
            "ping"
        );
        assert!(hub.chat_error().is_none());
    }

    struct FakeChat {
        account_id: AccountId,
        health: SessionHealth,
        conversations: Result<Vec<ConversationSummary>, String>,
        messages: Result<Vec<ChatLine>, String>,
        send_error: Option<String>,
    }

    impl ChatProvider for FakeChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn session_health(&self) -> SessionHealth {
            self.health
        }
        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.conversations.clone().map_err(ProviderError::new)
        }
        fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
            self.messages.clone().map_err(ProviderError::new)
        }
        fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
            match &self.send_error {
                Some(err) => Err(ProviderError::new(err.clone())),
                None => Ok(()),
            }
        }
        fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    struct FakePresence {
        account_id: AccountId,
        status: PresenceStatus,
    }

    impl PresenceProvider for FakePresence {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
            Ok(self.status)
        }
    }

    struct FakeCall {
        account_id: AccountId,
        state: Option<CallState>,
    }

    impl CallProvider for FakeCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            self.state
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            self.state = Some(CallState::Connected);
            Ok(())
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            self.state = Some(CallState::Connected);
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            self.state = Some(CallState::Ended);
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            self.state = Some(CallState::Ended);
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    fn chat_summary(
        id: &str,
        account: &str,
        context: ContextKind,
        kind: ConversationKind,
        title: &str,
        unread: u32,
        line: &str,
    ) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: AccountId(account.into()),
            context,
            kind,
            title: title.into(),
            unread_count: unread,
            latest_line: line.into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::Away),
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    #[test]
    fn live_refresh_replaces_the_inbox_and_keeps_presence_when_the_session_is_down() {
        use xbabel_core::{ChatLine, ConversationKind, PresenceStatus, SessionHealth};

        let mut config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams:org:1".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("teams:personal:2".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let specs = {
            let store = SqliteHubStore::open_in_memory().expect("store");
            let hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");
            hub.teams_session_specs()
        };
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].entry_url(), "https://teams.cloud.microsoft/");
        assert_eq!(specs[1].entry_url(), "https://teams.live.com/v2/");

        config.work_quiet_hours.enabled = true;
        config.work_quiet_hours.active_start_hour = 8;
        config.work_quiet_hours.active_end_hour = 18;
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&chat_summary(
                "old",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Old",
                1,
                "cached",
            ))
            .unwrap();
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Offline,
            conversations: Err("cdp down".into()),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Old");
        assert_eq!(hub.chat_error(), Some("cdp down"));
        assert_eq!(
            hub.account_presence(&AccountId("teams:org:1".into())),
            Some(PresenceStatus::Away)
        );

        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![
                chat_summary(
                    "ada",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Ada",
                    2,
                    "hi",
                ),
                chat_summary(
                    "chan",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Channel,
                    "General",
                    9,
                    "nope",
                ),
            ]),
            messages: Ok(vec![ChatLine {
                id: "m1".into(),
                body: "latest page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.attach_presence_provider(Box::new(FakePresence {
            account_id: AccountId("teams:org:1".into()),
            status: PresenceStatus::Available,
        }));
        hub.refresh_live_inbox();
        let titles: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Ada"]);
        assert_eq!(
            hub.account_presence(&AccountId("teams:org:1".into())),
            Some(PresenceStatus::Available)
        );
        assert!(hub.chat_error().is_none());

        hub.open_conversation("ada").expect("open");
        assert_eq!(hub.open_thread().unwrap().lines[0].body, "latest page");
        assert_eq!(hub.visible_conversations()[0].unread_count, 0);

        let alert = hub.note_new_message("ada", 22);
        assert!(alert.badge);
        assert!(!alert.sound);
        assert!(!alert.desktop);
        assert_eq!(hub.visible_conversations()[0].unread_count, 1);

        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(Vec::new()),
            messages: Ok(Vec::new()),
            send_error: Some("send failed".into()),
        }));
        let err = hub.send_conversation_text("ada", "hello").unwrap_err();
        assert_eq!(err.message, "send failed");
        assert_eq!(hub.visible_conversations()[0].title, "Ada");
        assert_eq!(hub.chat_error(), Some("send failed"));
    }

    #[test]
    fn an_empty_page_keeps_the_open_inbox_and_a_sent_line() {
        use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:personal:2".into()),
            health: SessionHealth::Connected,
            conversations: Ok(Vec::new()),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                1,
                "hi",
            )]),
            messages: Ok(vec![ChatLine {
                id: "m1".into(),
                body: "latest page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada"]
        );
        assert!(hub.chat_error().is_none());

        hub.open_conversation("ada").expect("open");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(Vec::new()),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Ada");
        assert_eq!(hub.open_thread().unwrap().lines[0].body, "latest page");
        hub.send_conversation_text("ada", "ping").expect("send");
        assert_eq!(
            hub.open_thread().unwrap().lines.last().unwrap().body,
            "ping"
        );
        hub.close_thread();
        assert!(hub.open_thread().is_none());
        assert_eq!(hub.visible_conversations()[0].title, "Ada");
    }

    #[test]
    fn org_group_call_places_onto_hub_calls_surface() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, SessionHealth};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![
                chat_summary(
                    "ada",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Direct,
                    "Ada",
                    0,
                    "hi",
                ),
                chat_summary(
                    "group",
                    "teams:org:1",
                    ContextKind::Work,
                    ConversationKind::Group,
                    "Group",
                    0,
                    "hi",
                ),
            ]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.refresh_live_inbox();

        assert!(!hub.can_place_call("group"));
        hub.place_call("group").expect("place group");
        assert_eq!(hub.section(), HubSection::Calls);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert_eq!(
            hub.call_video_account().map(|id| id.0.as_str()),
            Some("teams:org:1")
        );
        assert_eq!(
            log.borrow().as_slice(),
            &[
                "place:group".to_string(),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
            ]
        );
    }

    #[test]
    fn active_org_call_shows_tiles_and_shared_screen_on_hub_surface() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{
            CallScreenShare, CallTile, ConversationKind, Participant, SessionHealth,
        };
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        let ada = Participant {
            id: "ada".into(),
            display_name: "Ada".into(),
            email: None,
        };
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                AccountId("teams:org:1".into()),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_media_fixture(
                vec![CallTile {
                    participant: ada.clone(),
                }],
                Some(CallScreenShare { participant: ada }),
            ),
        );
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place");

        let media = hub
            .call_media_surface()
            .expect("Hub Call surface shows media");
        assert_eq!(media.tiles.len(), 1);
        assert_eq!(media.tiles[0].participant.display_name, "Ada");
        assert_eq!(
            media
                .shared_screen
                .as_ref()
                .map(|share| share.participant.display_name.as_str()),
            Some("Ada")
        );
        assert_eq!(hub.section(), HubSection::Calls);
    }

    #[test]
    fn joining_work_teams_meeting_opens_org_call_not_meeting_stage() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::MeetingPlatform;
        use xbabel_store::InMemorySecretStore;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_stage(
            two_teams_config(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(FakeStage {
                opened: std::rc::Rc::clone(&opened),
                muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
                closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
            }),
        )
        .expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        let url = "https://teams.microsoft.com/l/meetup-join/org-room";
        hub.cached_events.push(UnifiedEvent {
            id: "work-meet".into(),
            title: "Townhall".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![AccountId("teams:org:1".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: url.into(),
            }],
            ..UnifiedEvent::default()
        });

        hub.join_event_meeting("work-meet", 11)
            .expect("Org Teams meeting joins as Call");

        assert!(hub.active_stage().is_none(), "must not open MeetingStage");
        assert!(opened.borrow().is_empty(), "stage must stay closed");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert_eq!(
            hub.call_banner().map(|banner| banner.account_id.0.as_str()),
            Some("teams:org:1")
        );
        assert_eq!(hub.section(), HubSection::Calls);
        assert_eq!(
            log.borrow().as_slice(),
            &[
                format!("join:{url}"),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
            ]
        );
    }

    #[test]
    fn joining_personal_teams_meeting_stays_on_meeting_stage() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::MeetingPlatform;
        use xbabel_store::InMemorySecretStore;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_stage(
            two_teams_config(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(FakeStage {
                opened: std::rc::Rc::clone(&opened),
                muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
                closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
            }),
        )
        .expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        let url = "https://teams.live.com/meet/pers-room";
        hub.cached_events.push(UnifiedEvent {
            id: "pers-meet".into(),
            title: "Family".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![AccountId("teams:personal:2".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: url.into(),
            }],
            ..UnifiedEvent::default()
        });

        hub.join_event_meeting("pers-meet", 11)
            .expect("Personal Teams meeting joins MeetingStage");

        assert!(hub.call_banner().is_none(), "must not open a Call");
        assert!(
            log.borrow().is_empty(),
            "Org Call transport must stay quiet"
        );
        assert_eq!(
            hub.active_stage().map(|stage| stage.account_id.0.as_str()),
            Some("teams:personal:2")
        );
        assert_eq!(
            opened.borrow().as_slice(),
            &[(
                AccountId("teams:personal:2".into()),
                ContextKind::Personal,
                url.to_string()
            )]
        );
    }

    #[test]
    fn work_and_personal_unified_events_pick_matching_teams_accounts() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::MeetingPlatform;
        use xbabel_store::InMemorySecretStore;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_stage(
            HubConfig {
                accounts: vec![
                    AccountConfig {
                        id: AccountId("cal:work".into()),
                        display_name: "Cal Work".into(),
                        provider: ProviderKind::ExternalPlugin("caldav".into()),
                        context: ContextKind::Work,
                    },
                    AccountConfig {
                        id: AccountId("cal:pers".into()),
                        display_name: "Cal Pers".into(),
                        provider: ProviderKind::ExternalPlugin("caldav".into()),
                        context: ContextKind::Personal,
                    },
                    AccountConfig {
                        id: AccountId("teams:org:1".into()),
                        display_name: "Work".into(),
                        provider: ProviderKind::TeamsOrg,
                        context: ContextKind::Work,
                    },
                    AccountConfig {
                        id: AccountId("teams:personal:2".into()),
                        display_name: "Personal".into(),
                        provider: ProviderKind::TeamsPersonal,
                        context: ContextKind::Personal,
                    },
                ],
                ..HubConfig::default()
            },
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(FakeStage {
                opened: std::rc::Rc::clone(&opened),
                muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
                closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
            }),
        )
        .expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        let org_url = "https://teams.microsoft.com/l/meetup-join/org-room";
        let pers_url = "https://teams.live.com/meet/pers-room";
        hub.cached_events.extend([
            UnifiedEvent {
                id: "work-cal-meet".into(),
                title: "Work Townhall".into(),
                start_epoch_secs: 10,
                end_epoch_secs: 20,
                source_accounts: vec![AccountId("cal:work".into())],
                meeting_links: vec![MeetingLink {
                    platform: MeetingPlatform::Teams,
                    url: org_url.into(),
                }],
                ..UnifiedEvent::default()
            },
            UnifiedEvent {
                id: "pers-cal-meet".into(),
                title: "Family".into(),
                start_epoch_secs: 30,
                end_epoch_secs: 40,
                source_accounts: vec![AccountId("cal:pers".into())],
                meeting_links: vec![MeetingLink {
                    platform: MeetingPlatform::Teams,
                    url: pers_url.into(),
                }],
                ..UnifiedEvent::default()
            },
        ]);

        hub.join_event_meeting("work-cal-meet", 11)
            .expect("Work UnifiedEvent → Org Call");
        assert_eq!(
            hub.call_banner().map(|banner| banner.account_id.0.as_str()),
            Some("teams:org:1")
        );
        assert!(hub.active_stage().is_none());
        assert_eq!(
            log.borrow().as_slice(),
            &[
                format!("join:{org_url}"),
                "refresh_devices".to_string(),
                "list_cameras".to_string(),
                "select_input:default".to_string(),
                "select_output:default".to_string(),
                "select_camera:default".to_string(),
                "set_mic_settings:auto:false".to_string(),
            ]
        );

        hub.hangup_call(&AccountId("teams:org:1".into()))
            .expect("hangup Org Call");
        hub.join_event_meeting("pers-cal-meet", 31)
            .expect("Personal UnifiedEvent → Personal MeetingStage");
        assert!(hub.call_banner().is_none());
        assert_eq!(
            hub.active_stage().map(|stage| stage.account_id.0.as_str()),
            Some("teams:personal:2")
        );
        assert_eq!(
            opened.borrow().as_slice(),
            &[(
                AccountId("teams:personal:2".into()),
                ContextKind::Personal,
                pers_url.to_string()
            )]
        );
    }

    #[test]
    fn non_teams_meeting_platforms_stay_on_meeting_stage() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::MeetingPlatform;
        use xbabel_store::InMemorySecretStore;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_stage(
            two_teams_config(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(FakeStage {
                opened: std::rc::Rc::clone(&opened),
                muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
                closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
            }),
        )
        .expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));

        let platforms = [
            (
                "meet",
                MeetingPlatform::GoogleMeet,
                "https://meet.google.com/abc-defg-hij",
            ),
            (
                "zoom",
                MeetingPlatform::Zoom,
                "https://company.zoom.us/j/123456789",
            ),
            (
                "jitsi",
                MeetingPlatform::Jitsi,
                "https://meet.jit.si/xbabel-sync",
            ),
            (
                "talk",
                MeetingPlatform::NextcloudTalk,
                "https://cloud.work.lan/apps/spreed/?call=abc",
            ),
            (
                "bbb",
                MeetingPlatform::BigBlueButton,
                "https://bbb.example.org/rooms/abc-123/join",
            ),
        ];
        for (id, platform, url) in platforms {
            hub.cached_events.push(UnifiedEvent {
                id: id.into(),
                title: id.into(),
                start_epoch_secs: 10,
                end_epoch_secs: 20,
                source_accounts: vec![AccountId("teams:org:1".into())],
                meeting_links: vec![MeetingLink {
                    platform,
                    url: url.into(),
                }],
                ..UnifiedEvent::default()
            });
            hub.join_event_meeting(id, 11)
                .unwrap_or_else(|err| panic!("{id} should open MeetingStage: {err}"));
            assert!(hub.call_banner().is_none(), "{id} must not become a Call");
            assert_eq!(
                hub.active_stage().map(|stage| stage.link.platform),
                Some(platform),
                "{id} must stay on MeetingStage"
            );
            hub.leave_stage()
                .unwrap_or_else(|err| panic!("leave {id}: {err}"));
        }
        assert!(
            log.borrow().is_empty(),
            "Org Call transport must stay quiet"
        );
        assert_eq!(opened.borrow().len(), 5);
    }

    #[test]
    fn conversations_and_channels_stay_readable_beside_active_call() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ChannelSummary, ConversationKind, ConversationSummary};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected_with_channels(
                AccountId("teams:org:1".into()),
                vec![ConversationSummary {
                    id: "ada".into(),
                    account_id: AccountId("teams:org:1".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
                vec![ChannelSummary {
                    id: "general".into(),
                    account_id: AccountId("teams:org:1".into()),
                    title: "General".into(),
                    unread_count: 0,
                    latest_line: "pinned".into(),
                }],
            )
            .with_conversation_messages(
                "ada",
                vec![ChatLine::plain("m1", "still readable")],
                1,
            ),
        );
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place");

        assert_eq!(hub.visible_conversations()[0].title, "Ada");
        assert_eq!(hub.visible_channels()[0].title, "General");
        hub.set_section(HubSection::Chats);
        hub.open_conversation("ada")
            .expect("Conversation stays readable beside the Call");
        assert_eq!(
            hub.open_thread()
                .map(|thread| thread.lines[0].body.as_str()),
            Some("still readable")
        );
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn org_direct_call_answers_and_quiet_hours_keep_banner() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let mut config = two_teams_config();
        config.work_quiet_hours.enabled = true;
        config.work_quiet_hours.active_start_hour = 8;
        config.work_quiet_hours.active_end_hour = 18;
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.attach_call_provider(Box::new(FakeCall {
            account_id: AccountId("teams:org:1".into()),
            state: None,
        }));
        hub.refresh_live_inbox();
        assert!(hub.can_place_call("ada"));
        hub.place_call("ada").expect("place");
        assert_eq!(hub.section(), HubSection::Calls);
        hub.hangup_call(&AccountId("teams:org:1".into()))
            .expect("hangup");
        let alert = hub.receive_incoming_call(&AccountId("teams:org:1".into()), 22);
        assert!(alert.badge);
        assert!(!alert.sound);
        assert!(!alert.desktop);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );
        hub.answer_call(&AccountId("teams:org:1".into()))
            .expect("answer");
        assert_eq!(hub.section(), HubSection::Calls);
        hub.mute_call(&AccountId("teams:org:1".into()), true)
            .expect("mute");
    }

    #[test]
    fn accepting_incoming_on_busy_account_ends_active_call() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.attach_call_provider(Box::new(FakeCall {
            account_id: AccountId("teams:org:1".into()),
            state: None,
        }));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("active call");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );

        let alert = hub.receive_incoming_call(&AccountId("teams:org:1".into()), 12);
        assert!(alert.badge);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );

        hub.answer_call(&AccountId("teams:org:1".into()))
            .expect("accept replaces active");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert_eq!(hub.section(), HubSection::Calls);
    }

    struct AnswerFailsCall {
        account_id: AccountId,
    }

    impl CallProvider for AnswerFailsCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            None
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            Err(ProviderError::new("ring gone"))
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn failed_busy_accept_keeps_state_consistent_and_shows_the_error() {
        use xbabel_core::{IncomingCallOffer, Participant};

        let account = AccountId("teams:org:1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
        hub.attach_call_provider(Box::new(AnswerFailsCall {
            account_id: account.clone(),
        }));
        hub.apply_call_event(
            account.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        hub.set_active_call_conversation(Some("old".into()));
        assert!(hub.blocks_teams_join(&account));
        let offer = IncomingCallOffer {
            ring_id: 7,
            caller: Participant {
                id: "ada".into(),
                display_name: "Ada".into(),
                email: None,
            },
            conversation_id: Some("new".into()),
            video: false,
            is_group: false,
            subject: None,
        };
        hub.receive_incoming_call_offer(&account, offer, 12);

        let err = hub
            .answer_call_with_media(&account, xbabel_core::CallStartMedia::Audio)
            .expect_err("answer fails");

        assert_eq!(err.message, "ring gone");
        assert!(!hub.blocks_teams_join(&account), "active call was hung up");
        assert_eq!(hub.active_call_conversation_id(), None);
        assert!(
            hub.incoming_call_banner().is_some(),
            "offer stays answerable"
        );
        assert_eq!(hub.chat_error(), Some("ring gone"));
    }

    #[test]
    fn ring_ended_with_other_ring_id_keeps_the_current_offer() {
        use xbabel_core::{CallEndKind, CallEvent, IncomingCallOffer, Participant};

        let account = AccountId("teams:org:1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
        let offer = IncomingCallOffer {
            ring_id: 7,
            caller: Participant {
                id: "ada".into(),
                display_name: "Ada".into(),
                email: None,
            },
            conversation_id: None,
            video: false,
            is_group: false,
            subject: None,
        };
        hub.receive_incoming_call_offer(&account, offer, 12);

        hub.apply_call_event(
            account.clone(),
            CallEvent::RingEnded {
                ring_id: 8,
                kind: CallEndKind::Cancelled,
                answered_by: None,
            },
        );
        assert!(
            hub.incoming_call_banner().is_some(),
            "other ring must not clear"
        );

        hub.apply_call_event(
            account,
            CallEvent::RingEnded {
                ring_id: 7,
                kind: CallEndKind::Cancelled,
                answered_by: None,
            },
        );
        assert!(hub.incoming_call_banner().is_none());
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn rejecting_incoming_on_busy_account_leaves_active_call() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.attach_call_provider(Box::new(FakeCall {
            account_id: AccountId("teams:org:1".into()),
            state: None,
        }));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("active call");
        hub.receive_incoming_call(&AccountId("teams:org:1".into()), 12);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );

        hub.reject_call(&AccountId("teams:org:1".into()))
            .expect("reject leaves active");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert_eq!(
            hub.call_video_account().map(|id| id.0.as_str()),
            Some("teams:org:1")
        );
    }

    #[test]
    fn org_call_leaves_other_account_untouched() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let config = two_teams_config();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:personal:2".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "home",
                "teams:personal:2",
                ContextKind::Personal,
                ConversationKind::Direct,
                "Home",
                0,
                "hi",
            )]),
            messages: Ok(vec![xbabel_core::ChatLine {
                id: "1".into(),
                body: "personal still here".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.attach_call_provider(Box::new(FakeCall {
            account_id: AccountId("teams:org:1".into()),
            state: None,
        }));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("org call");

        hub.open_conversation("home")
            .expect("Personal Conversation stays openable during Org Call");
        assert_eq!(
            hub.open_thread().unwrap().lines[0].body,
            "personal still here"
        );
        assert!(!hub.can_place_call("home"));
        assert_eq!(
            hub.call_banner().map(|b| b.account_id.0.as_str()),
            Some("teams:org:1")
        );
    }

    struct LockStage {
        lock: std::sync::Arc<std::sync::Mutex<xbabel_core::ChromiumProfileLock>>,
        held: Vec<String>,
        opens: Vec<String>,
    }

    impl MeetingStageController for LockStage {
        fn open_stage(
            &mut self,
            account_id: &AccountId,
            link: &MeetingLink,
        ) -> Result<(), ProviderError> {
            self.lock
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .try_acquire(&account_id.0)?;
            self.held.push(account_id.0.clone());
            self.opens.push(link.url.clone());
            Ok(())
        }
        fn toggle_mute(&mut self) -> Result<String, ProviderError> {
            Ok("stumm".into())
        }
        fn close_stage(&mut self) -> Result<(), ProviderError> {
            let mut guard = self.lock.lock().unwrap_or_else(|err| err.into_inner());
            for id in self.held.drain(..) {
                guard.release(&id);
            }
            Ok(())
        }
    }

    fn two_teams_config() -> HubConfig {
        HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams:org:1".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("teams:personal:2".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        }
    }

    #[test]
    fn teams_meeting_borrows_the_session_and_a_connected_call_blocks_join() {
        use xbabel_core::{ConversationKind, MeetingPlatform, SessionHealth};
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let stage = LockStage {
            lock: std::sync::Arc::new(std::sync::Mutex::new(
                xbabel_core::ChromiumProfileLock::default(),
            )),
            held: Vec::new(),
            opens: Vec::new(),
        };
        let mut hub = HubController::boot_with_stage(
            two_teams_config(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(vec![ChatLine {
                id: "m".into(),
                body: "page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:personal:2".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "home",
                "teams:personal:2",
                ContextKind::Personal,
                ConversationKind::Direct,
                "Home",
                0,
                "yo",
            )]),
            messages: Ok(vec![ChatLine {
                id: "p".into(),
                body: "personal page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.attach_call_provider(Box::new(FakeCall {
            account_id: AccountId("teams:org:1".into()),
            state: None,
        }));
        hub.refresh_live_inbox();
        let teams_event = UnifiedEvent {
            id: "meet".into(),
            title: "Teams".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![AccountId("teams:org:1".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/abc".into(),
            }],
            ..UnifiedEvent::default()
        };
        hub.cached_events.push(teams_event);
        hub.place_call("ada").expect("call");
        let blocked = hub.join_event_meeting("meet", 10).unwrap_err();
        assert!(blocked.message.contains("blockiert"));
        hub.hangup_call(&AccountId("teams:org:1".into()))
            .expect("hangup");
        hub.join_event_meeting("meet", 11).expect("borrow");
        assert!(hub.send_conversation_text("ada", "nope").is_err());
        assert!(hub.open_conversation("ada").is_err());
        assert_eq!(hub.visible_conversations()[0].title, "Ada");
        hub.receive_incoming_call(&AccountId("teams:org:1".into()), 12);
        assert!(hub.incoming_call_on_meeting_stage());
        assert!(hub.call_banner().is_none());
        hub.open_conversation("home").expect("other account");
        assert!(!hub.can_place_call("home"));
        assert!(hub.join_event_meeting("meet", 12).is_err());
        hub.leave_stage().expect("leave");
        hub.open_conversation("ada").expect("restored");
    }

    #[test]
    fn teams_join_reuses_the_live_session_and_leave_returns_the_client() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, MeetingPlatform, SessionHealth};

        let reused = Rc::new(RefCell::new(Vec::new()));
        let returned = Rc::new(RefCell::new(Vec::new()));
        let spawned = Rc::new(RefCell::new(Vec::new()));
        let lock = std::sync::Arc::new(std::sync::Mutex::new(
            xbabel_core::ChromiumProfileLock::default(),
        ));
        let partition = stage_partition_name(&AccountId("teams:org:1".into()), ContextKind::Work);
        lock.lock()
            .unwrap_or_else(|err| err.into_inner())
            .try_acquire(&partition)
            .expect("session holds the partition");

        let store = SqliteHubStore::open_in_memory().expect("store");
        let stage = ReuseStage {
            lock: std::sync::Arc::clone(&lock),
            partition,
            reused: Rc::clone(&reused),
            returned: Rc::clone(&returned),
            spawned: Rc::clone(&spawned),
        };
        let mut hub = HubController::boot_with_stage(
            two_teams_config(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot");
        hub.note_live_session(AccountId("teams:org:1".into()), 9333);
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(vec![ChatLine {
                id: "m".into(),
                body: "page".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }]),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        hub.cached_events.push(UnifiedEvent {
            id: "meet".into(),
            title: "Teams".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![AccountId("teams:org:1".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/abc".into(),
            }],
            ..UnifiedEvent::default()
        });

        hub.join_event_meeting("meet", 11).expect("reuse");
        assert_eq!(
            reused.borrow().as_slice(),
            [(
                9333_u16,
                "https://teams.microsoft.com/l/meetup-join/abc".to_string()
            )]
        );
        assert!(spawned.borrow().is_empty());
        assert!(hub.send_conversation_text("ada", "wait").is_err());
        hub.leave_stage().expect("return");
        assert_eq!(
            returned.borrow().as_slice(),
            ["https://teams.cloud.microsoft/"]
        );
        assert!(
            lock.lock()
                .unwrap_or_else(|err| err.into_inner())
                .try_acquire(&stage_partition_name(
                    &AccountId("teams:org:1".into()),
                    ContextKind::Work
                ))
                .is_err(),
            "the live session still owns the partition"
        );
        hub.open_conversation("ada").expect("client again");
    }

    #[test]
    fn outgoing_call_stays_dialing_until_connected_and_controls_follow_the_state() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, SessionHealth};

        let placed = Rc::new(RefCell::new(Vec::new()));
        let state = Rc::new(RefCell::new(None));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.attach_call_provider(Box::new(RecordingCall {
            account_id: AccountId("teams:org:1".into()),
            placed: Rc::clone(&placed),
            state: Rc::clone(&state),
        }));
        hub.refresh_live_inbox();
        hub.place_call("ada").expect("place");
        assert_eq!(placed.borrow().as_slice(), ["ada"]);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );
        assert!(hub.call_video_account().is_none());
        let dialing = hub.call_actions();
        assert!(dialing.hangup);
        assert!(!dialing.answer && !dialing.reject && !dialing.mute);

        *state.borrow_mut() = Some(CallState::Connected);
        hub.follow_call_state();
        assert_eq!(hub.section(), HubSection::Calls);
        assert_eq!(
            hub.call_video_account().map(|id| id.0.as_str()),
            Some("teams:org:1")
        );
        let connected = hub.call_actions();
        assert!(connected.mute && connected.hangup);
        assert!(!connected.answer && !connected.reject);
    }

    #[test]
    fn provider_errors_stay_visible_and_a_down_session_keeps_each_presence() {
        use xbabel_core::{ConversationKind, SessionHealth};

        let mut config = two_teams_config();
        config.work_quiet_hours.enabled = true;
        config.work_quiet_hours.active_start_hour = 8;
        config.work_quiet_hours.active_end_hour = 18;
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "ada".into(),
                account_id: AccountId("teams:org:1".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 1,
                latest_line: "cached".into(),
                latest_from_self: false,
                presence: Some(PresenceStatus::Busy),
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .unwrap();
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.note_live_session(AccountId("teams:org:1".into()), 9333);
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Err("cdp down".into()),
            messages: Err("thread down".into()),
            send_error: None,
        }));
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:personal:2".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "home",
                "teams:personal:2",
                ContextKind::Personal,
                ConversationKind::Direct,
                "Home",
                0,
                "yo",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        assert_eq!(hub.chat_error(), Some("cdp down"));
        assert_eq!(hub.visible_conversations()[0].title, "Ada");
        let _ = hub.open_conversation("ada");
        assert_eq!(hub.chat_error(), Some("thread down"));

        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![
                ConversationSummary {
                    id: "ada".into(),
                    account_id: AccountId("teams:org:1".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 4,
                    latest_line: "live".into(),
                    latest_from_self: false,
                    presence: Some(PresenceStatus::Busy),
                    direct_participant_email: None,
                    direct_participant_id: None,
                },
                ConversationSummary {
                    id: "bob".into(),
                    account_id: AccountId("teams:org:1".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Bob".into(),
                    unread_count: 0,
                    latest_line: "there".into(),
                    latest_from_self: false,
                    presence: Some(PresenceStatus::Available),
                    direct_participant_email: None,
                    direct_participant_id: None,
                },
            ]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.attach_presence_provider(Box::new(FakePresence {
            account_id: AccountId("teams:org:1".into()),
            status: PresenceStatus::Away,
        }));
        hub.refresh_live_inbox_at(22);
        let ada = hub
            .visible_conversations()
            .iter()
            .copied()
            .find(|chat| chat.id == "ada")
            .expect("ada");
        let bob = hub
            .visible_conversations()
            .iter()
            .copied()
            .find(|chat| chat.id == "bob")
            .expect("bob");
        assert_eq!(ada.presence, Some(PresenceStatus::Busy));
        assert_eq!(bob.presence, Some(PresenceStatus::Available));
        assert_eq!(
            hub.account_presence(&AccountId("teams:org:1".into())),
            Some(PresenceStatus::Away)
        );
        let alerts = hub.take_message_alerts();
        assert_eq!(alerts.len(), 1);
        assert!(alerts[0].badge);
        assert!(!alerts[0].sound && !alerts[0].desktop);

        hub.observe_session_health(&AccountId("teams:org:1".into()), SessionHealth::Offline);
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: AccountId("teams:org:1".into()),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "gone",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Gone",
                0,
                "wiped",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));
        hub.refresh_live_inbox();
        assert!(
            hub.visible_conversations()
                .iter()
                .any(|chat| chat.id == "ada")
        );
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .find(|chat| chat.id == "ada")
                .and_then(|chat| chat.presence),
            Some(PresenceStatus::Busy)
        );
    }

    struct RecordingCall {
        account_id: AccountId,
        placed: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        state: std::rc::Rc<std::cell::RefCell<Option<CallState>>>,
    }

    impl CallProvider for RecordingCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            *self.state.borrow()
        }
        fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
            self.placed.borrow_mut().push(conversation_id.to_string());
            *self.state.borrow_mut() = Some(CallState::Dialing);
            Ok(())
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            *self.state.borrow_mut() = Some(CallState::Connected);
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            *self.state.borrow_mut() = Some(CallState::Ended);
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            *self.state.borrow_mut() = Some(CallState::Ended);
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    struct ReuseStage {
        lock: std::sync::Arc<std::sync::Mutex<xbabel_core::ChromiumProfileLock>>,
        partition: String,
        reused: std::rc::Rc<std::cell::RefCell<Vec<(u16, String)>>>,
        returned: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        spawned: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    }

    impl MeetingStageController for ReuseStage {
        fn open_stage(
            &mut self,
            account_id: &AccountId,
            link: &MeetingLink,
        ) -> Result<(), ProviderError> {
            self.lock
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .try_acquire(&self.partition)
                .map_err(|_| {
                    ProviderError::new(format!(
                        "Chromium-Profil '{}' ist bereits geöffnet",
                        self.partition
                    ))
                })?;
            self.spawned
                .borrow_mut()
                .push(format!("{} {}", account_id.0, link.url));
            Ok(())
        }

        fn show_borrowed_session(
            &mut self,
            _account_id: &AccountId,
            _context: ContextKind,
            link: &MeetingLink,
            debug_port: u16,
        ) -> Result<(), ProviderError> {
            self.reused
                .borrow_mut()
                .push((debug_port, link.url.clone()));
            Ok(())
        }

        fn return_borrowed_session(&mut self, return_url: &str) -> Result<(), ProviderError> {
            self.returned.borrow_mut().push(return_url.to_string());
            Ok(())
        }

        fn toggle_mute(&mut self) -> Result<String, ProviderError> {
            Ok("stumm".into())
        }

        fn close_stage(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn adds_ics_and_caldav_sources_storing_password_only_in_secret_store() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use xbabel_calendar::caldav::DiscoveredCalendar;
        use xbabel_store::{InMemorySecretStore, load_config};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock ics");
        let addr = listener.local_addr().expect("addr");
        let handle = std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                let body = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:ics-1@xbabel\r\nSUMMARY:Synced Holiday\r\nDTSTART:20261201T120000Z\r\nDTEND:20261201T130000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.write_all(resp.as_bytes());
            }
        });

        let dir = tempfile::tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let secrets = InMemorySecretStore::default();

        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(secrets),
        )
        .expect("boot");

        let ics_id = hub
            .add_ics_source(
                "Holidays",
                &format!("http://{addr}/holidays.ics"),
                ContextKind::Personal,
                "#2DD4BF",
            )
            .expect("add ics");

        hub.add_caldav_sources(
            "iCloud",
            "joe@icloud.example.com",
            "super-secret-app-pw",
            ContextKind::Personal,
            vec![DiscoveredCalendar {
                name: "Family".into(),
                url: "https://caldav.icloud.com/123/calendars/family/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("add caldav");

        let saved_toml = std::fs::read_to_string(&cfg_path).expect("read config.toml");
        assert!(!saved_toml.contains("super-secret-app-pw"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.calendar_sources.len(), 2);

        hub.toggle_calendar_source(&ics_id, false)
            .expect("disable ics");
        assert!(!hub.config().calendar_sources[0].enabled);
        hub.toggle_calendar_source(&ics_id, true)
            .expect("enable ics");
        hub.set_source_color(&ics_id, "#FB923C").expect("set color");
        assert_eq!(hub.config().calendar_sources[0].color_hex, "#FB923C");

        // Disable CalDAV source so sync_now only fetches our local mock ICS server.
        let caldav_id = hub.config().calendar_sources[1].id.clone();
        hub.toggle_calendar_source(&caldav_id, false)
            .expect("disable caldav");

        let now = chrono::Utc::now().timestamp();
        let report = hub.sync_now(now).expect("sync_now");
        handle.join().expect("mock join");
        assert_eq!(report.synced_sources, 1);
        assert!(
            hub.visible_events()
                .iter()
                .any(|e| e.title == "Synced Holiday")
        );

        // Toggling the source off hides its events immediately.
        hub.toggle_calendar_source(&ics_id, false)
            .expect("disable ics");
        assert!(hub.visible_events().is_empty());
    }

    #[test]
    fn surfaces_sync_error_without_dropping_cached_events() {
        use xbabel_store::InMemorySecretStore;

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "cached-1".into(),
                title: "Cached Meeting".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                source_accounts: vec![AccountId("acc-1".into())],
                source_ids: vec!["src-1".into()],
                ..UnifiedEvent::default()
            })
            .expect("seed cached event");

        let mut hub = HubController::boot_with_secrets(
            HubConfig {
                calendar_sources: vec![CalendarSourceConfig {
                    id: "src-1".into(),
                    account_id: AccountId("acc-1".into()),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Work,
                    name: "Unreachable ICS".into(),
                    color_hex: "#EF4444".into(),
                    enabled: true,
                    writable: false,
                    url: "http://127.0.0.1:9/dead.ics".into(),
                    username: None,
                }],
                ..HubConfig::default()
            },
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let report = hub.sync_now(1_700_000_000).expect("sync returns report");
        assert_eq!(report.errors.len(), 1);
        assert_eq!(hub.last_sync_errors().len(), 1);
        assert_eq!(hub.visible_events().len(), 1);
        assert_eq!(hub.visible_events()[0].title, "Cached Meeting");
    }

    #[test]
    fn navigates_anchor_date_and_filters_events_per_view() {
        use chrono::{NaiveDate, TimeZone, Utc};

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let day1 = Utc
            .with_ymd_and_hms(2026, 12, 1, 9, 0, 0)
            .unwrap()
            .timestamp();
        let day5 = Utc
            .with_ymd_and_hms(2026, 12, 5, 11, 0, 0)
            .unwrap()
            .timestamp();
        let next_month = Utc
            .with_ymd_and_hms(2027, 1, 10, 14, 0, 0)
            .unwrap()
            .timestamp();

        for (id, title, start) in [
            ("d1", "Day 1", day1),
            ("d5", "Day 5", day5),
            ("m2", "Next Month", next_month),
        ] {
            store
                .upsert_unified_event(&UnifiedEvent {
                    id: id.into(),
                    title: title.into(),
                    start_epoch_secs: start,
                    end_epoch_secs: start + 3600,
                    ..UnifiedEvent::default()
                })
                .expect("seed");
        }

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());

        hub.set_calendar_view(CalendarView::Day);
        assert_eq!(hub.events_for_active_view().len(), 1);
        assert_eq!(hub.events_for_active_view()[0].id, "d1");

        hub.set_calendar_view(CalendarView::Week);
        assert_eq!(hub.events_for_active_view().len(), 2);

        hub.set_calendar_view(CalendarView::Month);
        assert_eq!(hub.events_for_active_view().len(), 2);

        hub.step_period(1);
        assert_eq!(
            hub.anchor_date(),
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
        );
        assert_eq!(hub.events_for_active_view().len(), 1);
        assert_eq!(hub.events_for_active_view()[0].id, "m2");

        hub.set_calendar_view(CalendarView::Agenda);
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
        assert_eq!(hub.events_for_active_view().len(), 3);
    }

    #[test]
    fn creates_event_in_context_default_calendar_with_jitsi_link_and_extra_targets() {
        use chrono::{NaiveDate, TimeZone, Utc};
        use xbabel_calendar::layout::SimpleRepeat;
        use xbabel_core::MeetingPlatform;

        let config = HubConfig {
            work_default_calendar_id: Some("src-work".into()),
            accounts: vec![
                AccountConfig {
                    id: AccountId("acc-work".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("acc-work-2".into()),
                    display_name: "Work 2".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("acc-ics".into()),
                    display_name: "Work ICS".into(),
                    provider: ProviderKind::ExternalPlugin("ics".into()),
                    context: ContextKind::Work,
                },
            ],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-work".into(),
                    account_id: AccountId("acc-work".into()),
                    kind: CalendarSourceKind::CalDav,
                    context: ContextKind::Work,
                    name: "Work Main".into(),
                    color_hex: "#F5C542".into(),
                    enabled: true,
                    writable: true,
                    url: String::new(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-work-2".into(),
                    account_id: AccountId("acc-work-2".into()),
                    kind: CalendarSourceKind::CalDav,
                    context: ContextKind::Work,
                    name: "Work Team".into(),
                    color_hex: "#2DD4BF".into(),
                    enabled: true,
                    writable: true,
                    url: String::new(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-ics".into(),
                    account_id: AccountId("acc-ics".into()),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Work,
                    name: "Read Only ICS".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: false,
                    url: String::new(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-ro".into(),
                title: "Holiday ICS".into(),
                start_epoch_secs: 100,
                end_epoch_secs: 200,
                read_only: true,
                source_ids: vec!["src-ics".into()],
                source_accounts: vec![AccountId("acc-ics".into())],
                ..UnifiedEvent::default()
            })
            .expect("seed read-only");

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);

        let start = Utc
            .with_ymd_and_hms(2026, 12, 2, 10, 0, 0)
            .unwrap()
            .timestamp();
        let created = hub
            .create_event(EventDraft {
                title: "Design Review".into(),
                start_epoch_secs: start,
                end_epoch_secs: start + 3600,
                location: None,
                description: None,
                repeat: SimpleRepeat::Weekly,
                meeting_link: MeetingLinkChoice::Jitsi,
                extra_target_source_ids: vec!["src-work-2".into(), "src-ics".into()],
            })
            .expect("create event");

        assert_eq!(created.source_ids, vec!["src-work", "src-work-2"]);
        assert_eq!(created.meeting_links[0].platform, MeetingPlatform::Jitsi);
        assert!(hub.visible_events().iter().any(|e| e.id == created.id));

        hub.select_event("ev-ro");
        let err = hub
            .rsvp_selected_event(xbabel_core::RsvpStatus::Accepted)
            .expect_err("read-only rsvp must fail");
        assert!(err.to_string().to_lowercase().contains("read-only"));

        let _ = NaiveDate::from_ymd_opt(2026, 12, 2);
    }

    #[test]
    fn rsvp_and_conflict_lookup_work_through_hub_controller() {
        use xbabel_core::RsvpStatus;

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let a = UnifiedEvent {
            id: "ev-a".into(),
            title: "Call A".into(),
            start_epoch_secs: 9 * 3600,
            end_epoch_secs: 10 * 3600,
            read_only: false,
            ..UnifiedEvent::default()
        };
        let b = UnifiedEvent {
            id: "ev-b".into(),
            title: "Call B".into(),
            start_epoch_secs: 9 * 3600 + 1800,
            end_epoch_secs: 10 * 3600 + 1800,
            read_only: false,
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&a).expect("seed a");
        store.upsert_unified_event(&b).expect("seed b");

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.select_event("ev-a");

        let conflicts = hub.selected_event_conflicts();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].id, "ev-b");

        hub.rsvp_selected_event(RsvpStatus::Accepted)
            .expect("rsvp accepted");
        assert_eq!(
            hub.selected_event().and_then(|e| e.rsvp_status),
            Some(RsvpStatus::Accepted)
        );
    }

    struct FakeStage {
        opened: std::rc::Rc<std::cell::RefCell<Vec<(AccountId, ContextKind, String)>>>,
        muted: std::rc::Rc<std::cell::RefCell<bool>>,
        closed: std::rc::Rc<std::cell::RefCell<usize>>,
    }

    impl xbabel_stage::MeetingStageController for FakeStage {
        fn open_stage(
            &mut self,
            account_id: &AccountId,
            link: &MeetingLink,
        ) -> Result<(), xbabel_core::ProviderError> {
            self.open_stage_in_context(account_id, ContextKind::Personal, link, None)
        }

        fn open_stage_in_context(
            &mut self,
            account_id: &AccountId,
            context: ContextKind,
            link: &MeetingLink,
            _talk_base_url: Option<&str>,
        ) -> Result<(), xbabel_core::ProviderError> {
            self.opened
                .borrow_mut()
                .push((account_id.clone(), context, link.url.clone()));
            Ok(())
        }

        fn toggle_mute(&mut self) -> Result<String, xbabel_core::ProviderError> {
            let mut muted = self.muted.borrow_mut();
            *muted = !*muted;
            Ok(if *muted {
                "muted".to_string()
            } else {
                "unmuted".to_string()
            })
        }

        fn close_stage(&mut self) -> Result<(), xbabel_core::ProviderError> {
            *self.closed.borrow_mut() += 1;
            Ok(())
        }
    }

    #[test]
    fn joins_event_into_stage_tracks_active_state_and_leaves_cleanly() {
        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
        let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work-teams".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let ev = UnifiedEvent {
            id: "ev-join".into(),
            title: "Architecture Sync".into(),
            start_epoch_secs: 10_000,
            end_epoch_secs: 11_800,
            source_accounts: vec![AccountId("work-teams".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/arch".into(),
            }],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&ev).expect("seed join event");

        let stage = FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted: std::rc::Rc::clone(&muted),
            closed: std::rc::Rc::clone(&closed),
        };
        let mut hub = HubController::boot_with_stage(
            config,
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot with stage");

        assert!(hub.active_stage().is_none());
        hub.join_event_meeting("ev-join", 10_005)
            .expect("join meeting");
        let active = hub.active_stage().expect("MeetingStage after join").clone();
        assert_eq!(active.event_id, "ev-join");
        assert_eq!(active.title, "Architecture Sync");
        assert_eq!(active.link.platform, MeetingPlatform::Teams);
        assert_eq!(active.started_epoch_secs, 10_005);
        assert_eq!(opened.borrow().len(), 1);
        assert_eq!(opened.borrow()[0].1, ContextKind::Work);

        let mute_res = hub.toggle_stage_mute().expect("toggle mute");
        assert_eq!(mute_res, "muted");
        assert!(hub.active_stage().unwrap().muted);

        hub.leave_stage().expect("leave stage");
        assert!(hub.active_stage().is_none());
        assert_eq!(*closed.borrow(), 1);
    }

    struct ErrStage;

    impl xbabel_stage::MeetingStageController for ErrStage {
        fn open_stage(
            &mut self,
            _account_id: &AccountId,
            _link: &MeetingLink,
        ) -> Result<(), xbabel_core::ProviderError> {
            Err(xbabel_core::ProviderError::new("Stage spawn failed"))
        }

        fn toggle_mute(&mut self) -> Result<String, xbabel_core::ProviderError> {
            Err(xbabel_core::ProviderError::new("no stage"))
        }

        fn close_stage(&mut self) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn join_event_meeting_surfaces_stage_error_and_keeps_stage_inactive() {
        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-talk-fail".into(),
                title: "Talk Call".into(),
                start_epoch_secs: 10_000,
                end_epoch_secs: 11_800,
                meeting_links: vec![MeetingLink {
                    platform: MeetingPlatform::NextcloudTalk,
                    url: "https://cloud.work.lan/apps/spreed/?call=x".into(),
                }],
                ..UnifiedEvent::default()
            })
            .expect("seed");
        let mut hub = HubController::boot_with_stage(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(ErrStage),
        )
        .expect("boot");
        let err = hub
            .join_event_meeting("ev-talk-fail", 10_005)
            .expect_err("stage open must fail");
        assert!(err.message.contains("Stage spawn failed"));
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn join_talk_event_uses_talk_account_and_mute_leave_work() {
        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
        let closed = std::rc::Rc::new(std::cell::RefCell::new(0));
        let stage = FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted: std::rc::Rc::clone(&muted),
            closed: std::rc::Rc::clone(&closed),
        };

        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot_with_stage(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot");
        hub.add_talk_account(
            "Work Talk",
            "https://cloud.work.lan",
            "joe",
            "app-token",
            ContextKind::Work,
        )
        .expect("talk account");
        let talk_account_id = hub.config().talk_accounts[0].account_id.clone();
        hub.store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-talk-join".into(),
                title: "Standup".into(),
                start_epoch_secs: 10_000,
                end_epoch_secs: 11_800,
                source_accounts: vec![talk_account_id.clone()],
                meeting_links: vec![MeetingLink {
                    platform: MeetingPlatform::NextcloudTalk,
                    url: "https://cloud.work.lan/apps/spreed/?call=abc".into(),
                }],
                ..UnifiedEvent::default()
            })
            .expect("seed");
        hub.refresh_from_store().expect("refresh");

        hub.join_event_meeting("ev-talk-join", 10_001)
            .expect("join");
        let active = hub.active_stage().expect("MeetingStage after join");
        assert_eq!(active.account_id, talk_account_id);
        assert_eq!(active.link.platform, MeetingPlatform::NextcloudTalk);
        hub.toggle_stage_mute().expect("mute");
        assert!(hub.active_stage().unwrap().muted);
        hub.leave_stage().expect("leave");
        assert!(hub.active_stage().is_none());
        assert_eq!(*closed.borrow(), 1);
    }

    #[test]
    fn polls_pre_join_reminders_respecting_work_quiet_hours() {
        let mut config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-cal".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-cal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        config.work_quiet_hours.enabled = true;
        config.work_quiet_hours.active_start_hour = 8;
        config.work_quiet_hours.active_end_hour = 18;

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let work_ev = UnifiedEvent {
            id: "ev-w".into(),
            title: "Work Standup".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            source_accounts: vec![AccountId("work-cal".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/work-standup".into(),
            }],
            ..UnifiedEvent::default()
        };
        let pers_ev = UnifiedEvent {
            id: "ev-p".into(),
            title: "Dentist Call".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            source_accounts: vec![AccountId("pers-cal".into())],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&work_ev).unwrap();
        store.upsert_unified_event(&pers_ev).unwrap();

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

        // At 21:00 only Personal reminder triggers; Work stays silent.
        let due_evening = hub.poll_reminders(19_800, 21);
        assert_eq!(due_evening.len(), 1);
        assert_eq!(due_evening[0].event_id, "ev-p");
        assert_eq!(
            hub.active_reminder().map(|r| r.event_id.as_str()),
            Some("ev-p")
        );

        hub.dismiss_reminder("ev-p");
        assert!(hub.active_reminder().is_none());

        // At 09:00 Work reminder triggers cleanly.
        let due_morning = hub.poll_reminders(19_800, 9);
        assert_eq!(due_morning.len(), 1);
        assert_eq!(due_morning[0].event_id, "ev-w");
    }

    #[test]
    fn command_palette_searches_events_offline_via_fts5_respecting_context() {
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-cal".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-cal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let work_arch = UnifiedEvent {
            id: "ev-arch-work".into(),
            title: "Architecture Review".into(),
            start_epoch_secs: 30_000,
            end_epoch_secs: 33_600,
            source_accounts: vec![AccountId("work-cal".into())],
            ..UnifiedEvent::default()
        };
        let pers_arch = UnifiedEvent {
            id: "ev-arch-pers".into(),
            title: "Archery Practice".into(),
            start_epoch_secs: 40_000,
            end_epoch_secs: 43_600,
            source_accounts: vec![AccountId("pers-cal".into())],
            ..UnifiedEvent::default()
        };
        let lunch = UnifiedEvent {
            id: "ev-lunch".into(),
            title: "Team Lunch".into(),
            start_epoch_secs: 50_000,
            end_epoch_secs: 53_600,
            source_accounts: vec![AccountId("work-cal".into())],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&work_arch).unwrap();
        store.upsert_unified_event(&pers_arch).unwrap();
        store.upsert_unified_event(&lunch).unwrap();

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

        let all_hits = hub.search_palette("arch").expect("search all");
        let event_ids: Vec<&str> = all_hits
            .iter()
            .filter_map(|item| match item {
                PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(event_ids, vec!["ev-arch-work", "ev-arch-pers"]);

        hub.set_context_filter(ContextFilter::Work);
        let work_hits = hub.search_palette("arch").expect("search work");
        let work_ids: Vec<&str> = work_hits
            .iter()
            .filter_map(|item| match item {
                PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(work_ids, vec!["ev-arch-work"]);

        hub.set_context_filter(ContextFilter::Personal);
        let pers_hits = hub.search_palette("arch").expect("search personal");
        let pers_ids: Vec<&str> = pers_hits
            .iter()
            .filter_map(|item| match item {
                PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(pers_ids, vec!["ev-arch-pers"]);

        let sync_hits = hub.search_palette("sync").expect("search sync");
        assert!(sync_hits.iter().any(|item| matches!(
            item,
            PaletteItem::Command {
                action: QuickCommand::SyncNow,
                ..
            }
        )));

        let empty_hits = hub.search_palette("").expect("empty query");
        assert!(
            empty_hits
                .iter()
                .any(|i| matches!(i, PaletteItem::Command { .. }))
        );
        assert!(
            empty_hits
                .iter()
                .any(|i| matches!(i, PaletteItem::Event { .. }))
        );
    }

    #[test]
    fn command_palette_selecting_event_jumps_anchor_date_and_opens_inspector() {
        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let target_dt = Utc.with_ymd_and_hms(2026, 12, 18, 14, 0, 0).unwrap();
        let ev = UnifiedEvent {
            id: "ev-target".into(),
            title: "Year-End Retro".into(),
            start_epoch_secs: target_dt.timestamp(),
            end_epoch_secs: target_dt.timestamp() + 3600,
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&ev).unwrap();

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Settings);
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());

        let hits = hub.search_palette("Retro").expect("search retro");
        let ev_item = hits
            .iter()
            .find(|item| matches!(item, PaletteItem::Event { event_id, .. } if event_id == "ev-target"))
            .expect("found target event");

        let outcome = hub
            .execute_palette_item(ev_item, target_dt.timestamp() - 1000)
            .expect("execute event item");
        assert_eq!(outcome, PaletteOutcome::JumpedToEvent("ev-target".into()));
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(
            hub.anchor_date(),
            target_dt.with_timezone(&Local).date_naive()
        );
        assert_eq!(
            hub.selected_event().map(|e| e.id.as_str()),
            Some("ev-target")
        );
    }

    #[test]
    fn command_palette_dispatches_quick_commands_including_join_next_meeting() {
        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
        let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let past_meeting = UnifiedEvent {
            id: "ev-past".into(),
            title: "Past Call".into(),
            start_epoch_secs: 1_000,
            end_epoch_secs: 2_000,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/past".into(),
            }],
            ..UnifiedEvent::default()
        };
        let next_no_link = UnifiedEvent {
            id: "ev-no-link".into(),
            title: "Focus Block".into(),
            start_epoch_secs: 10_100,
            end_epoch_secs: 11_000,
            ..UnifiedEvent::default()
        };
        let next_meeting = UnifiedEvent {
            id: "ev-next".into(),
            title: "Next Sprint Call".into(),
            start_epoch_secs: 10_300,
            end_epoch_secs: 11_500,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::GoogleMeet,
                url: "https://meet.google.com/abc-defg-hij".into(),
            }],
            ..UnifiedEvent::default()
        };
        let later_meeting = UnifiedEvent {
            id: "ev-later".into(),
            title: "Later Sync".into(),
            start_epoch_secs: 12_000,
            end_epoch_secs: 13_000,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/later".into(),
            }],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&past_meeting).unwrap();
        store.upsert_unified_event(&next_no_link).unwrap();
        store.upsert_unified_event(&next_meeting).unwrap();
        store.upsert_unified_event(&later_meeting).unwrap();

        let stage = FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted,
            closed,
        };
        let mut hub = HubController::boot_with_stage(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot with stage");

        let join_cmd = PaletteItem::Command {
            id: "cmd-join-next",
            label: "Nächstes Meeting beitreten",
            hint: "Smart-Join",
            action: QuickCommand::JoinNextMeeting,
        };
        assert_eq!(
            hub.execute_palette_item(&join_cmd, 10_000).unwrap(),
            PaletteOutcome::JoinedMeeting("ev-next".into())
        );
        assert_eq!(
            hub.active_stage().map(|s| s.event_id.as_str()),
            Some("ev-next")
        );

        let switch_cmd = PaletteItem::Command {
            id: "cmd-ctx-work",
            label: "Kontext: Arbeit",
            hint: "Kontext",
            action: QuickCommand::SwitchContext(ContextFilter::Work),
        };
        assert_eq!(
            hub.execute_palette_item(&switch_cmd, 10_000).unwrap(),
            PaletteOutcome::SwitchedContext(ContextFilter::Work)
        );
        assert_eq!(hub.context_filter(), ContextFilter::Work);

        let sync_cmd = PaletteItem::Command {
            id: "cmd-sync",
            label: "Jetzt syncen",
            hint: "Kalender",
            action: QuickCommand::SyncNow,
        };
        assert_eq!(
            hub.execute_palette_item(&sync_cmd, 10_000).unwrap(),
            PaletteOutcome::TriggerSync
        );

        let new_cmd = PaletteItem::Command {
            id: "cmd-new",
            label: "Neuer Termin",
            hint: "Kalender",
            action: QuickCommand::NewEvent,
        };
        assert_eq!(
            hub.execute_palette_item(&new_cmd, 10_000).unwrap(),
            PaletteOutcome::OpenNewEventEditor
        );

        let today_cmd = PaletteItem::Command {
            id: "cmd-today",
            label: "Heute",
            hint: "Navigation",
            action: QuickCommand::JumpToday,
        };
        assert_eq!(
            hub.execute_palette_item(&today_cmd, 10_000).unwrap(),
            PaletteOutcome::JumpedToday
        );
    }

    #[test]
    fn adds_google_sources_storing_refresh_token_only_in_secret_store_and_creates_meet_event() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;
        use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret, google_secret_key};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal server");
        let port = listener.local_addr().unwrap().port();
        let base_url = format!("http://127.0.0.1:{port}");

        let srv = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let first_line = req.lines().next().unwrap_or("");

                let body = if first_line.contains("/token") {
                    serde_json::json!({
                        "access_token": "ya29.mock-access",
                        "expires_in": 3600,
                        "token_type": "Bearer"
                    })
                    .to_string()
                } else {
                    serde_json::json!({
                        "id": "g-ev-ctrl-1",
                        "hangoutLink": "https://meet.google.com/ctrl-meet-xyz"
                    })
                    .to_string()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });

        let dir = tempfile::tempdir().expect("tempdir");
        let config_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(config_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let oauth_secret = GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: Some("super-secret-client-secret".into()),
            refresh_token: "1//super-secret-refresh-token".into(),
            token_endpoint: Some(format!("{base_url}/token")),
        };
        let discovered = vec![GoogleCalendarInfo {
            id: "primary".into(),
            summary: "Google Arbeit".into(),
            primary: true,
            writable: true,
            background_color: Some("#4285F4".into()),
        }];

        let added = hub
            .add_google_calendar_sources(
                "Google Work".into(),
                Some("joe@work.example".into()),
                ContextKind::Work,
                &oauth_secret,
                &base_url,
                discovered,
            )
            .expect("add google sources");
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].kind, CalendarSourceKind::GoogleCalendar);

        let config_text = std::fs::read_to_string(&config_path).expect("read config.toml");
        assert!(!config_text.contains("super-secret-refresh-token"));
        assert!(!config_text.contains("super-secret-client-secret"));

        let acc_id = &added[0].account_id;
        let stored_secret = hub
            .secrets()
            .get_secret(&google_secret_key(acc_id))
            .unwrap()
            .expect("secret stored");
        assert!(stored_secret.contains("super-secret-refresh-token"));

        hub.set_context_filter(ContextFilter::Work);
        let start = Utc
            .with_ymd_and_hms(2026, 12, 4, 15, 0, 0)
            .unwrap()
            .timestamp();
        let created = hub
            .create_event(EventDraft {
                title: "Google Meet Design".into(),
                start_epoch_secs: start,
                end_epoch_secs: start + 1800,
                location: None,
                description: None,
                repeat: SimpleRepeat::None,
                meeting_link: MeetingLinkChoice::GoogleMeet,
                extra_target_source_ids: Vec::new(),
            })
            .expect("create google meet event");

        srv.join().unwrap();
        assert_eq!(
            created.meeting_links.first().map(|l| l.platform),
            Some(MeetingPlatform::GoogleMeet)
        );
        assert_eq!(
            created.meeting_links.first().map(|l| l.url.as_str()),
            Some("https://meet.google.com/ctrl-meet-xyz")
        );
    }

    #[test]
    fn connects_dual_teams_org_and_personal_accounts_and_routes_join_to_matching_partition() {
        use xbabel_teams::TeamsAccountKind;

        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
        let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

        let dir = tempfile::tempdir().expect("tempdir");
        let config_path = dir.path().join("config.toml");
        let mut store = SqliteHubStore::open_in_memory().expect("open store");

        let org_ev = UnifiedEvent {
            id: "ev-teams-org".into(),
            title: "Enterprise Townhall".into(),
            start_epoch_secs: 10_000,
            end_epoch_secs: 11_800,
            source_accounts: vec![AccountId("cal:work".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/org-room".into(),
            }],
            ..UnifiedEvent::default()
        };
        let pers_ev = UnifiedEvent {
            id: "ev-teams-pers".into(),
            title: "Family Weekend Catchup".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            source_accounts: vec![AccountId("cal:pers".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.live.com/meet/pers-room".into(),
            }],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&org_ev).unwrap();
        store.upsert_unified_event(&pers_ev).unwrap();

        let stage = FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted,
            closed,
        };
        let mut hub = HubController::boot_with_stage(
            HubConfig {
                accounts: vec![
                    AccountConfig {
                        id: AccountId("cal:work".into()),
                        display_name: "Cal Work".into(),
                        provider: ProviderKind::ExternalPlugin("caldav".into()),
                        context: ContextKind::Work,
                    },
                    AccountConfig {
                        id: AccountId("cal:pers".into()),
                        display_name: "Cal Pers".into(),
                        provider: ProviderKind::ExternalPlugin("caldav".into()),
                        context: ContextKind::Personal,
                    },
                ],
                ..HubConfig::default()
            },
            Some(config_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot with stage");

        let org_spec = hub
            .add_teams_account("Teams Contoso", TeamsAccountKind::Org, ContextKind::Work)
            .expect("add teams org");
        let pers_spec = hub
            .add_teams_account(
                "Teams Privat",
                TeamsAccountKind::Personal,
                ContextKind::Personal,
            )
            .expect("add teams personal");

        assert!(org_spec.account_id.0.starts_with("teams:org:"));
        assert!(pers_spec.account_id.0.starts_with("teams:personal:"));
        assert_ne!(org_spec.partition_name, pers_spec.partition_name);

        let cfg_raw = std::fs::read_to_string(&config_path).unwrap();
        assert!(!cfg_raw.contains("msal.cache.encryption"));

        hub.join_event_meeting("ev-teams-org", 10_000).unwrap();
        hub.join_event_meeting("ev-teams-pers", 20_000).unwrap();

        let joins = opened.borrow();
        assert_eq!(joins.len(), 2);
        assert_eq!(joins[0].0, org_spec.account_id);
        assert_eq!(joins[0].1, ContextKind::Work);
        assert_eq!(joins[1].0, pers_spec.account_id);
        assert_eq!(joins[1].1, ContextKind::Personal);
    }

    #[test]
    fn rsvp_selected_event_dispatches_patch_to_google_calendar_source() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::{Arc, Mutex};
        use std::thread;
        use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal rsvp");
        let port = listener.local_addr().unwrap().port();
        let base_url = format!("http://127.0.0.1:{port}");
        let requests = Arc::new(Mutex::new(Vec::<String>::new()));
        let req_clone = Arc::clone(&requests);

        let srv = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let first_line = req.lines().next().unwrap_or("").to_string();
                req_clone.lock().unwrap().push(req);

                let body = if first_line.contains("/token") {
                    serde_json::json!({
                        "access_token": "ya29.mock",
                        "expires_in": 3600,
                        "token_type": "Bearer"
                    })
                    .to_string()
                } else {
                    serde_json::json!({ "id": "g-rsvp-1", "status": "confirmed" }).to_string()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let ev = UnifiedEvent {
            id: "ev-gcal-rsvp".into(),
            ical_uid: Some("uid-rsvp@google".into()),
            title: "Google Invite".into(),
            start_epoch_secs: 100_000,
            end_epoch_secs: 103_600,
            source_accounts: vec![AccountId("google-1".into())],
            source_ids: vec!["src-google-1".into()],
            remote_href: Some(format!("{base_url}/calendars/primary/events/g-rsvp-1")),
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&ev).unwrap();

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_google_calendar_sources(
            "Google".into(),
            Some("joe@example.com".into()),
            ContextKind::Work,
            &GoogleOAuthSecret {
                client_id: "cid".into(),
                client_secret: None,
                refresh_token: "rt".into(),
                token_endpoint: Some(format!("{base_url}/token")),
            },
            &base_url,
            vec![GoogleCalendarInfo {
                id: "primary".into(),
                summary: "Main".into(),
                primary: true,
                writable: true,
                background_color: None,
            }],
        )
        .unwrap();

        hub.select_event("ev-gcal-rsvp");
        hub.rsvp_selected_event(RsvpStatus::Accepted)
            .expect("rsvp google event");

        srv.join().unwrap();
        let captured = requests.lock().unwrap();
        assert!(captured.iter().any(|r| {
            r.starts_with("PATCH ")
                && r.contains("/calendars/primary/events/g-rsvp-1")
                && r.contains("\"responseStatus\":\"accepted\"")
        }));
    }

    #[test]
    fn teams_session_holds_the_partition_so_the_stage_does_not_spawn() {
        use std::time::Duration;
        use xbabel_core::{
            ChromiumProfileLock, MeetingLink, MeetingPlatform, RecordingProcessSpawner,
        };
        use xbabel_stage::MeetingStageController;
        use xbabel_stage::chromium::ChromiumStageController;
        use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};
        use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

        let dir = tempfile::tempdir().expect("profile dir");
        let lock = std::sync::Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default()));
        let teams_spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let stage_spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut teams = TeamsSessionManager::with_runtime(
            dir.path().to_path_buf(),
            lock.clone(),
            Box::new(teams_spawn.clone()),
            Duration::ZERO,
        );
        let mut stage = ChromiumStageController::with_runtime(
            dir.path().to_path_buf(),
            lock,
            Box::new(stage_spawn.clone()),
        );
        let account = AccountId("teams:org:1".into());
        teams
            .start_session(
                &TeamsSessionSpec {
                    account_id: account.clone(),
                    context: ContextKind::Work,
                    kind: TeamsAccountKind::Org,
                    partition_name: "teams-org-1".into(),
                },
                TeamsLaunchMode::Headless,
            )
            .expect("start teams");

        let err = stage
            .open_stage_in_context(
                &account,
                ContextKind::Work,
                &MeetingLink {
                    platform: MeetingPlatform::Jitsi,
                    url: "https://meet.jit.si/room".into(),
                },
                None,
            )
            .expect_err("partition busy");
        assert!(err.to_string().contains("bereits"));
        assert_eq!(teams_spawn.commands().len(), 1);
        assert!(
            teams_spawn.commands()[0]
                .args
                .iter()
                .any(|arg| arg == "--headless=new")
        );
        assert!(stage_spawn.commands().is_empty());
    }

    #[test]
    fn removing_an_account_drops_its_sources_secret_and_cache() {
        use xbabel_core::outlook_graph_secret_key;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let db_path = dir.path().join("hub.sqlite");
        let store = SqliteHubStore::open(&db_path).expect("db");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let teams = hub
            .add_teams_account(
                "joe@example.org",
                TeamsAccountKind::Org,
                ContextKind::Work,
            )
            .expect("teams");
        let _ics = hub
            .add_ics_source(
                "Feiertage",
                "https://example.test/holidays.ics",
                ContextKind::Personal,
                "#2DD4BF",
            )
            .expect("ics");
        hub.secrets_mut()
            .set_secret(&outlook_graph_secret_key(&teams.account_id), "graph-token")
            .expect("secret");
        hub.store
            .upsert_conversation(&chat_summary(
                "ada",
                &teams.account_id.0,
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                1,
                "hi",
            ))
            .expect("chat");
        hub.store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-teams".into(),
                title: "Teams Standup".into(),
                start_epoch_secs: 10,
                end_epoch_secs: 20,
                source_accounts: vec![teams.account_id.clone()],
                source_ids: vec!["src-teams".into()],
                ..UnifiedEvent::default()
            })
            .expect("teams event");
        hub.store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-ics".into(),
                title: "Feiertag".into(),
                start_epoch_secs: 30,
                end_epoch_secs: 40,
                source_accounts: vec![AccountId("ics-2".into())],
                ..UnifiedEvent::default()
            })
            .expect("ics event");
        hub.set_context_default_calendar(ContextKind::Work, Some("src-teams-1".into()))
            .expect("default");

        hub.remove_account(&teams.account_id).expect("remove");

        assert!(
            hub.config()
                .accounts
                .iter()
                .all(|account| account.id != teams.account_id)
        );
        assert!(
            hub.config()
                .calendar_sources
                .iter()
                .all(|source| source.account_id != teams.account_id)
        );
        assert!(
            hub.config()
                .accounts
                .iter()
                .any(|account| account.display_name == "Feiertage")
        );
        assert!(hub.config().work_default_calendar_id.is_none());
        assert!(
            hub.secrets()
                .get_secret(&outlook_graph_secret_key(&teams.account_id))
                .expect("read")
                .is_none()
        );
        assert!(hub.visible_conversations().is_empty());
        let titles: Vec<_> = hub
            .visible_events()
            .iter()
            .map(|event| event.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Feiertag"]);

        let reloaded = xbabel_store::load_config(&cfg_path).expect("reload config");
        assert!(
            reloaded
                .accounts
                .iter()
                .all(|account| account.id != teams.account_id)
        );
        let reopened = SqliteHubStore::open(&db_path).expect("reopen");
        assert!(reopened.list_conversations().expect("chats").is_empty());
        let events = reopened.list_events_in_range(0, 100).expect("events");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].title, "Feiertag");
    }

    #[test]
    fn add_imap_mail_source_stores_password_in_secret_store_not_config() {
        use xbabel_core::MailSourceKind;
        use xbabel_mail::imap_secret_key;
        use xbabel_store::{InMemorySecretStore, load_config};

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let source_id = hub
            .add_imap_mail_source(
                "Privat IMAP",
                "imap.example.test",
                "joe@example.test",
                "app-password-secret",
                ContextKind::Personal,
                Some(993),
            )
            .expect("add imap");

        let saved = std::fs::read_to_string(&cfg_path).expect("read config");
        assert!(!saved.contains("app-password-secret"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.mail_sources.len(), 1);
        assert_eq!(reloaded.mail_sources[0].id, source_id);
        assert_eq!(reloaded.mail_sources[0].kind, MailSourceKind::Imap);
        assert_eq!(reloaded.mail_sources[0].url, "imap.example.test");
        assert_eq!(reloaded.mail_sources[0].imap_port, Some(993));

        let account_id = reloaded.mail_sources[0].account_id.clone();
        let key = imap_secret_key(&account_id, &source_id);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("app-password-secret")
        );
    }

    #[test]
    fn add_plugin_account_attaches_ipc_chat_provider_and_merges_inbox() {
        use serde_json::json;
        use xbabel_core::{ContextFilter, ProviderKind};
        use xbabel_plugin::FakePluginTransport;
        use xbabel_store::{InMemorySecretStore, load_config};

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let mut transport = FakePluginTransport::default();
        transport.script("session.health", Ok(json!({ "status": "connected" })));
        transport.script(
            "chat.list_conversations",
            Ok(json!([{
                "id": "plug-1",
                "title": "Plugin Ada",
                "kind": "direct",
                "unread_count": 2,
                "latest_line": "yo",
                "context": "work"
            }])),
        );
        transport.script(
            "chat.latest_messages",
            Ok(json!([{ "id": "m1", "body": "from plugin" }])),
        );
        transport.script("chat.mark_read", Ok(json!({})));
        transport.script("chat.send_text", Ok(json!({})));

        let plugin_id = hub
            .add_plugin_account(
                "Work Bridge",
                "/opt/xbabel/plugins/fake-chat",
                &[],
                ContextKind::Work,
                Some(Box::new(transport)),
            )
            .expect("add plugin");

        let saved = std::fs::read_to_string(&cfg_path).expect("read");
        assert!(!saved.to_ascii_lowercase().contains("token"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.plugin_accounts.len(), 1);
        assert_eq!(reloaded.plugin_accounts[0].id, plugin_id);
        assert_eq!(
            reloaded.plugin_accounts[0].command,
            "/opt/xbabel/plugins/fake-chat"
        );
        assert!(
            reloaded
                .accounts
                .iter()
                .any(|a| matches!(a.provider, ProviderKind::ExternalPlugin(_)))
        );

        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Plugin Ada");
        hub.open_conversation("plug-1").expect("open");
        assert_eq!(hub.open_thread().unwrap().lines[0].body, "from plugin");
        assert_eq!(hub.visible_conversations()[0].unread_count, 0);
        hub.send_conversation_text("plug-1", "pong").expect("send");
        assert_eq!(
            hub.open_thread().unwrap().lines.last().unwrap().body,
            "pong"
        );

        hub.set_context_filter(ContextFilter::Personal);
        assert!(hub.visible_conversations().is_empty());
    }

    #[test]
    fn plugin_list_error_leaves_cached_conversations_intact() {
        use serde_json::{Value, json};
        use std::cell::Cell;
        use xbabel_core::ProviderError;
        use xbabel_plugin::PluginTransport;
        use xbabel_store::InMemorySecretStore;

        struct ListThenFail {
            lists: Cell<u32>,
        }

        impl PluginTransport for ListThenFail {
            fn call(&mut self, method: &str, _params: Value) -> Result<Value, ProviderError> {
                match method {
                    "session.health" => Ok(json!({ "status": "connected" })),
                    "chat.list_conversations" => {
                        let n = self.lists.get();
                        self.lists.set(n + 1);
                        if n == 0 {
                            Ok(json!([{
                                "id": "keep-me",
                                "title": "Keep Me",
                                "kind": "direct",
                                "unread_count": 1,
                                "latest_line": "ok",
                                "context": "work"
                            }]))
                        } else {
                            Err(ProviderError::new("plugin list down"))
                        }
                    }
                    other => Err(ProviderError::new(format!("unexpected {other}"))),
                }
            }
        }

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_plugin_account(
            "Bridge",
            "/opt/xbabel/plugins/fake-chat",
            &[],
            ContextKind::Work,
            Some(Box::new(ListThenFail {
                lists: Cell::new(0),
            })),
        )
        .expect("add");
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
        hub.refresh_live_inbox();
        assert_eq!(hub.chat_error(), Some("plugin list down"));
        assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
    }

    #[test]
    fn plugin_send_failure_sets_chat_error_and_keeps_list() {
        use serde_json::{Value, json};
        use xbabel_core::ProviderError;
        use xbabel_plugin::PluginTransport;
        use xbabel_store::InMemorySecretStore;

        struct SendFailTransport;

        impl PluginTransport for SendFailTransport {
            fn call(&mut self, method: &str, _params: Value) -> Result<Value, ProviderError> {
                match method {
                    "session.health" => Ok(json!({ "status": "connected" })),
                    "chat.list_conversations" => Ok(json!([{
                        "id": "c1",
                        "title": "Ada",
                        "kind": "direct",
                        "unread_count": 0,
                        "latest_line": "hi",
                        "context": "work"
                    }])),
                    "chat.latest_messages" => Ok(json!([{ "id": "m1", "body": "hi" }])),
                    "chat.mark_read" => Ok(json!({})),
                    "chat.send_text" => Err(ProviderError::new("plugin send down")),
                    other => Err(ProviderError::new(format!("unexpected {other}"))),
                }
            }
        }

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_plugin_account(
            "Bridge",
            "/opt/xbabel/plugins/fake-chat",
            &[],
            ContextKind::Work,
            Some(Box::new(SendFailTransport)),
        )
        .expect("add");
        hub.refresh_live_inbox();
        hub.open_conversation("c1").expect("open");
        let err = hub
            .send_conversation_text("c1", "nope")
            .expect_err("send fails");
        assert_eq!(err.message, "plugin send down");
        assert_eq!(hub.chat_error(), Some("plugin send down"));
        assert_eq!(hub.visible_conversations()[0].title, "Ada");
        assert_eq!(hub.open_thread().unwrap().lines.len(), 1);
    }

    #[test]
    fn add_plugin_account_without_transport_spawns_stdio_from_command() {
        use xbabel_store::InMemorySecretStore;

        let script = r#"
import json, sys
while True:
    line = sys.stdin.readline()
    if not line:
        break
    req = json.loads(line)
    method = req["method"]
    if method == "session.health":
        result = {"status": "connected"}
    elif method == "chat.list_conversations":
        result = [{
            "id": "stdio-1",
            "title": "Stdio Ada",
            "kind": "direct",
            "unread_count": 0,
            "latest_line": "hi",
            "context": "work"
        }]
    else:
        result = {}
    sys.stdout.write(json.dumps({"jsonrpc":"2.0","id":req["id"],"result":result})+"\n")
    sys.stdout.flush()
"#;
        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_plugin_account(
            "Stdio Bridge",
            "python3",
            &["-c".to_string(), script.to_string()],
            ContextKind::Work,
            None,
        )
        .expect("add");
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Stdio Ada");
    }

    #[test]
    fn add_plugin_account_spawn_failure_returns_error() {
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let err = hub
            .add_plugin_account(
                "Missing",
                "/no/such/xbabel-plugin-binary",
                &[],
                ContextKind::Work,
                None,
            )
            .expect_err("spawn must fail");
        assert!(
            err.to_string().contains("plugin spawn") || err.to_string().contains("No such"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn set_plugin_account_enabled_persists_toggle() {
        use xbabel_plugin::FakePluginTransport;
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let plugin_id = hub
            .add_plugin_account(
                "Bridge",
                "/opt/xbabel/plugins/fake-chat",
                &[],
                ContextKind::Work,
                Some(Box::new(FakePluginTransport::default())),
            )
            .expect("add");
        hub.set_plugin_account_enabled(&plugin_id, false)
            .expect("disable");
        assert!(!hub.config().plugin_accounts[0].enabled);
        let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
        assert!(!reloaded.plugin_accounts[0].enabled);
        hub.set_plugin_account_enabled(&plugin_id, true)
            .expect("enable");
        assert!(hub.config().plugin_accounts[0].enabled);
    }

    #[test]
    fn set_babelfish_enabled_persists_opt_in_toggle() {
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        assert!(!hub.babelfish_enabled());
        hub.set_babelfish_enabled(true).expect("enable");
        assert!(hub.babelfish_enabled());
        let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
        assert!(reloaded.babelfish.enabled);
        hub.set_babelfish_enabled(false).expect("disable");
        assert!(!hub.babelfish_enabled());
    }

    #[test]
    fn set_babelfish_ollama_base_url_persists() {
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_babelfish_ollama_base_url("http://ollama.lan:11434/")
            .expect("set url");
        assert_eq!(
            hub.config().babelfish.ollama_base_url,
            "http://ollama.lan:11434"
        );
        let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
        assert_eq!(
            reloaded.babelfish.ollama_base_url,
            "http://ollama.lan:11434"
        );
    }

    #[test]
    fn set_babelfish_model_persists() {
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_babelfish_model("qwen2.5").expect("set model");
        assert_eq!(hub.config().babelfish.model, "qwen2.5");
        let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.babelfish.model, "qwen2.5");
    }

    #[test]
    fn set_babelfish_translate_default_persists() {
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_babelfish_translate_default("fr-CH")
            .expect("set lang");
        assert_eq!(hub.config().babelfish.translate_default, "fr-CH");
        let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.babelfish.translate_default, "fr-CH");
    }

    fn boot_matrix_hub() -> (HubController, AccountId) {
        use xbabel_store::InMemorySecretStore;
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let matrix_id = hub
            .add_matrix_account(
                "Matrix",
                "https://matrix.example.test",
                "@joe:example.test",
                "DEV1",
                "token",
                ContextKind::Personal,
            )
            .expect("matrix");
        let account_id = hub
            .config()
            .matrix_accounts
            .iter()
            .find(|a| a.id == matrix_id)
            .unwrap()
            .account_id
            .clone();
        (hub, account_id)
    }

    #[test]
    fn set_matrix_account_enabled_toggles_without_wiping_token() {
        use xbabel_matrix::matrix_secret_key;
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let matrix_id = hub
            .add_matrix_account(
                "Matrix",
                "https://matrix.example.test",
                "@joe:example.test",
                "DEV1",
                "syt_keep_me",
                ContextKind::Work,
            )
            .expect("add");
        hub.set_matrix_account_enabled(&matrix_id, false)
            .expect("disable");
        assert!(!hub.config().matrix_accounts[0].enabled);
        let account_id = hub.config().matrix_accounts[0].account_id.clone();
        let key = matrix_secret_key(&account_id, &matrix_id);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("syt_keep_me")
        );
        hub.set_matrix_account_enabled(&matrix_id, true)
            .expect("enable");
        assert!(hub.config().matrix_accounts[0].enabled);
    }

    #[test]
    fn set_slack_account_enabled_toggles_without_wiping_token() {
        use xbabel_slack::slack_secret_key;
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let slack_id = hub
            .add_slack_account(
                "Homelab Slack",
                "T01234567",
                "example-org",
                "U0ABCDEF",
                "xoxp-keep_me",
                ContextKind::Work,
            )
            .expect("add");
        hub.set_slack_account_enabled(&slack_id, false)
            .expect("disable");
        assert!(!hub.config().slack_accounts[0].enabled);
        let account_id = hub.config().slack_accounts[0].account_id.clone();
        let key = slack_secret_key(&account_id, &slack_id);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("xoxp-keep_me")
        );
        hub.set_slack_account_enabled(&slack_id, true)
            .expect("enable");
        assert!(hub.config().slack_accounts[0].enabled);
    }

    #[test]
    fn matrix_send_text_reaches_provider_and_failed_send_keeps_list() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, ProviderError};
        use xbabel_matrix::FakeMatrixChatProvider;

        let (mut hub, matrix_account) = boot_matrix_hub();
        let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
        matrix.conversations = vec![ConversationSummary {
            id: "!dm:example.test".into(),
            account_id: matrix_account,
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        matrix.messages.insert(
            "!dm:example.test".into(),
            vec![ChatLine {
                id: "m1".into(),
                body: "hi".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(matrix));
        hub.refresh_live_inbox();
        hub.open_conversation("!dm:example.test").expect("open");
        hub.send_conversation_text("!dm:example.test", "pong")
            .expect("send");
        assert_eq!(
            hub.open_thread().unwrap().lines.last().unwrap().body,
            "pong"
        );

        // Re-attach provider that fails send; list must remain.
        let mut failing =
            FakeMatrixChatProvider::new(hub.config().matrix_accounts[0].account_id.clone());
        failing.conversations = vec![ConversationSummary {
            id: "!dm:example.test".into(),
            account_id: hub.config().matrix_accounts[0].account_id.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        failing.send_error = Some(ProviderError::new("homeserver down"));
        hub.attach_chat_provider(Box::new(failing));
        let err = hub
            .send_conversation_text("!dm:example.test", "again")
            .expect_err("fail");
        assert_eq!(err.message, "homeserver down");
        assert_eq!(hub.visible_conversations().len(), 1);
        assert_eq!(hub.chat_error(), Some("homeserver down"));
    }

    #[test]
    fn matrix_open_conversation_loads_latest_page_and_marks_read() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_matrix::FakeMatrixChatProvider;

        let (mut hub, matrix_account) = boot_matrix_hub();
        let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
        matrix.conversations = vec![ConversationSummary {
            id: "!plain:example.test".into(),
            account_id: matrix_account,
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Plain".into(),
            unread_count: 2,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        matrix.messages.insert(
            "!plain:example.test".into(),
            vec![ChatLine {
                id: "m1".into(),
                body: "hello from matrix".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(matrix));
        hub.refresh_live_inbox();

        hub.open_conversation("!plain:example.test").expect("open");
        assert_eq!(
            hub.open_thread().unwrap().lines[0].body,
            "hello from matrix"
        );
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .find(|c| c.id == "!plain:example.test")
                .unwrap()
                .unread_count,
            0
        );
    }

    #[test]
    fn matrix_offline_session_keeps_list_and_blocks_history() {
        use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
        use xbabel_matrix::FakeMatrixChatProvider;

        let (mut hub, matrix_account) = boot_matrix_hub();
        let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
        matrix.health = SessionHealth::Offline;
        matrix.conversations = vec![ConversationSummary {
            id: "!plain:example.test".into(),
            account_id: matrix_account.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Plain".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(matrix));
        // Seed cache while "connected" path already ran via add; push row manually via refresh with Connected first.
        let mut connected = FakeMatrixChatProvider::new(matrix_account.clone());
        connected.conversations = vec![ConversationSummary {
            id: "!plain:example.test".into(),
            account_id: matrix_account.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Plain".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(connected));
        hub.refresh_live_inbox();
        hub.call
            .session_use
            .insert(matrix_account, SessionUse::Down);
        assert!(hub.open_conversation("!plain:example.test").is_err());
        assert_eq!(hub.visible_conversations().len(), 1);
    }

    #[test]
    fn matrix_undecryptable_room_surfaces_element_fallback_without_dropping_list() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_matrix::{FakeMatrixChatProvider, MATRIX_ELEMENT_FALLBACK};

        let (mut hub, matrix_account) = boot_matrix_hub();
        let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
        matrix.conversations = vec![ConversationSummary {
            id: "!e2ee:example.test".into(),
            account_id: matrix_account,
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Secret".into(),
            unread_count: 1,
            latest_line: "??".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        matrix.undecryptable.insert("!e2ee:example.test".into());
        hub.attach_chat_provider(Box::new(matrix));
        hub.refresh_live_inbox();

        let err = hub
            .open_conversation("!e2ee:example.test")
            .expect_err("e2ee");
        assert!(
            err.message.contains(MATRIX_ELEMENT_FALLBACK),
            "{}",
            err.message
        );
        assert!(
            hub.visible_conversations()
                .iter()
                .any(|c| c.id == "!e2ee:example.test")
        );
    }

    #[test]
    fn matrix_and_teams_conversations_merge_under_context_filter() {
        use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
        use xbabel_matrix::FakeMatrixChatProvider;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let matrix_id = hub
            .add_matrix_account(
                "Matrix",
                "https://matrix.example.test",
                "@joe:example.test",
                "DEV1",
                "token",
                ContextKind::Personal,
            )
            .expect("matrix");
        let matrix_account = hub
            .config()
            .matrix_accounts
            .iter()
            .find(|a| a.id == matrix_id)
            .unwrap()
            .account_id
            .clone();

        let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
        matrix.conversations = vec![
            ConversationSummary {
                id: "!dm:example.test".into(),
                account_id: matrix_account.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Matrix Ada".into(),
                unread_count: 1,
                latest_line: "hey".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "!lobby:example.test".into(),
                account_id: matrix_account.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Channel,
                title: "#general".into(),
                unread_count: 9,
                latest_line: "noise".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
        ];
        hub.attach_chat_provider(Box::new(matrix));

        let teams = AccountId("teams:org:1".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: teams.clone(),
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "teams-ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Teams Ada",
                0,
                "yo",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));

        hub.refresh_live_inbox();
        let all: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(all, vec!["Matrix Ada", "Teams Ada"]);

        hub.set_context_filter(ContextFilter::Personal);
        let personal: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(personal, vec!["Matrix Ada"]);
        assert!(!personal.contains(&"#general"));
    }

    #[test]
    fn add_matrix_account_stores_token_in_secret_store_and_attaches_chat_provider() {
        use xbabel_core::ProviderKind;
        use xbabel_matrix::matrix_secret_key;
        use xbabel_store::{InMemorySecretStore, load_config};

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let account_key = hub
            .add_matrix_account(
                "Homelab Matrix",
                "https://matrix.example.test",
                "@joe:example.test",
                "XBABELDEV1",
                "syt_matrix_access_token_secret",
                ContextKind::Personal,
            )
            .expect("add matrix");

        let saved = std::fs::read_to_string(&cfg_path).expect("read config");
        assert!(!saved.contains("syt_matrix_access_token_secret"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.matrix_accounts.len(), 1);
        assert_eq!(reloaded.matrix_accounts[0].id, account_key);
        assert_eq!(
            reloaded.matrix_accounts[0].homeserver_url,
            "https://matrix.example.test"
        );
        assert_eq!(reloaded.matrix_accounts[0].user_id, "@joe:example.test");
        assert_eq!(reloaded.matrix_accounts[0].device_id, "XBABELDEV1");
        assert!(reloaded.matrix_accounts[0].enabled);
        assert!(
            reloaded
                .accounts
                .iter()
                .any(|a| a.provider == ProviderKind::Matrix)
        );

        let account_id = reloaded.matrix_accounts[0].account_id.clone();
        let key = matrix_secret_key(&account_id, &account_key);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("syt_matrix_access_token_secret")
        );
        assert!(
            hub.has_chat_provider(&account_id),
            "live MatrixLiveChatProvider must attach on add"
        );
    }

    #[test]
    fn add_slack_account_stores_token_in_secret_store_and_attaches_live_provider() {
        use xbabel_core::ProviderKind;
        use xbabel_slack::slack_secret_key;
        use xbabel_store::{InMemorySecretStore, load_config};

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let account_key = hub
            .add_slack_account(
                "Homelab Slack",
                "T01234567",
                "example-org",
                "U0ABCDEF",
                "xoxp-slack-user-token-secret",
                ContextKind::Work,
            )
            .expect("add slack");

        let saved = std::fs::read_to_string(&cfg_path).expect("read config");
        assert!(!saved.contains("xoxp-slack-user-token-secret"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.slack_accounts.len(), 1);
        assert_eq!(reloaded.slack_accounts[0].id, account_key);
        assert_eq!(reloaded.slack_accounts[0].team_id, "T01234567");
        assert_eq!(reloaded.slack_accounts[0].team_name, "example-org");
        assert_eq!(reloaded.slack_accounts[0].user_id, "U0ABCDEF");
        assert!(reloaded.slack_accounts[0].enabled);
        assert!(
            reloaded
                .accounts
                .iter()
                .any(|a| a.provider == ProviderKind::Slack)
        );

        let account_id = reloaded.slack_accounts[0].account_id.clone();
        let key = slack_secret_key(&account_id, &account_key);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("xoxp-slack-user-token-secret")
        );
        assert!(
            hub.has_chat_provider(&account_id),
            "live SlackHttpChatProvider must attach on add"
        );
    }

    #[test]
    fn set_talk_account_enabled_toggles_without_wiping_app_password() {
        use xbabel_store::InMemorySecretStore;
        use xbabel_talk::talk_secret_key;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let talk_id = hub
            .add_talk_account(
                "Talk",
                "https://cloud.example.lan",
                "joe",
                "keep-app-password-secret",
                ContextKind::Work,
            )
            .expect("add");
        hub.set_talk_account_enabled(&talk_id, false)
            .expect("disable");
        assert!(!hub.config().talk_accounts[0].enabled);
        let account_id = hub.config().talk_accounts[0].account_id.clone();
        let key = talk_secret_key(&account_id, &talk_id);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("keep-app-password-secret")
        );
        hub.set_talk_account_enabled(&talk_id, true)
            .expect("enable");
        assert!(hub.config().talk_accounts[0].enabled);
    }

    #[test]
    fn add_talk_account_stores_app_password_in_secret_store_and_attaches_live_provider() {
        use xbabel_core::ProviderKind;
        use xbabel_store::{InMemorySecretStore, load_config};
        use xbabel_talk::talk_secret_key;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let account_key = hub
            .add_talk_account(
                "Homelab Talk",
                "https://cloud.example.lan",
                "joe",
                "abcd-efgh-app-password-secret",
                ContextKind::Work,
            )
            .expect("add talk");

        let saved = std::fs::read_to_string(&cfg_path).expect("read config");
        assert!(!saved.contains("abcd-efgh-app-password-secret"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.talk_accounts.len(), 1);
        assert_eq!(reloaded.talk_accounts[0].id, account_key);
        assert_eq!(
            reloaded.talk_accounts[0].base_url,
            "https://cloud.example.lan"
        );
        assert_eq!(reloaded.talk_accounts[0].username, "joe");
        assert!(reloaded.talk_accounts[0].enabled);
        assert!(
            reloaded
                .accounts
                .iter()
                .any(|a| a.provider == ProviderKind::NextcloudTalk)
        );

        let account_id = reloaded.talk_accounts[0].account_id.clone();
        let key = talk_secret_key(&account_id, &account_key);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("abcd-efgh-app-password-secret")
        );
        assert!(
            hub.has_chat_provider(&account_id),
            "live TalkHttpChatProvider must attach on add"
        );
    }

    #[test]
    fn boot_reattaches_talk_chat_provider_from_saved_config_and_secret() {
        use xbabel_store::{InMemorySecretStore, load_config};
        use xbabel_talk::talk_secret_key;

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let talk_key = hub
            .add_talk_account(
                "Homelab Talk",
                "https://cloud.example.lan",
                "joe",
                "abcd-efgh-app-password-secret",
                ContextKind::Work,
            )
            .expect("add talk");

        let reloaded = load_config(&cfg_path).expect("reload");
        let account_id = reloaded.talk_accounts[0].account_id.clone();
        let secret_key = talk_secret_key(&account_id, &talk_key);
        let app_password = hub
            .secrets()
            .get_secret(&secret_key)
            .expect("get")
            .expect("stored");

        let mut secrets = InMemorySecretStore::default();
        secrets
            .set_secret(&secret_key, &app_password)
            .expect("seed secret");

        let store2 = SqliteHubStore::open_in_memory().expect("store");
        let hub2 = HubController::boot_with_secrets(
            reloaded,
            Some(cfg_path),
            Box::new(store2),
            Box::new(secrets),
        )
        .expect("reboot");

        assert!(
            hub2.has_chat_provider(&account_id),
            "TalkHttpChatProvider must re-attach after boot"
        );
        assert_eq!(
            hub2.session_use(&account_id),
            SessionUse::TeamsClient,
            "Talk session_use must be restored on boot"
        );
    }

    #[test]
    fn talk_refresh_skips_disabled_accounts() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let talk_id = hub.config().talk_accounts[0].id.clone();
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-dm-token".into(),
            account_id: talk_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Talk Ada".into(),
            unread_count: 2,
            latest_line: "ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(talk));
        hub.set_talk_account_enabled(&talk_id, false)
            .expect("disable");
        hub.refresh_live_inbox();
        assert!(hub.visible_conversations().is_empty());
    }

    #[test]
    fn talk_refresh_upserts_conversations_into_visible_inbox() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![
            ConversationSummary {
                id: "dm-token".into(),
                account_id: talk_account.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Talk Ada".into(),
                unread_count: 2,
                latest_line: "ping".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "group-token".into(),
                account_id: talk_account.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Group,
                title: "Ops Gruppe".into(),
                unread_count: 1,
                latest_line: "agenda".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
        ];
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();

        let titles: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Ops Gruppe", "Talk Ada"]);
    }

    #[test]
    fn talk_and_slack_conversations_merge_under_context_filter() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_slack::FakeSlackChatProvider;
        use xbabel_talk::FakeTalkChatProvider;

        let store = SqliteHubStore::open_in_memory().expect("store");
        use xbabel_store::InMemorySecretStore;
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let talk_id = hub
            .add_talk_account(
                "Talk Personal",
                "https://cloud.example.lan",
                "joe",
                "talk-app-pw",
                ContextKind::Personal,
            )
            .expect("talk");
        let talk_account = hub
            .config()
            .talk_accounts
            .iter()
            .find(|a| a.id == talk_id)
            .unwrap()
            .account_id
            .clone();

        let slack_id = hub
            .add_slack_account(
                "Slack Work",
                "T01234567",
                "example-org",
                "U0ABCDEF",
                "xoxp-token",
                ContextKind::Work,
            )
            .expect("slack");
        let slack_account = hub
            .config()
            .slack_accounts
            .iter()
            .find(|a| a.id == slack_id)
            .unwrap()
            .account_id
            .clone();

        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "personal-dm".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Talk Home".into(),
            unread_count: 1,
            latest_line: "familie".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(talk));

        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Office".into(),
            unread_count: 3,
            latest_line: "standup".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(slack));

        hub.refresh_live_inbox();
        let all: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(all, vec!["Slack Office", "Talk Home"]);

        hub.set_context_filter(ContextFilter::Work);
        let work: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(work, vec!["Slack Office"]);

        hub.set_context_filter(ContextFilter::Personal);
        let personal: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(personal, vec!["Talk Home"]);
    }

    #[test]
    fn talk_refresh_omits_public_and_changelog_rooms() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![
            ConversationSummary {
                id: "dm".into(),
                account_id: talk_account.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "public-lobby".into(),
                account_id: talk_account.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Channel,
                title: "Öffentlicher Raum".into(),
                unread_count: 99,
                latest_line: "spam".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "changelog".into(),
                account_id: talk_account.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Channel,
                title: "Talk Changelog".into(),
                unread_count: 1,
                latest_line: "release".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
        ];
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();

        let titles: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Ada"]);
    }

    fn boot_talk_hub(context: ContextKind) -> (HubController, AccountId) {
        use xbabel_store::InMemorySecretStore;
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let talk_id = hub
            .add_talk_account(
                "Talk",
                "https://cloud.example.lan",
                "joe",
                "app-password-token",
                context,
            )
            .expect("talk");
        let account_id = hub
            .config()
            .talk_accounts
            .iter()
            .find(|a| a.id == talk_id)
            .unwrap()
            .account_id
            .clone();
        (hub, account_id)
    }

    #[test]
    fn talk_open_conversation_loads_latest_page() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: talk_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 2,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        talk.messages.insert(
            "room-token-ada".into(),
            vec![ChatLine {
                id: "msg-42".into(),
                body: "hello from talk".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();

        hub.open_conversation("room-token-ada").expect("open");
        assert_eq!(hub.open_thread().unwrap().lines[0].body, "hello from talk");
    }

    #[test]
    fn talk_open_conversation_marks_read_when_session_up() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: talk_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 2,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        talk.messages.insert(
            "room-token-ada".into(),
            vec![ChatLine {
                id: "msg-42".into(),
                body: "hello from talk".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .find(|c| c.id == "room-token-ada")
                .unwrap()
                .unread_count,
            2
        );

        hub.open_conversation("room-token-ada").expect("open");
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .find(|c| c.id == "room-token-ada")
                .unwrap()
                .unread_count,
            0
        );
    }

    #[test]
    fn talk_send_text_appends_to_open_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: talk_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Talk Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        talk.messages.insert(
            "room-token-ada".into(),
            vec![ChatLine {
                id: "msg-1".into(),
                body: "hi".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();
        hub.open_conversation("room-token-ada").expect("open");
        hub.send_conversation_text("room-token-ada", "pong")
            .expect("send");
        assert_eq!(
            hub.open_thread().unwrap().lines.last().unwrap().body,
            "pong"
        );
    }

    #[test]
    fn talk_send_failure_sets_chat_error_and_keeps_list() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, ProviderError};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Talk Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        talk.messages.insert(
            "room-token-ada".into(),
            vec![ChatLine {
                id: "msg-1".into(),
                body: "hi".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();
        hub.open_conversation("room-token-ada").expect("open");
        assert_eq!(hub.visible_conversations().len(), 1);

        let mut failing = FakeTalkChatProvider::new(talk_account);
        failing.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: hub.config().talk_accounts[0].account_id.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Talk Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        failing.send_error = Some(ProviderError::new("talk send down"));
        hub.attach_chat_provider(Box::new(failing));
        let err = hub
            .send_conversation_text("room-token-ada", "again")
            .expect_err("fail");
        assert_eq!(err.message, "talk send down");
        assert_eq!(hub.visible_conversations().len(), 1);
        assert_eq!(hub.chat_error(), Some("talk send down"));
        assert_eq!(hub.open_thread().unwrap().lines.len(), 1);
    }

    #[test]
    fn talk_offline_session_keeps_list_and_blocks_history() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();
        hub.call.session_use.insert(talk_account, SessionUse::Down);
        assert!(hub.open_conversation("room-token-ada").is_err());
        assert_eq!(hub.visible_conversations().len(), 1);
    }

    #[test]
    fn talk_open_history_error_sets_chat_error_and_keeps_list() {
        use xbabel_core::{ConversationKind, ConversationSummary, ProviderError};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 3,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        talk.history_error = Some(ProviderError::new("talk history down"));
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations().len(), 1);

        let err = hub
            .open_conversation("room-token-ada")
            .expect_err("history down");
        assert_eq!(err.message, "talk history down");
        assert_eq!(hub.chat_error(), Some("talk history down"));
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .find(|c| c.id == "room-token-ada")
                .unwrap()
                .unread_count,
            3
        );
        assert!(hub.open_thread().is_none());
    }

    #[test]
    fn talk_list_error_leaves_cached_conversations_intact() {
        use xbabel_core::{ConversationKind, ConversationSummary, ProviderError};
        use xbabel_talk::FakeTalkChatProvider;

        let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
        let mut talk = FakeTalkChatProvider::new(talk_account.clone());
        talk.conversations = vec![ConversationSummary {
            id: "room-token-ada".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Keep Me".into(),
            unread_count: 1,
            latest_line: "ok".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(talk));
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Keep Me");

        let mut failing = FakeTalkChatProvider::new(talk_account);
        failing.list_error = Some(ProviderError::new("talk list down"));
        hub.attach_chat_provider(Box::new(failing));
        hub.refresh_live_inbox();
        assert_eq!(hub.chat_error(), Some("talk list down"));
        assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
    }

    #[test]
    fn slack_refresh_skips_disabled_accounts() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let slack_id = hub.config().slack_accounts[0].id.clone();
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 2,
            latest_line: "ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(slack));
        hub.set_slack_account_enabled(&slack_id, false)
            .expect("disable");
        hub.refresh_live_inbox();
        assert!(hub.visible_conversations().is_empty());
    }

    fn boot_slack_hub(context: ContextKind) -> (HubController, AccountId) {
        use xbabel_store::InMemorySecretStore;
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let slack_id = hub
            .add_slack_account(
                "Slack",
                "T01234567",
                "example-org",
                "U0ABCDEF",
                "xoxp-token",
                context,
            )
            .expect("slack");
        let account_id = hub
            .config()
            .slack_accounts
            .iter()
            .find(|a| a.id == slack_id)
            .unwrap()
            .account_id
            .clone();
        (hub, account_id)
    }

    #[test]
    fn slack_refresh_upserts_conversations_into_visible_inbox() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        // Public channels are filtered in xbabel-slack (`map_slack_conversation_kind`);
        // private Slack channels map to Group so Hub `is_stored` keeps them.
        slack.conversations = vec![
            ConversationSummary {
                id: "D001".into(),
                account_id: slack_account.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Slack Ada".into(),
                unread_count: 2,
                latest_line: "ping".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "G001".into(),
                account_id: slack_account.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Group,
                title: "#secret-ops".into(),
                unread_count: 1,
                latest_line: "private".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
        ];
        hub.attach_chat_provider(Box::new(slack));
        hub.refresh_live_inbox();

        let titles: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(titles, vec!["#secret-ops", "Slack Ada"]);
    }

    #[test]
    fn slack_context_filter_hides_chats_outside_selected_context() {
        use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 1,
            latest_line: "hey".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(slack));

        let teams = AccountId("teams:personal:2".into());
        hub.attach_chat_provider(Box::new(FakeChat {
            account_id: teams,
            health: SessionHealth::Connected,
            conversations: Ok(vec![chat_summary(
                "home",
                "teams:personal:2",
                ContextKind::Personal,
                ConversationKind::Direct,
                "Home",
                0,
                "yo",
            )]),
            messages: Ok(Vec::new()),
            send_error: None,
        }));

        hub.refresh_live_inbox();
        let all: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(all, vec!["Home", "Slack Ada"]);

        hub.set_context_filter(ContextFilter::Work);
        let work: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(work, vec!["Slack Ada"]);

        hub.set_context_filter(ContextFilter::Personal);
        let personal: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(personal, vec!["Home"]);
    }

    #[test]
    fn slack_list_error_leaves_cached_conversations_intact() {
        use xbabel_core::{ConversationKind, ConversationSummary, ProviderError};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Keep Me".into(),
            unread_count: 1,
            latest_line: "ok".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        hub.attach_chat_provider(Box::new(slack));
        hub.refresh_live_inbox();
        assert_eq!(hub.visible_conversations()[0].title, "Keep Me");

        let mut failing = FakeSlackChatProvider::new(slack_account);
        failing.list_error = Some(ProviderError::new("slack list down"));
        hub.attach_chat_provider(Box::new(failing));
        hub.refresh_live_inbox();
        assert_eq!(hub.chat_error(), Some("slack list down"));
        assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
    }

    #[test]
    fn slack_open_conversation_loads_latest_page() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 2,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        slack.messages.insert(
            "D001".into(),
            vec![ChatLine {
                id: "1710000000.000100".into(),
                body: "hello from slack".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(slack));
        hub.refresh_live_inbox();

        hub.open_conversation("D001").expect("open");
        assert_eq!(hub.open_thread().unwrap().lines[0].body, "hello from slack");
    }

    #[test]
    fn slack_open_conversation_marks_read_when_session_up() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 2,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        slack.messages.insert(
            "D001".into(),
            vec![ChatLine {
                id: "1710000000.000100".into(),
                body: "hello from slack".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(slack));
        hub.refresh_live_inbox();
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .find(|c| c.id == "D001")
                .unwrap()
                .unread_count,
            2
        );

        hub.open_conversation("D001").expect("open");
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .find(|c| c.id == "D001")
                .unwrap()
                .unread_count,
            0
        );
    }

    #[test]
    fn slack_send_text_appends_to_open_conversation() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        slack.messages.insert(
            "D001".into(),
            vec![ChatLine {
                id: "1710000000.000100".into(),
                body: "hi".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(slack));
        hub.refresh_live_inbox();
        hub.open_conversation("D001").expect("open");
        hub.send_conversation_text("D001", "pong").expect("send");
        assert_eq!(
            hub.open_thread().unwrap().lines.last().unwrap().body,
            "pong"
        );
    }

    #[test]
    fn slack_send_failure_sets_chat_error_and_keeps_list() {
        use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, ProviderError};
        use xbabel_slack::FakeSlackChatProvider;

        let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
        let mut slack = FakeSlackChatProvider::new(slack_account.clone());
        slack.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: slack_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        slack.messages.insert(
            "D001".into(),
            vec![ChatLine {
                id: "1710000000.000100".into(),
                body: "hi".into(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
                from_self: false,
            }],
        );
        hub.attach_chat_provider(Box::new(slack));
        hub.refresh_live_inbox();
        hub.open_conversation("D001").expect("open");
        assert_eq!(hub.visible_conversations().len(), 1);

        let mut failing = FakeSlackChatProvider::new(slack_account);
        failing.conversations = vec![ConversationSummary {
            id: "D001".into(),
            account_id: hub.config().slack_accounts[0].account_id.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }];
        failing.send_error = Some(ProviderError::new("slack send down"));
        hub.attach_chat_provider(Box::new(failing));
        let err = hub
            .send_conversation_text("D001", "again")
            .expect_err("fail");
        assert_eq!(err.message, "slack send down");
        assert_eq!(hub.visible_conversations().len(), 1);
        assert_eq!(hub.chat_error(), Some("slack send down"));
        assert_eq!(hub.open_thread().unwrap().lines.len(), 1);
    }

    #[test]
    fn add_carddav_address_book_stores_password_in_secret_store_not_config() {
        use xbabel_core::AddressBookSourceKind;
        use xbabel_mail::carddav_secret_key;
        use xbabel_store::{InMemorySecretStore, load_config};

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let source_id = hub
            .add_carddav_address_book(
                "Privat CardDAV",
                "https://carddav.example.test/addressbooks/joe/default/",
                "joe@example.test",
                "carddav-password-secret",
                ContextKind::Personal,
            )
            .expect("add carddav");

        let saved = std::fs::read_to_string(&cfg_path).expect("read config");
        assert!(!saved.contains("carddav-password-secret"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.address_book_sources.len(), 1);
        assert_eq!(reloaded.address_book_sources[0].id, source_id);
        assert_eq!(
            reloaded.address_book_sources[0].kind,
            AddressBookSourceKind::CardDav
        );
        assert_eq!(
            reloaded.address_book_sources[0].url,
            "https://carddav.example.test/addressbooks/joe/default/"
        );
        assert_eq!(
            reloaded.address_book_sources[0].username.as_deref(),
            Some("joe@example.test")
        );

        let account_id = reloaded.address_book_sources[0].account_id.clone();
        let key = carddav_secret_key(&account_id, &source_id);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("carddav-password-secret")
        );
    }

    #[test]
    fn add_sip_account_stores_password_in_secret_store_and_can_register() {
        use xbabel_core::{ProviderKind, SessionHealth, SipTransport};
        use xbabel_sip::sip_secret_key;
        use xbabel_store::{InMemorySecretStore, load_config};

        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let endpoint_id = hub
            .add_sip_account(
                "Büro Nebenstelle",
                "sip:pbx.example.test",
                "1001",
                "sip-password-secret",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("add sip");

        let saved = std::fs::read_to_string(&cfg_path).expect("read config");
        assert!(!saved.contains("sip-password-secret"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.sip_endpoints.len(), 1);
        assert_eq!(reloaded.sip_endpoints[0].id, endpoint_id);
        assert_eq!(reloaded.sip_endpoints[0].registrar, "sip:pbx.example.test");
        assert_eq!(reloaded.sip_endpoints[0].username, "1001");
        assert_eq!(reloaded.sip_endpoints[0].transport, SipTransport::Udp);
        assert!(reloaded.sip_endpoints[0].enabled);
        assert_eq!(
            reloaded
                .accounts
                .iter()
                .find(|a| a.provider == ProviderKind::Sip)
                .map(|a| a.display_name.as_str()),
            Some("Büro Nebenstelle")
        );

        let account_id = reloaded.sip_endpoints[0].account_id.clone();
        let key = sip_secret_key(&account_id, &endpoint_id);
        assert_eq!(
            hub.secrets().get_secret(&key).expect("get").as_deref(),
            Some("sip-password-secret")
        );

        let health = hub.register_sip_endpoint(&endpoint_id).expect("register");
        assert_eq!(health, SessionHealth::Connected);
        assert_eq!(
            hub.sip_registration_health(&endpoint_id),
            Some(SessionHealth::Connected)
        );

        hub.set_sip_endpoint_enabled(&endpoint_id, false)
            .expect("disable");
        assert_eq!(
            hub.sip_registration_health(&endpoint_id),
            Some(SessionHealth::Offline)
        );
    }

    fn boot_sip_hub() -> (HubController, String, AccountId) {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        (hub, endpoint_id, account_id)
    }

    #[test]
    fn placing_a_sip_call_connects_and_marks_media_busy() {
        let (mut hub, endpoint_id, _) = boot_sip_hub();
        assert!(hub.can_place_sip_call(&endpoint_id));
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        assert_eq!(
            hub.call_banner().map(|b| b.state),
            Some(CallState::Connected)
        );
        assert!(hub.media_busy());
        assert!(!hub.can_place_sip_call(&endpoint_id));
    }

    #[test]
    fn mute_and_hangup_clear_sip_media_busy() {
        let (mut hub, endpoint_id, account_id) = boot_sip_hub();
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        hub.mute_call(&account_id, true).expect("mute");
        hub.hangup_call(&account_id).expect("hangup");
        assert!(!hub.media_busy());
        assert!(hub.can_place_sip_call(&endpoint_id));
    }

    #[test]
    fn work_quiet_hours_suppress_sip_ringer_sound_outside_window() {
        let (mut hub, _, account_id) = boot_sip_hub();
        // Default work quiet hours: enabled, active 08–18.
        let night = hub.receive_incoming_call(&account_id, 22);
        assert!(night.badge);
        assert!(!night.sound);
        assert!(!night.desktop);
        hub.reject_call(&account_id).expect("reject");
        let day = hub.receive_incoming_call(&account_id, 10);
        assert!(day.sound);
        assert!(day.desktop);
    }

    #[test]
    fn active_sip_call_blocks_meeting_stage_join() {
        use xbabel_core::{MeetingLink, MeetingPlatform};

        let (mut hub, endpoint_id, account_id) = boot_sip_hub();
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        hub.store
            .upsert_unified_event(&UnifiedEvent {
                id: "meet-1".into(),
                title: "Standup".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                meeting_links: vec![MeetingLink {
                    platform: MeetingPlatform::Jitsi,
                    url: "https://meet.jit.si/xbabel-test".into(),
                }],
                ..UnifiedEvent::default()
            })
            .expect("event");
        hub.refresh_from_store().expect("refresh");
        let err = hub
            .join_event_meeting("meet-1", 1_700_000_100)
            .expect_err("blocked");
        assert!(err.message.contains("Call blockiert"));
        hub.hangup_call(&account_id).expect("hangup");
        hub.join_event_meeting("meet-1", 1_700_000_100)
            .expect("join after hangup");
    }

    #[test]
    fn english_active_call_blocks_the_meeting_stage() {
        use xbabel_core::{MeetingLink, MeetingPlatform};

        let (mut hub, endpoint_id, _account_id) = boot_sip_hub();
        hub.resolve_interface_language("en");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        hub.store
            .upsert_unified_event(&UnifiedEvent {
                id: "meet-1".into(),
                title: "Standup".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                meeting_links: vec![MeetingLink {
                    platform: MeetingPlatform::Jitsi,
                    url: "https://meet.jit.si/xbabel-test".into(),
                }],
                ..UnifiedEvent::default()
            })
            .expect("event");
        hub.refresh_from_store().expect("refresh");
        let err = hub
            .join_event_meeting("meet-1", 1_700_000_100)
            .expect_err("blocked");
        assert_eq!(
            err.message,
            "An active Call blocks joining the MeetingStage"
        );
    }

    #[test]
    fn english_teams_start_failure_keeps_the_teams_name() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.teams_start_failed(), "Teams failed to start");
    }

    #[test]
    fn german_teams_start_failure_keeps_the_teams_name() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.teams_start_failed(), "Teams Start fehlgeschlagen");
    }

    #[test]
    fn english_microphone_label_is_microphone() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.meeting_stage_microphone_label(), "Microphone");
    }

    #[test]
    fn german_microphone_label_is_mikrofon() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.meeting_stage_microphone_label(), "Mikrofon");
    }

    #[test]
    fn shortcuts_stay_mute_answer_and_hangup_and_ctrl_k_stays_unbound() {
        use xbabel_core::{HotkeyId, RecordingHotkeys, TrayPointer, tray_pointer_decision};

        let keys = RecordingHotkeys::default();
        let (mut hub, _, _) = boot_sip_hub();
        hub.attach_hotkeys(Box::new(keys.clone()));
        hub.install_default_call_hotkeys().expect("install");
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
        let bindings = keys.bindings();
        assert_eq!(
            bindings
                .iter()
                .map(|binding| binding.id)
                .collect::<Vec<_>>(),
            vec![HotkeyId::Mute, HotkeyId::Answer, HotkeyId::Hangup]
        );
        assert!(bindings.iter().all(|binding| binding.chord != "Ctrl+K"));
    }

    #[test]
    fn middle_click_leaves_the_window_and_the_section() {
        use xbabel_core::{TrayPointer, tray_pointer_decision};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Drafts);
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Middle));
        assert!(hub.hub_window_visible());
        assert_eq!(hub.section(), HubSection::Drafts);
    }

    #[test]
    fn right_click_leaves_the_window_and_the_section() {
        use xbabel_core::{TrayPointer, tray_pointer_decision};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calendar);
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Right));
        assert!(!hub.hub_window_visible());
        assert_eq!(hub.section(), HubSection::Calendar);
    }

    #[test]
    fn hiding_leaves_the_meeting_stage_up() {
        use xbabel_core::{TrayPointer, tray_pointer_decision};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.active_stage = Some(ActiveStageInfo {
            event_id: "meet".into(),
            title: "Standup".into(),
            account_id: AccountId("acct".into()),
            context: ContextKind::Work,
            link: MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            },
            started_epoch_secs: 1_700_000_000,
            muted: false,
        });
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Left { focused: true }));
        assert!(!hub.hub_window_visible());
        assert_eq!(
            hub.active_stage().map(|stage| stage.event_id.as_str()),
            Some("meet")
        );
        assert_eq!(
            hub.active_stage().map(|stage| stage.title.as_str()),
            Some("Standup")
        );
    }

    #[test]
    fn hiding_leaves_the_call_up() {
        use xbabel_core::{TrayPointer, tray_pointer_decision};

        let (mut hub, endpoint_id, _) = boot_sip_hub();
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
        assert!(!hub.hub_window_visible());
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn showing_leaves_the_hub_section() {
        use xbabel_core::{TrayPointer, tray_pointer_decision};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calls);
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
        assert!(!hub.hub_window_visible());
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Left { focused: false }));
        assert!(hub.hub_window_visible());
        assert_eq!(hub.section(), HubSection::Calls);
    }

    #[test]
    fn hiding_leaves_the_hub_section() {
        use xbabel_core::{TrayPointer, TrayPointerDecision, tray_pointer_decision};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Settings);
        let decision = tray_pointer_decision(TrayPointer::Left { focused: true });
        assert_eq!(decision, TrayPointerDecision::Hide);
        hub.apply_window_visibility(decision);
        assert_eq!(hub.section(), HubSection::Settings);
        assert!(!hub.hub_window_visible());
    }

    #[test]
    fn the_hub_starts_with_the_window_visible() {
        use xbabel_core::RecordingTray;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(hub.hub_window_visible());
        hub.attach_tray(Box::new(RecordingTray::default()));
        hub.sync_tray();
        assert!(hub.hub_window_visible());
    }

    #[test]
    fn tray_tracks_idle_ringing_and_in_call_and_dispatches_actions() {
        use xbabel_core::{RecordingTray, TrayAction, TrayState};

        let tray = RecordingTray::default();
        let (mut hub, _, account_id) = boot_sip_hub();
        hub.attach_tray(Box::new(tray.clone()));
        hub.sync_tray();
        assert_eq!(tray.state(), TrayState::Idle);

        hub.receive_incoming_call(&account_id, 10);
        hub.sync_tray();
        assert_eq!(tray.state(), TrayState::Ringing);

        hub.answer_call(&account_id).expect("answer");
        hub.sync_tray();
        assert_eq!(tray.state(), TrayState::InCall);

        hub.dispatch_tray_action(TrayAction::Hangup)
            .expect("hangup");
        hub.sync_tray();
        assert_eq!(tray.state(), TrayState::Idle);
        assert!(tray.actions().contains(&TrayAction::Hangup));
    }

    #[test]
    fn global_hotkeys_dispatch_mute_answer_hangup_without_stealing_ctrl_k() {
        use xbabel_core::{HotkeyId, RecordingHotkeys};

        let keys = RecordingHotkeys::default();
        let (mut hub, _, account_id) = boot_sip_hub();
        hub.attach_hotkeys(Box::new(keys.clone()));
        hub.install_default_call_hotkeys().expect("install");
        let bindings = keys.bindings();
        assert!(
            bindings
                .iter()
                .any(|b| b.id == HotkeyId::Mute && b.chord != "Ctrl+K")
        );
        assert!(bindings.iter().all(|b| b.chord != "Ctrl+K"));

        hub.receive_incoming_call(&account_id, 10);
        hub.dispatch_hotkey(HotkeyId::Answer).expect("answer");
        assert_eq!(
            hub.call_banner().map(|b| b.state),
            Some(CallState::Connected)
        );
        hub.dispatch_hotkey(HotkeyId::Mute).expect("mute");
        hub.dispatch_hotkey(HotkeyId::Hangup).expect("hangup");
        assert!(hub.call_banner().is_none());
        let fired = keys.fired();
        assert!(fired.contains(&HotkeyId::Answer));
        assert!(fired.contains(&HotkeyId::Mute));
        assert!(fired.contains(&HotkeyId::Hangup));
    }

    struct PagedChat {
        account_id: AccountId,
        pages: Vec<Vec<ConversationSummary>>,
        channels: Vec<ChannelSummary>,
        older_error: Option<String>,
        sync_older_pages: bool,
        released: std::sync::atomic::AtomicU32,
    }

    impl ChatProvider for PagedChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(self.pages.first().cloned().unwrap_or_default())
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.released.store(1, std::sync::atomic::Ordering::Release);
            self.list_conversations()
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            let next = self.released.load(std::sync::atomic::Ordering::Acquire) + 1;
            if !self.sync_older_pages && next > CONVERSATION_ARCHIVE_PAGE_CAP {
                return Ok(Vec::new());
            }
            if next > 1
                && let Some(message) = &self.older_error
            {
                return Err(ProviderError::new(message.clone()));
            }
            let index = usize::try_from(next).unwrap_or(0);
            let Some(rows) = self.pages.get(index.wrapping_sub(1)) else {
                return Ok(Vec::new());
            };
            self.released
                .store(next, std::sync::atomic::Ordering::Release);
            Ok(rows.clone())
        }

        fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
            Ok(self.channels.clone())
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            self.sync_older_pages
        }

        fn has_conversation_list(&self) -> bool {
            !self.pages.is_empty()
        }

        fn has_older_conversations(&self) -> bool {
            let released = self.released.load(std::sync::atomic::Ordering::Acquire);
            let next = released.saturating_add(1);
            if !self.sync_older_pages && next > CONVERSATION_ARCHIVE_PAGE_CAP {
                return false;
            }
            usize::try_from(next).is_ok_and(|index| index >= 1 && index <= self.pages.len())
        }
    }

    fn archive_summary(
        account: &str,
        context: ContextKind,
        id: &str,
        title: &str,
        kind: ConversationKind,
    ) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: AccountId(account.into()),
            context,
            kind,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    #[test]
    fn hub_load_more_keeps_an_org_chat_whose_id_the_personal_account_also_has() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-personal".into()),
            pages: vec![vec![archive_summary(
                "teams-personal",
                ContextKind::Personal,
                "48:notes",
                "Privat",
                ConversationKind::Direct,
            )]],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "48:notes",
                    "Arbeit",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();

        hub.load_more_conversations();

        assert!(visible_titles(&hub).contains(&"Arbeit".to_string()));
    }

    #[test]
    fn hub_refresh_shows_the_conversation_list_without_a_page_number() {
        struct ListedChat {
            account_id: AccountId,
        }

        impl ChatProvider for ListedChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:bea@unq.gbl.spaces",
                    "Bea",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )])
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(ListedChat {
            account_id: AccountId("teams-org".into()),
        }));
        hub.refresh_live_inbox();

        assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
    }

    #[test]
    fn hub_load_more_asks_for_older_conversations_without_a_page_number() {
        struct OlderChat {
            account_id: AccountId,
        }

        impl ChatProvider for OlderChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.list_conversations()
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )])
            }

            fn has_older_conversations(&self) -> bool {
                true
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(OlderChat {
            account_id: AccountId("teams-org".into()),
        }));
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        assert_eq!(
            visible_titles(&hub),
            vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
        );
    }

    #[test]
    fn hub_asks_for_the_list_the_open_stream_and_load_more_without_a_page_number() {
        struct AskedChat {
            account_id: AccountId,
        }

        impl ChatProvider for AskedChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "From List",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )])
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )])
            }

            fn has_older_conversations(&self) -> bool {
                true
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(vec![ChatLine::plain("latest", "newest only")])
            }

            fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(vec![
                    ChatLine::plain("older", "earlier line"),
                    ChatLine::plain("latest", "newest line"),
                ])
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(AskedChat {
            account_id: AccountId("teams-org".into()),
        }));
        hub.refresh_live_inbox();
        assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);

        hub.open_conversation("19:ada@unq.gbl.spaces")
            .expect("open");
        let lines = hub
            .open_thread()
            .expect("open stream")
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>();
        assert_eq!(lines, vec!["earlier line", "newest line"]);

        hub.load_more_conversations();
        assert_eq!(
            visible_titles(&hub),
            vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
        );
    }

    #[test]
    fn hub_shows_older_chats_loading_without_a_page_number() {
        struct WalkingChat {
            account_id: AccountId,
        }

        impl ChatProvider for WalkingChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.list_conversations()
            }

            fn syncs_older_conversation_pages(&self) -> bool {
                true
            }

            fn has_older_conversations(&self) -> bool {
                true
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-2@unq.gbl.spaces",
                    "Archive 2",
                    ConversationKind::Direct,
                )])
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(WalkingChat {
            account_id: AccountId("teams-org".into()),
        }));
        hub.refresh_live_inbox();

        assert_eq!(
            hub.older_chats_label(),
            Some("Ältere Chats werden geladen…")
        );
        assert_eq!(hub.load_more_conversations_label(), None);
    }

    #[test]
    fn hub_keeps_loading_older_chats_while_older_conversations_remain() {
        use std::sync::atomic::{AtomicU32, Ordering};

        struct WalkingChat {
            account_id: AccountId,
            released: AtomicU32,
        }

        impl ChatProvider for WalkingChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.list_conversations()
            }

            fn syncs_older_conversation_pages(&self) -> bool {
                true
            }

            fn has_older_conversations(&self) -> bool {
                self.released.load(Ordering::Acquire) < 2
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                let step = self.released.fetch_add(1, Ordering::AcqRel);
                let (id, title) = if step == 0 {
                    ("19:archive-2@unq.gbl.spaces", "Archive 2")
                } else {
                    ("19:archive-3@unq.gbl.spaces", "Archive 3")
                };
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    id,
                    title,
                    ConversationKind::Direct,
                )])
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(WalkingChat {
            account_id: AccountId("teams-org".into()),
            released: AtomicU32::new(0),
        }));
        hub.refresh_live_inbox();
        hub.ask_conversation_list();

        assert_eq!(
            visible_titles(&hub),
            vec!["Archive 1".to_string(), "Archive 2".to_string()]
        );
        assert_eq!(
            hub.older_chats_label(),
            Some("Ältere Chats werden geladen…")
        );
    }

    #[test]
    fn hub_replaces_the_conversation_list_when_the_snapshot_is_empty() {
        use std::sync::atomic::{AtomicU32, Ordering};

        struct RefreshingChat {
            account_id: AccountId,
            fetches: AtomicU32,
        }

        impl ChatProvider for RefreshingChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(Vec::new())
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                let fetch = self.fetches.fetch_add(1, Ordering::AcqRel);
                if fetch == 0 {
                    return Ok(vec![archive_summary(
                        "teams-org",
                        ContextKind::Work,
                        "19:ada@unq.gbl.spaces",
                        "Ada Lovelace",
                        ConversationKind::Direct,
                    )]);
                }
                Ok(Vec::new())
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(RefreshingChat {
            account_id: AccountId("teams-org".into()),
            fetches: AtomicU32::new(0),
        }));
        hub.refresh_live_inbox();
        assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
        hub.refresh_live_inbox();
        assert_eq!(visible_titles(&hub), Vec::<String>::new());
    }

    #[test]
    fn hub_open_shows_the_stream_without_a_page_number() {
        struct StreamChat {
            account_id: AccountId,
        }

        impl ChatProvider for StreamChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.list_conversations()
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(vec![ChatLine::plain("latest", "newest only")])
            }

            fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(vec![
                    ChatLine::plain("older", "earlier line"),
                    ChatLine::plain("latest", "newest line"),
                ])
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(StreamChat {
            account_id: AccountId("teams-org".into()),
        }));
        hub.refresh_live_inbox();
        hub.open_conversation("19:ada@unq.gbl.spaces")
            .expect("open");

        let lines = hub
            .open_thread()
            .expect("open stream")
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>();
        assert_eq!(lines, vec!["earlier line", "newest line"]);
    }

    #[test]
    fn hub_open_channel_shows_the_stream_without_a_page_number() {
        struct ChannelChat {
            account_id: AccountId,
        }

        impl ChatProvider for ChannelChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(Vec::new())
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(vec![ChatLine::plain("newest", "newest only")])
            }

            fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(vec![
                    ChatLine::plain("earlier", "earlier line"),
                    ChatLine::plain("newest", "newest line"),
                ])
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        let account = AccountId("teams-org".into());
        hub.cached_channels.push(xbabel_core::ChannelSummary {
            id: "ops".into(),
            account_id: account.clone(),
            title: "Ops".into(),
            unread_count: 0,
            latest_line: String::new(),
        });
        hub.attach_chat_provider(Box::new(ChannelChat {
            account_id: account.clone(),
        }));
        hub.mark_session_teams_client(&account);
        hub.open_channel("ops").expect("open Channel");

        let lines = hub
            .open_thread()
            .expect("open stream")
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>();
        assert_eq!(lines, vec!["earlier line", "newest line"]);
    }

    #[test]
    fn hub_walk_asks_for_older_conversations_without_a_page_number() {
        struct WalkingChat {
            account_id: AccountId,
            walked: std::sync::atomic::AtomicBool,
        }

        impl ChatProvider for WalkingChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.list_conversations()
            }

            fn syncs_older_conversation_pages(&self) -> bool {
                true
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.walked
                    .store(true, std::sync::atomic::Ordering::Release);
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-2@unq.gbl.spaces",
                    "Archive 2",
                    ConversationKind::Direct,
                )])
            }

            fn has_older_conversations(&self) -> bool {
                !self.walked.load(std::sync::atomic::Ordering::Acquire)
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(WalkingChat {
            account_id: AccountId("teams-org".into()),
            walked: std::sync::atomic::AtomicBool::new(false),
        }));
        hub.refresh_live_inbox();
        assert_eq!(
            hub.older_chats_label(),
            Some("Ältere Chats werden geladen…")
        );
        hub.continue_older_conversations();

        assert_eq!(
            visible_titles(&hub),
            vec!["Archive 1".to_string(), "Archive 2".to_string()]
        );
        assert_eq!(hub.older_chats_label(), None);
    }

    #[test]
    fn hub_tick_asks_for_older_conversations_without_a_page_number() {
        struct WalkingChat {
            account_id: AccountId,
            walked: std::sync::atomic::AtomicBool,
        }

        impl ChatProvider for WalkingChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.list_conversations()
            }

            fn syncs_older_conversation_pages(&self) -> bool {
                true
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.walked
                    .store(true, std::sync::atomic::Ordering::Release);
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-2@unq.gbl.spaces",
                    "Archive 2",
                    ConversationKind::Direct,
                )])
            }

            fn has_older_conversations(&self) -> bool {
                !self.walked.load(std::sync::atomic::Ordering::Acquire)
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(WalkingChat {
            account_id: AccountId("teams-org".into()),
            walked: std::sync::atomic::AtomicBool::new(false),
        }));
        hub.refresh_live_inbox();
        hub.ask_conversation_list();

        assert_eq!(
            visible_titles(&hub),
            vec!["Archive 1".to_string(), "Archive 2".to_string()]
        );
    }

    #[test]
    fn the_one_second_tick_asks_the_hub_for_the_conversation_list() {
        let main = include_str!("../main.rs");
        let tick = main
            .split("timer(StdDuration::from_secs(1))")
            .nth(1)
            .expect("one-second tick")
            .split("personal_listing_poll_due")
            .next()
            .expect("tick body");
        assert!(tick.contains("ask_conversation_list()"));
        assert!(!tick.contains("continue_older_conversations"));
    }

    #[test]
    fn the_one_second_tick_refreshes_the_stream_and_the_search() {
        let main = include_str!("../main.rs");
        let tick = main
            .split("timer(StdDuration::from_secs(1))")
            .nth(1)
            .expect("one-second tick")
            .split("personal_listing_poll_due")
            .next()
            .expect("tick body");
        assert!(tick.contains("refresh_stream("));
        assert!(tick.contains("refresh_search("));
        assert!(tick.contains("ask_conversation_list()"));
        assert!(!tick.contains("older_chats_label()"));
        assert!(!tick.contains("conversation_pages_listed"));
    }

    #[test]
    fn hub_tick_keeps_a_personal_account_as_one_snapshot() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(paged_chat(
            "teams-personal",
            vec![
                vec![archive_summary(
                    "teams-personal",
                    ContextKind::Personal,
                    "chat-family",
                    "Family",
                    ConversationKind::Group,
                )],
                vec![archive_summary(
                    "teams-personal",
                    ContextKind::Personal,
                    "chat-holiday",
                    "Holiday",
                    ConversationKind::Group,
                )],
            ],
        )));
        hub.set_context_filter(ContextFilter::Personal);
        hub.refresh_live_inbox();
        hub.ask_conversation_list();

        assert_eq!(visible_titles(&hub), vec!["Family".to_string()]);
    }

    #[test]
    fn the_conversation_list_shell_asks_the_hub_for_both_archive_lines() {
        let calendar = include_str!("../ui_calendar.rs");
        let chats = calendar
            .split("fn render_chats")
            .nth(1)
            .expect("Chats")
            .split("fn render_chat_context_inspector")
            .next()
            .expect("Chats body");
        assert!(chats.contains("older_chats_label()"));
        assert!(chats.contains("load_more_conversations_label()"));
        assert!(chats.contains("load_more_conversations()"));
    }

    #[test]
    fn hub_one_shot_account_stays_one_snapshot() {
        struct OneShot {
            account_id: AccountId,
        }

        impl ChatProvider for OneShot {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )])
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(OneShot {
            account_id: AccountId("teams-org".into()),
        }));
        hub.refresh_live_inbox();
        hub.ask_conversation_list();
        hub.load_more_conversations();

        assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
        assert_eq!(hub.older_chats_label(), None);
        assert_eq!(hub.load_more_conversations_label(), None);
    }

    #[test]
    fn hub_refresh_keeps_the_newest_org_page_visible_while_older_pages_load() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-2@unq.gbl.spaces",
                    "Archive 2",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: true,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();

        assert_eq!(visible_titles(&hub), vec!["Archive 1".to_string()]);
        assert_eq!(
            hub.older_chats_label(),
            Some("Ältere Chats werden geladen…")
        );
        assert_eq!(hub.load_more_conversations_label(), None);
    }

    #[test]
    fn hub_continue_appends_the_next_older_org_page() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-2@unq.gbl.spaces",
                    "Archive 2",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: true,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();
        hub.continue_older_conversations();

        assert_eq!(
            visible_titles(&hub),
            vec!["Archive 1".to_string(), "Archive 2".to_string()]
        );
        assert_eq!(hub.older_chats_label(), None);
    }

    #[test]
    fn hub_refresh_keeps_older_org_chats_after_the_walk_finished() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-1@unq.gbl.spaces",
                    "Archive 1",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:archive-2@unq.gbl.spaces",
                    "Archive 2",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: true,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();
        hub.continue_older_conversations();
        hub.refresh_live_inbox();

        assert_eq!(
            visible_titles(&hub),
            vec!["Archive 1".to_string(), "Archive 2".to_string()]
        );
        assert_eq!(hub.older_chats_label(), None);
    }

    #[test]
    fn hub_reboot_keeps_older_org_chats_after_the_archive_walk_finished() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("hub.sqlite");
        let pages = vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-2@unq.gbl.spaces",
                "Archive 2",
                ConversationKind::Direct,
            )],
        ];
        {
            let store = SqliteHubStore::open(&path).expect("store");
            let mut hub =
                HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
            hub.attach_chat_provider(Box::new(PagedChat {
                account_id: AccountId("teams-org".into()),
                pages: pages.clone(),
                channels: Vec::new(),
                older_error: None,
                sync_older_pages: true,
                released: std::sync::atomic::AtomicU32::new(1),
            }));
            hub.refresh_live_inbox();
            hub.continue_older_conversations();
        }
        let store = SqliteHubStore::open(&path).expect("reopen");
        let mut hub =
            HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("reboot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages,
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: true,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();

        assert_eq!(
            visible_titles(&hub),
            vec!["Archive 1".to_string(), "Archive 2".to_string()]
        );
        assert_eq!(hub.older_chats_label(), None);
    }

    #[test]
    fn hub_live_inbox_refresh_returns_before_the_page_fetch_finishes() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Condvar, Mutex};
        use std::time::{Duration, Instant};

        struct Gate(Arc<(Mutex<bool>, Condvar)>);
        impl Drop for Gate {
            fn drop(&mut self) {
                let (lock, cv) = &*self.0;
                *lock.lock().expect("gate") = true;
                cv.notify_all();
            }
        }

        struct SlowPage {
            account_id: AccountId,
            gate: Arc<(Mutex<bool>, Condvar)>,
            running: Arc<AtomicBool>,
            ready: Arc<Mutex<Option<Vec<ConversationSummary>>>>,
        }

        impl ChatProvider for SlowPage {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(Vec::new())
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn begin_background_inbox_refresh(&self) -> bool {
                if self.running.swap(true, Ordering::AcqRel) {
                    return true;
                }
                let gate = Arc::clone(&self.gate);
                let ready = Arc::clone(&self.ready);
                let running = Arc::clone(&self.running);
                std::thread::spawn(move || {
                    let (lock, cv) = &*gate;
                    let mut open = lock.lock().expect("gate");
                    while !*open {
                        open = cv.wait(open).expect("gate");
                    }
                    *ready.lock().expect("ready") = Some(vec![archive_summary(
                        "teams-org",
                        ContextKind::Work,
                        "19:neu@unq.gbl.spaces",
                        "Neu",
                        ConversationKind::Direct,
                    )]);
                    running.store(false, Ordering::Release);
                });
                true
            }

            fn background_inbox_refresh_pending(&self) -> bool {
                self.running.load(Ordering::Acquire) || self.ready.lock().expect("ready").is_some()
            }

            fn take_background_inbox_refresh(
                &self,
            ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
                self.ready.lock().expect("ready").take().map(Ok)
            }
        }

        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let _open_on_drop = Gate(Arc::clone(&gate));
        let opened_early = Arc::new(AtomicBool::new(false));
        let watchdog_gate = Arc::clone(&gate);
        let watchdog_flag = Arc::clone(&opened_early);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            let (lock, cv) = &*watchdog_gate;
            let mut open = lock.lock().expect("gate");
            if !*open {
                watchdog_flag.store(true, Ordering::SeqCst);
                *open = true;
                cv.notify_all();
            }
        });
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(SlowPage {
            account_id: AccountId("teams-org".into()),
            gate: Arc::clone(&gate),
            running: Arc::new(AtomicBool::new(false)),
            ready: Arc::new(Mutex::new(None)),
        }));
        let started = Instant::now();
        hub.refresh_live_inbox_at(12);
        assert!(
            started.elapsed() < Duration::from_millis(400),
            "live inbox refresh blocked the caller"
        );
        assert!(
            !opened_early.load(Ordering::SeqCst),
            "live inbox refresh blocked the caller"
        );
        assert!(
            !visible_titles(&hub).iter().any(|title| title == "Neu"),
            "the blocked page must not be visible before it finishes"
        );
        *gate.0.lock().expect("gate") = true;
        gate.1.notify_all();
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut applied = false;
        while Instant::now() < deadline {
            if hub.apply_background_inbox_refresh(12) {
                applied = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(applied, "finished page was not applied");
        assert_eq!(visible_titles(&hub), vec!["Neu".to_string()]);
    }

    #[test]
    fn hub_offers_load_more_when_an_older_org_page_fails_past_the_old_cap() {
        struct LateFail {
            account_id: AccountId,
            released: std::sync::atomic::AtomicU32,
        }

        impl LateFail {
            fn row(&self, index: u32) -> Result<Vec<ConversationSummary>, ProviderError> {
                if index >= 6 {
                    return Err(ProviderError::new("Archivseite nicht geladen"));
                }
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    &format!("19:archive-{index}@unq.gbl.spaces"),
                    &format!("Archive {index}"),
                    ConversationKind::Direct,
                )])
            }
        }

        impl ChatProvider for LateFail {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.row(1)
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                self.released.store(1, std::sync::atomic::Ordering::Release);
                self.list_conversations()
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                let next = self.released.load(std::sync::atomic::Ordering::Acquire) + 1;
                let rows = self.row(next)?;
                self.released
                    .store(next, std::sync::atomic::Ordering::Release);
                Ok(rows)
            }

            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn syncs_older_conversation_pages(&self) -> bool {
                true
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn has_older_conversations(&self) -> bool {
                self.released.load(std::sync::atomic::Ordering::Acquire) < 6
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(LateFail {
            account_id: AccountId("teams-org".into()),
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();
        for _ in 0..6 {
            if hub.older_chats_label().is_none() {
                break;
            }
            hub.continue_older_conversations();
        }

        assert_eq!(hub.chat_error(), Some("Archivseite nicht geladen"));
        assert_eq!(hub.older_chats_label(), None);
        assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
    }

    #[test]
    fn hub_sync_lists_org_pages_past_the_old_cap() {
        let pages = (1..=6)
            .map(|page| {
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    &format!("19:archive-{page}@unq.gbl.spaces"),
                    &format!("Archive {page}"),
                    ConversationKind::Direct,
                )]
            })
            .collect();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages,
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: true,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();
        for _ in 0..6 {
            if hub.older_chats_label().is_none() {
                break;
            }
            hub.continue_older_conversations();
        }

        assert_eq!(
            visible_titles(&hub),
            (1..=6)
                .map(|page| format!("Archive {page}"))
                .collect::<Vec<_>>()
        );
        assert_eq!(hub.older_chats_label(), None);
        assert_eq!(hub.load_more_conversations_label(), None);
    }

    #[test]
    fn hub_shows_page_one_and_offers_load_more_when_a_visible_account_has_a_next_page() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();

        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace"]
        );
        assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
    }

    #[test]
    fn weitere_laden_is_absent_on_channels() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();

        hub.set_section(HubSection::Chats);
        assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
        hub.set_section(HubSection::Groups);
        assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
        hub.set_section(HubSection::Channels);
        assert_eq!(hub.load_more_conversations_label(), None);
    }

    #[test]
    fn hub_load_more_appends_the_next_conversation_page() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace", "Grace Hopper"]
        );
    }

    fn visible_titles(hub: &HubController) -> Vec<String> {
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.clone())
            .collect()
    }

    #[test]
    fn hub_load_more_in_context_all_appends_the_next_page_for_every_account() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-personal".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-personal",
                    ContextKind::Personal,
                    "chat-family",
                    "Family",
                    ConversationKind::Group,
                )],
                vec![archive_summary(
                    "teams-personal",
                    ContextKind::Personal,
                    "chat-holiday",
                    "Holiday",
                    ConversationKind::Group,
                )],
            ],
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.set_context_filter(ContextFilter::All);
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        assert_eq!(
            visible_titles(&hub),
            vec![
                "Ada Lovelace".to_string(),
                "Family".to_string(),
                "Grace Hopper".to_string(),
                "Holiday".to_string(),
            ]
        );
    }

    fn paged_chat(account: &str, pages: Vec<Vec<ConversationSummary>>) -> PagedChat {
        PagedChat {
            account_id: AccountId(account.into()),
            pages,
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }
    }

    fn boot_work_and_personal_archive() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(paged_chat(
            "teams-org",
            vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
        )));
        hub.attach_chat_provider(Box::new(paged_chat(
            "teams-personal",
            vec![
                vec![archive_summary(
                    "teams-personal",
                    ContextKind::Personal,
                    "chat-family",
                    "Family",
                    ConversationKind::Group,
                )],
                vec![archive_summary(
                    "teams-personal",
                    ContextKind::Personal,
                    "chat-holiday",
                    "Holiday",
                    ConversationKind::Group,
                )],
            ],
        )));
        hub
    }

    #[test]
    fn hub_load_more_in_work_context_appends_only_work_accounts() {
        let mut hub = boot_work_and_personal_archive();
        hub.set_context_filter(ContextFilter::Work);
        hub.refresh_live_inbox();
        hub.load_more_conversations();
        hub.set_context_filter(ContextFilter::All);

        assert_eq!(
            visible_titles(&hub),
            vec![
                "Ada Lovelace".to_string(),
                "Family".to_string(),
                "Grace Hopper".to_string(),
            ]
        );
    }

    #[test]
    fn hub_load_more_in_personal_context_appends_only_personal_accounts() {
        let mut hub = boot_work_and_personal_archive();
        hub.set_context_filter(ContextFilter::Personal);
        hub.refresh_live_inbox();
        hub.load_more_conversations();
        hub.set_context_filter(ContextFilter::All);

        assert_eq!(
            visible_titles(&hub),
            vec![
                "Ada Lovelace".to_string(),
                "Family".to_string(),
                "Holiday".to_string(),
            ]
        );
    }

    #[test]
    fn hub_hides_load_more_after_five_pages_for_that_account() {
        let pages = (1..=6)
            .map(|page| {
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    &format!("19:archive-{page}@unq.gbl.spaces"),
                    &format!("Archive {page}"),
                    ConversationKind::Direct,
                )]
            })
            .collect();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(paged_chat("teams-org", pages)));
        hub.refresh_live_inbox();
        for _ in 0..4 {
            hub.load_more_conversations();
        }

        assert_eq!(
            visible_titles(&hub),
            (1..=5)
                .map(|page| format!("Archive {page}"))
                .collect::<Vec<_>>()
        );
        assert_eq!(hub.load_more_conversations_label(), None);
        hub.load_more_conversations();
        assert_eq!(
            visible_titles(&hub),
            (1..=5)
                .map(|page| format!("Archive {page}"))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn hub_refresh_drops_load_more_depth_and_returns_to_page_one() {
        let pages = (1..=3)
            .map(|page| {
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    &format!("19:archive-{page}@unq.gbl.spaces"),
                    &format!("Archive {page}"),
                    ConversationKind::Direct,
                )]
            })
            .collect();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(paged_chat("teams-org", pages)));
        hub.refresh_live_inbox();
        hub.load_more_conversations();
        hub.refresh_live_inbox();

        assert_eq!(visible_titles(&hub), vec!["Archive 1".to_string()]);
        assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
        hub.load_more_conversations();
        assert_eq!(
            visible_titles(&hub),
            vec!["Archive 1".to_string(), "Archive 2".to_string()]
        );
    }

    #[test]
    fn hub_refresh_replaces_cached_conversations_with_an_empty_first_page() {
        use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

        struct RefreshingChat {
            account_id: AccountId,
            page_one_fetches: AtomicU32,
            offers_older_page: AtomicBool,
        }

        impl ChatProvider for RefreshingChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }

            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:stale@unq.gbl.spaces",
                    "Stale Cache",
                    ConversationKind::Direct,
                )])
            }

            fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                let fetch = self.page_one_fetches.fetch_add(1, Ordering::SeqCst);
                if fetch == 0 {
                    self.offers_older_page.store(true, Ordering::SeqCst);
                    return Ok(vec![archive_summary(
                        "teams-org",
                        ContextKind::Work,
                        "19:ada@unq.gbl.spaces",
                        "Ada Lovelace",
                        ConversationKind::Direct,
                    )]);
                }
                self.offers_older_page.store(false, Ordering::SeqCst);
                Ok(Vec::new())
            }

            fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )])
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn has_older_conversations(&self) -> bool {
                self.offers_older_page.load(Ordering::SeqCst)
            }

            fn latest_messages(
                &self,
                _conversation_id: &str,
            ) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(
                &mut self,
                _conversation_id: &str,
                _text: &str,
            ) -> Result<(), ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
                Ok(())
            }

            fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
                Ok(Vec::new())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(RefreshingChat {
            account_id: AccountId("teams-org".into()),
            page_one_fetches: AtomicU32::new(0),
            offers_older_page: AtomicBool::new(true),
        }));
        hub.refresh_live_inbox();
        hub.load_more_conversations();
        hub.refresh_live_inbox();

        assert_eq!(visible_titles(&hub), Vec::<String>::new());
        assert_eq!(hub.load_more_conversations_label(), None);
    }

    #[test]
    fn hub_hides_load_more_when_a_personal_account_has_no_next_page() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(paged_chat(
            "teams-org",
            vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
        )));
        hub.attach_chat_provider(Box::new(paged_chat(
            "teams-personal",
            vec![vec![archive_summary(
                "teams-personal",
                ContextKind::Personal,
                "chat-family",
                "Family",
                ConversationKind::Group,
            )]],
        )));
        hub.set_context_filter(ContextFilter::Personal);
        hub.refresh_live_inbox();

        assert_eq!(visible_titles(&hub), vec!["Family".to_string()]);
        assert_eq!(hub.load_more_conversations_label(), None);
    }

    #[test]
    fn hub_refresh_shows_profile_batch_error_and_keeps_the_listed_direct() {
        struct ProfileErrorChat {
            account_id: AccountId,
            conversations: Vec<ConversationSummary>,
        }

        impl ChatProvider for ProfileErrorChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }
            fn session_health(&self) -> SessionHealth {
                SessionHealth::Connected
            }
            fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
                Ok(self.conversations.clone())
            }
            fn conversation_list_error(&self) -> Option<String> {
                Some("HTTP 500: profiles down (chatsvc)".into())
            }
            fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
                Ok(Vec::new())
            }
            fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
            fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
                Ok(())
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(ProfileErrorChat {
            account_id: AccountId("teams-org".into()),
            conversations: vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
        }));
        hub.refresh_live_inbox();

        assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
        assert_eq!(hub.chat_error(), Some("HTTP 500: profiles down (chatsvc)"));
    }

    #[test]
    fn hub_load_more_failure_keeps_listed_conversations_and_shows_the_error() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
            channels: Vec::new(),
            older_error: Some("Archivseite nicht geladen".into()),
            sync_older_pages: false,
            released: std::sync::atomic::AtomicU32::new(1),
        }));
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
        assert_eq!(hub.chat_error(), Some("Archivseite nicht geladen"));
    }

    #[test]
    fn hub_context_filter_hides_foreign_load_more_rows() {
        let mut hub = boot_work_and_personal_archive();
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(
            visible_titles(&hub),
            vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
        );
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(
            visible_titles(&hub),
            vec!["Family".to_string(), "Holiday".to_string()]
        );
    }

    #[test]
    fn hub_palette_searches_unified_events_not_load_more_conversations() {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-sprint".into(),
                ical_uid: None,
                title: "Sprint Planning".into(),
                start_epoch_secs: 100,
                end_epoch_secs: 200,
                source_accounts: vec![AccountId("teams-org".into())],
                meeting_links: vec![],
                ..UnifiedEvent::default()
            })
            .expect("upsert event");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(paged_chat(
            "teams-org",
            vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
        )));
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        let chats = hub.search_palette("Grace Hopper").expect("palette");
        assert!(chats.is_empty(), "palette must not list Conversations");
        let events = hub.search_palette("Sprint Planning").expect("palette");
        assert!(
            events.iter().any(|item| matches!(
                item,
                PaletteItem::Event { title, .. } if title == "Sprint Planning"
            )),
            "palette still finds UnifiedEvents"
        );
    }

    #[test]
    fn hub_load_more_keeps_a_meeting_chat_in_the_conversation_list() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(paged_chat(
            "teams-org",
            vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![
                    archive_summary(
                        "teams-org",
                        ContextKind::Work,
                        "19:grace@unq.gbl.spaces",
                        "Grace Hopper",
                        ConversationKind::Direct,
                    ),
                    archive_summary(
                        "teams-org",
                        ContextKind::Work,
                        "19:meet@unq.gbl.spaces",
                        "Sprint notes",
                        ConversationKind::MeetingChat,
                    ),
                ],
            ],
        )));
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        assert_eq!(
            visible_titles(&hub),
            vec![
                "Ada Lovelace".to_string(),
                "Grace Hopper".to_string(),
                "Sprint notes".to_string(),
            ]
        );
    }

    #[test]
    fn hub_load_more_keeps_channels_on_their_own_list() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        let mut provider = paged_chat(
            "teams-org",
            vec![
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )],
                vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                )],
            ],
        );
        provider.channels = vec![ChannelSummary {
            id: "19:general@thread.tacv2".into(),
            account_id: AccountId("teams-org".into()),
            title: "General".into(),
            unread_count: 0,
            latest_line: String::new(),
        }];
        hub.attach_chat_provider(Box::new(provider));
        hub.refresh_live_inbox();
        hub.load_more_conversations();

        assert_eq!(
            visible_titles(&hub),
            vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
        );
        assert_eq!(
            hub.visible_channels()
                .iter()
                .map(|channel| channel.title.as_str())
                .collect::<Vec<_>>(),
            vec!["General"]
        );
    }
}
