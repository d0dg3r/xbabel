//! Core domain model, provider capability contracts, and Smart-Join URL detection for xbabel.

pub mod autostart;
pub mod bare_links;
pub mod browser;
pub mod call_messages;
pub mod cdp;
pub mod cdp_pipe;
pub mod chat_action;
mod send_attempt;
pub use send_attempt::SendAttempt;
pub mod contracts;
pub mod diagnostics;
pub mod domain;
pub mod flatpak;
pub mod meeting_link;
pub mod news;
pub mod person_mail;
pub mod platform;
mod policy_mark;
pub use policy_mark::{PolicyMark, PolicyRule};
pub mod profile_lock;
pub mod secrets;
mod teams_link;
pub mod teams_message_link;
pub mod web_credentials;

pub use bare_links::bare_web_links;
pub use browser::{
    meeting_stage_partition, stage_partition_name, stage_profile_dir,
    stage_profile_dir_for_partition, stage_talk_partition_from_base_url,
};
pub use chat_action::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, MessageActionSupport,
    MessageReminder, ReminderChange, ResultWaker, VoiceClip,
};
pub use contracts::{
    AddressBookProvider, AddressBookWrite, ArchiveWalk, ArchiveWalkReach,
    CONVERSATION_ARCHIVE_PAGE_CAP, CalendarProvider, CallAudioTap, CallProvider, ChatProvider,
    EventCache, MailProvider, PersonMailCache, PresenceProvider, ProviderError, ProviderErrorKind,
    ProviderPhotoFetcher, ProviderPhotoKind, catch_action_panic,
};
pub use domain::{
    AccountId, AddressBookSourceConfig, AddressBookSourceKind, AudioDevice, CalendarSourceConfig,
    CalendarSourceKind, CallAudioSample, CallCockpitLayout, CallCommand, CallEndKind, CallEvent,
    CallHealth, CallHealthLimitation, CallHoldState, CallMediaSurface, CallParticipantMarks,
    CallParticipantState, CallProgress, CallReaction, CallRenegotiationKind, CallReport,
    CallScreenShare, CallStartMedia, CallState, CallTarget, CallTile, CameraDevice, ChannelSummary,
    ChatLine, CockpitSlot, CompanionWidget, ContextFilter, ContextKind, ConversationKind,
    ConversationSummary, DeviceChoice, DeviceLists, DirectoryPerson, DraftProposal,
    DraftProposalKind, HubCallDevice, HubCallDevices, HubLaunchSection, HubTextSize,
    IncomingCallOffer, InterfaceLanguage, Invitation, InvitationAttendee, InvitationMethod,
    InvitationScanMark, LatestContent, MailSourceConfig, MailSourceKind, MatrixAccountConfig,
    MeetingLink, MeetingPlatform, MeetingRefusal, MeetingTimer, MessageLink, MessagePart,
    MicSettings, NetworkLevel, NoiseSuppression, OwnVideoHealth, Participant, ParticipantOrigin,
    ParticipantTile, PluginAccountConfig, PresenceStatus, PresentedContent, ProviderKind,
    ReadReceipt, RsvpStatus, ScheduledMessage, SessionHealth, ShareKind, SharePicker, ShareSource,
    SipEndpointConfig, SipTransport, SlackAccountConfig, SplitMessage, TalkAccountConfig,
    Transcript, TranscriptConsent, TranscriptConsentAnswer, TranscriptConsentWay,
    TranscriptSegment, TranscriptSide, TurnedOffForMe, TypingHint, UnifiedEvent, VideoKey,
    VideoPicture, WidgetPlacement, split_message_code_blocks, split_message_fenced_blocks,
};
pub use meeting_link::{detect_meeting_platform, host_from_http_url, normalize_join_url};
pub use news::{NewsFeedConfig, NewsFeedState, NewsItem, normalize_news_feed_url};
pub use person_mail::{
    AddressBookEntry, MAIL_HISTORY_WINDOW_SECS, MailAttachmentMeta, MailMessage, Person, PersonId,
    PersonMailIndex, normalize_email, normalize_phone,
};
pub use platform::{
    HotkeyBinding, HotkeyId, Hotkeys, ManagedProcess, NOT_A_WEB_LINK, OsProcessSpawner,
    ProcessCommand, ProcessSpawner, RecordingHotkeys, RecordingProcessSpawner, RecordingTray,
    RecordingUrlOpener, Tray, TrayAction, TrayMenuRow, TrayPointer, TrayPointerDecision,
    TrayPresenceChoice, TrayShellRequest, TraySnapshot, TrayState, UrlOpener, XdgUrlOpener,
    is_web_link, tray_pointer_decision,
};
pub use profile_lock::ChromiumProfileLock;
pub use secrets::{InMemorySecretStore, SecretStore};
pub use teams_link::{MAX_TEAMS_LINK_BYTES, TeamsLink, is_msteams_link, teams_link};
pub use teams_message_link::{TeamsMessageLink, teams_message_link};

/// The `--password-store` a Hub-started Chromium uses (audit B12). Pinned, so a windowless
/// start never falls back to `basic` and keeps the Teams cookies under the same key as a
/// window: KWallet on KDE (by its session version), the Secret Service everywhere else.
pub fn chromium_password_store(desktop: Option<&str>, kde_version: Option<&str>) -> &'static str {
    let kde = desktop.is_some_and(|names| {
        names
            .split(':')
            .any(|name| name.eq_ignore_ascii_case("kde"))
    });
    match (kde, kde_version.map(str::trim)) {
        (true, Some("5")) => "kwallet5",
        (true, _) => "kwallet6",
        (false, _) => "gnome-libsecret",
    }
}

pub fn outlook_graph_secret_key(account_id: &AccountId) -> String {
    format!("outlook:graph:{}", account_id.0)
}
