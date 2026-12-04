//! Canonical domain types aligned with `GLOSSARY.md`.

use serde::{Deserialize, Serialize};

/// Unique identifier for a configured `Account` on a `Provider`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AccountId(pub String);

/// Context assigned to an `Account` or `CalendarSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContextKind {
    Work,
    Personal,
}

/// The Hub's single **InterfaceLanguage**: German or English.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InterfaceLanguage {
    German,
    English,
}

/// The single text size of the **Hub**. Title, body, and meta share the step.
/// A stored value that is neither step resolves to **Standard**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HubTextSize {
    #[default]
    Standard,
    Larger,
}

/// The rail section the Hub opens at launch.
/// A stored value outside the six rail sections resolves to **Today**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HubLaunchSection {
    #[default]
    Today,
    Calendar,
    Chats,
    Calls,
    Drafts,
    Settings,
}

impl<'de> Deserialize<'de> for HubLaunchSection {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "calendar" => Self::Calendar,
            "chats" => Self::Chats,
            "calls" => Self::Calls,
            "drafts" => Self::Drafts,
            "settings" => Self::Settings,
            _ => Self::Today,
        })
    }
}

impl<'de> Deserialize<'de> for HubTextSize {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "larger" => Self::Larger,
            _ => Self::Standard,
        })
    }
}

/// One saved role of the **HubCallDevices**: the system default, or one device.
/// A stored value that is neither form resolves to the system default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HubCallDevice {
    #[default]
    System,
    Device {
        key: String,
        name: String,
    },
}

#[derive(Deserialize)]
#[serde(untagged)]
enum HubCallDeviceWire {
    Text(String),
    Tagged { device: HubCallDeviceBody },
}

#[derive(Deserialize)]
struct HubCallDeviceBody {
    key: String,
    name: String,
}

impl<'de> Deserialize<'de> for HubCallDevice {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = match HubCallDeviceWire::deserialize(deserializer) {
            Ok(wire) => wire,
            Err(_) => return Ok(Self::System),
        };
        Ok(match wire {
            HubCallDeviceWire::Text(text) => {
                let _ = text;
                Self::System
            }
            HubCallDeviceWire::Tagged { device } => {
                if device.key.is_empty() || device.name.is_empty() {
                    Self::System
                } else {
                    Self::Device {
                        key: device.key,
                        name: device.name,
                    }
                }
            }
        })
    }
}

/// The **Hub**'s saved microphone, speaker, and camera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HubCallDevices {
    pub microphone: HubCallDevice,
    pub speaker: HubCallDevice,
    pub camera: HubCallDevice,
}

/// Active context filter in the Hub UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContextFilter {
    All,
    Work,
    Personal,
}

impl ContextFilter {
    /// Returns `true` when `context` is visible under this filter.
    pub fn matches(self, context: ContextKind) -> bool {
        match self {
            Self::All => true,
            Self::Work => context == ContextKind::Work,
            Self::Personal => context == ContextKind::Personal,
        }
    }
}

/// Supported communication and meeting providers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    TeamsOrg,
    TeamsPersonal,
    Jitsi,
    GoogleMeet,
    Sip,
    Zoom,
    Slack,
    Matrix,
    NextcloudTalk,
    BigBlueButton,
    /// Out-of-process JSON-RPC/IPC provider plugin.
    ExternalPlugin(String),
}

/// Supported calendar feed kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CalendarSourceKind {
    OutlookTeams,
    GoogleCalendar,
    CalDav,
    IcsFeed,
}

/// Supported address-book directory kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AddressBookSourceKind {
    GraphContacts,
    GooglePeople,
    CardDav,
}

/// Configured **AddressBookSource**. Credentials stay in `SecretStore`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddressBookSourceConfig {
    pub id: String,
    pub account_id: AccountId,
    pub kind: AddressBookSourceKind,
    pub context: ContextKind,
    pub name: String,
    pub enabled: bool,
    #[serde(default)]
    pub url: String,
    /// CardDAV Basic-Auth username (password stays in `SecretStore`).
    #[serde(default)]
    pub username: Option<String>,
}

/// Supported mailbox kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MailSourceKind {
    GraphMail,
    Gmail,
    Imap,
}

/// Configured **MailSource**. Credentials stay in `SecretStore`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailSourceConfig {
    pub id: String,
    pub account_id: AccountId,
    pub kind: MailSourceKind,
    pub context: ContextKind,
    pub name: String,
    pub enabled: bool,
    /// IMAP host or Graph/Gmail API base override for tests.
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub imap_port: Option<u16>,
}

/// SIP signalling transport for softphone v1 (ADR-0008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SipTransport {
    #[default]
    Udp,
    Tcp,
}

/// Configured SIP softphone endpoint. Password stays in `SecretStore`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SipEndpointConfig {
    pub id: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub name: String,
    pub enabled: bool,
    /// Registrar URI (`sip:host` or host).
    pub registrar: String,
    pub username: String,
    #[serde(default)]
    pub transport: SipTransport,
    #[serde(default)]
    pub stun_url: Option<String>,
}

/// Configured out-of-process chat plugin **Account** (ADR-0010).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginAccountConfig {
    pub id: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub name: String,
    pub enabled: bool,
    /// Executable path for the plugin process.
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
}

/// Configured Matrix chat **Account**. Access token stays in `SecretStore` (ADR-0009).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixAccountConfig {
    pub id: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub name: String,
    pub enabled: bool,
    pub homeserver_url: String,
    /// MXID (`@user:server`), non-secret.
    pub user_id: String,
    /// Device id required by `restore_session`, non-secret.
    pub device_id: String,
}

/// Configured Slack chat **Account**. User token stays in `SecretStore` (ADR-0011).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlackAccountConfig {
    pub id: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub name: String,
    pub enabled: bool,
    /// Slack team id (`T…`), non-secret.
    pub team_id: String,
    /// Slack team display name, non-secret.
    pub team_name: String,
    /// Authed user id (`U…`), non-secret.
    pub user_id: String,
}

/// Configured Nextcloud Talk chat **Account**. App-password stays in `SecretStore` (ADR-0012).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TalkAccountConfig {
    pub id: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub name: String,
    pub enabled: bool,
    /// Nextcloud base URL (scheme + host), non-secret.
    pub base_url: String,
    /// Nextcloud username for Basic Auth, non-secret.
    pub username: String,
}

/// Configured `CalendarSource`. Credentials stay in `SecretStore`, not in this struct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarSourceConfig {
    pub id: String,
    pub account_id: AccountId,
    pub kind: CalendarSourceKind,
    pub context: ContextKind,
    pub name: String,
    pub color_hex: String,
    pub enabled: bool,
    pub writable: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub username: Option<String>,
}

/// Detected video/voice platform for Smart-Join routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MeetingPlatform {
    Teams,
    Jitsi,
    GoogleMeet,
    Zoom,
    NextcloudTalk,
    BigBlueButton,
    Sip,
}

/// Normalized join target attached to a `UnifiedEvent`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MeetingLink {
    pub platform: MeetingPlatform,
    pub url: String,
}

/// Runtime authentication health of an `Account` `Session`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionHealth {
    Connected,
    NeedsSignIn,
    Offline,
}

/// User availability state reported by a `PresenceProvider`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresenceStatus {
    Available,
    Busy,
    InCall,
    Away,
    Offline,
}

/// Lifecycle state of a native `Call`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    RingingIncoming,
    Dialing,
    Connected,
    Ended,
}

/// Media configuration when placing or answering a `Call`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallStartMedia {
    Audio,
    Video,
}

/// Outgoing `Call` dialing progress before media connects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallProgress {
    Calling,
    Ringing,
}

/// Normalized termination reason for an incoming ring or active `Call`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallEndKind {
    Normal,
    Cancelled,
    Declined,
    NoAnswer,
    Unavailable,
    AnsweredElsewhere,
    Forwarded,
    MediaError,
    RoomClosed,
    Removed,
    Other,
}

/// Kind of mid-call media renegotiation or escalation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallRenegotiationKind {
    Camera,
    ScreenShare,
    MediaPathEscalation,
}

/// Target for placing an outgoing `Call` or joining a Teams meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallTarget {
    People {
        conversation_id: String,
        callees: Vec<Participant>,
    },
    Meeting {
        url: String,
        conversation_id: Option<String>,
        tenant_id: Option<String>,
        organizer_id: Option<String>,
        meeting_data_json: Option<String>,
    },
}

/// Metadata carried on an incoming `Call` offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingCallOffer {
    pub ring_id: u64,
    pub caller: Participant,
    pub conversation_id: Option<String>,
    pub video: bool,
    pub is_group: bool,
    pub subject: Option<String>,
}

/// Device choice for audio/video hardware (`SystemDefault` or a provider-specific device key).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DeviceChoice {
    #[default]
    SystemDefault,
    Device(String),
}

/// Noise suppression level for outgoing **Call** microphone audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoiseSuppression {
    /// DeepFilterNet3 ML noise suppression with automatic WebRTC-NS fallback.
    #[default]
    Auto,
    /// Built-in WebRTC noise suppression.
    Low,
    /// Noise suppression off (raw / music mode).
    Off,
}

impl<'de> Deserialize<'de> for NoiseSuppression {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = match String::deserialize(deserializer) {
            Ok(raw) => raw,
            Err(_) => return Ok(Self::Auto),
        };
        Ok(match raw.as_str() {
            "low" => Self::Low,
            "off" => Self::Off,
            _ => Self::Auto,
        })
    }
}

/// Framework-free microphone processing settings for a **Call**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MicSettings {
    pub noise_suppression: NoiseSuppression,
    pub music_mode: bool,
}

/// Framework-free audio input (microphone) or output (speaker) device descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    pub index: u16,
    pub key: String,
    pub name: String,
}

/// Discovered audio input and output devices for a **Call**.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceLists {
    pub inputs: Vec<AudioDevice>,
    pub outputs: Vec<AudioDevice>,
}

/// Network quality level reported for an active **Call**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum NetworkLevel {
    #[default]
    Good,
    Poor,
    Bad,
}

/// Resource bottleneck limiting active **Call** media quality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CallHealthLimitation {
    #[default]
    None,
    Cpu,
    Bandwidth,
}

/// Live network and media telemetry for an active **Call**.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CallHealth {
    pub level: NetworkLevel,
    pub round_trip_ms: u32,
    /// Packet loss in tenths of a percent (e.g. `15` means `1.5%`).
    pub packet_loss_tenths_percent: u16,
    pub jitter_ms: u32,
    pub cpu_limited: bool,
    pub limitation: CallHealthLimitation,
}

/// Framework-free camera device descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraDevice {
    pub key: String,
    pub name: String,
}

/// Identifies an individual video stream in a `Call` (separating own/participant camera vs `Screen`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VideoKey {
    Participant(String),
    Screen,
    LocalCamera,
    LocalScreen,
}

/// Where screen-share source selection comes from (`Portal` on Wayland/macOS, `List` on X11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharePicker {
    List,
    Portal,
}

/// Kind of desktop share target (`Screen` or `Window`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareKind {
    Screen,
    Window,
}

/// Enumerated screen or window source for `SharePicker::List` (X11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareSource {
    pub id: u64,
    pub kind: ShareKind,
    pub title: String,
}

/// Framework-free raw BGRA video frame (tightly packed, 4 bytes per pixel).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoPicture {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// Framework-free command sent to a `CallProvider` or async calling runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallCommand {
    Dial {
        target: CallTarget,
        media: CallStartMedia,
    },
    Answer {
        ring_id: u64,
        media: CallStartMedia,
    },
    Decline {
        ring_id: u64,
    },
    SetMuted(bool),
    ToggleMute,
    SetMicSettings(MicSettings),
    SelectInput(DeviceChoice),
    SelectOutput(DeviceChoice),
    RefreshDevices,
    SetCamera(bool),
    ListCameras,
    SelectCamera(DeviceChoice),
    RefreshShareSources,
    StartPortalShare(ShareKind),
    StartShare(ShareSource),
    StopShare,
    SetShareSound(bool),
    Hangup,
    EndMeeting,
}

/// Framework-free event emitted by a `CallProvider` or async calling runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallEvent {
    State(CallState),
    Progress(CallProgress),
    IncomingRing(IncomingCallOffer),
    RingEnded {
        ring_id: u64,
        kind: CallEndKind,
        answered_by: Option<String>,
    },
    Muted(bool),
    MicSettings(MicSettings),
    Devices(DeviceLists),
    SelectedAudioDevices {
        input: DeviceChoice,
        output: DeviceChoice,
    },
    Health(CallHealth),
    Camera(bool),
    Cameras(Vec<CameraDevice>),
    SharePicker(SharePicker),
    ShareSources(Vec<ShareSource>),
    LocalShare(Option<String>),
    ScreenShare(Option<String>),
    VideoReady(Vec<(VideoKey, VideoPicture)>),
    VideoStopped(VideoKey),
    Renegotiating {
        kind: CallRenegotiationKind,
        active: bool,
    },
    Media(CallMediaSurface),
    Notice(String),
    Failed(String),
}

/// One participant tile on the Hub **Call** surface (no raw video frames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallTile {
    pub participant: Participant,
}

/// Shared screen shown on the Hub **Call** surface (no raw frames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallScreenShare {
    pub participant: Participant,
}

/// Observable **Call** media the Hub paints without real media hardware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallMediaSurface {
    pub tiles: Vec<CallTile>,
    pub shared_screen: Option<CallScreenShare>,
}

/// Kind of chat the Hub is willing to store. Channels and meeting chats are rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConversationKind {
    Direct,
    Group,
    Bot,
    Channel,
    MeetingChat,
}

impl ConversationKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Group => "group",
            Self::Bot => "bot",
            Self::Channel => "channel",
            Self::MeetingChat => "meeting_chat",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "direct" => Some(Self::Direct),
            "group" => Some(Self::Group),
            "bot" => Some(Self::Bot),
            "channel" => Some(Self::Channel),
            "meeting_chat" => Some(Self::MeetingChat),
            _ => None,
        }
    }

    pub fn is_stored(self) -> bool {
        matches!(self, Self::Direct | Self::Group | Self::Bot)
    }
}

/// Lightweight summary of a `Conversation` for list rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationSummary {
    pub id: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub kind: ConversationKind,
    pub title: String,
    pub unread_count: u32,
    pub latest_line: String,
    pub presence: Option<PresenceStatus>,
    /// Email of the other **Participant** on a Direct, when known.
    /// Groups and unresolved Directs leave this empty.
    pub direct_participant_email: Option<String>,
}

/// Lightweight summary of a Teams Org **Channel** for the separate channel list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelSummary {
    pub id: String,
    pub account_id: AccountId,
    pub title: String,
    pub unread_count: u32,
    pub latest_line: String,
}

/// A person appearing in a **Conversation**, **Channel**, **Call**, or **MeetingStage**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participant {
    pub id: String,
    pub display_name: String,
    pub email: Option<String>,
}

/// Live directory hit from one **Account**'s people search. Not an **AddressBookSource** entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryPerson {
    pub id: String,
    pub account_id: AccountId,
    pub display_name: String,
    pub email: Option<String>,
}

/// A file, Adaptive Card, reaction, or GIF hanging on a message in a
/// **Conversation** or **Channel**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessagePart {
    File {
        name: String,
        url: String,
    },
    AdaptiveCard {
        card_id: String,
        content_json: String,
    },
    Reaction {
        key: String,
        user_id: Option<String>,
    },
    Gif {
        url: String,
        title: String,
    },
}

/// One line on the latest page of a `Conversation` or **Channel**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatLine {
    pub id: String,
    pub body: String,
    pub parts: Vec<MessagePart>,
    /// True when Teams recorded an edit (`edittime`).
    pub edited: bool,
    /// True when the message is soft-deleted (`deletetime`).
    pub deleted: bool,
    /// True when the signed-in user wrote the message.
    pub from_self: bool,
}

impl ChatLine {
    /// Plain-text line with no message parts, written by someone else.
    pub fn plain(id: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            body: body.into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
        }
    }

    /// Marks whether the signed-in user wrote this line.
    pub fn with_from_self(mut self, from_self: bool) -> Self {
        self.from_self = from_self;
        self
    }
}

/// Someone is writing on an open **Conversation** or **Channel**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypingHint {
    /// **Conversation** or **Channel** id the typing signal belongs to.
    pub conversation_or_channel_id: String,
    pub participant_id: String,
    pub display_name: String,
}

/// A participant has read a message on a **Conversation** or **Channel**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadReceipt {
    /// **Conversation** or **Channel** id the receipt belongs to.
    pub conversation_or_channel_id: String,
    pub message_id: String,
    pub reader_id: String,
}

/// A timed send belonging to a **Conversation** or **Channel**; Teams holds the clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledMessage {
    pub id: String,
    pub account_id: AccountId,
    /// **Conversation** or **Channel** id the message will send into.
    pub conversation_or_channel_id: String,
    pub body: String,
    pub send_at_epoch_secs: i64,
}

/// Attendance response status for an invited `UnifiedEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RsvpStatus {
    NeedsAction,
    Accepted,
    Tentative,
    Declined,
}

/// Deduplicated calendar entry merged across one or more `CalendarSource`s.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UnifiedEvent {
    pub id: String,
    pub ical_uid: Option<String>,
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    #[serde(default)]
    pub all_day_date: Option<String>,
    #[serde(default)]
    pub all_day_end_date: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    pub source_accounts: Vec<AccountId>,
    #[serde(default)]
    pub source_ids: Vec<String>,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub rsvp_status: Option<RsvpStatus>,
    #[serde(default)]
    pub remote_href: Option<String>,
    #[serde(default)]
    pub etag: Option<String>,
    pub meeting_links: Vec<MeetingLink>,
}

/// Kind of Babelfish **DraftProposal** (chat reply or calendar create/update).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DraftProposalKind {
    ChatReply,
    CalendarCreate,
    CalendarUpdate,
}

/// Agent-generated reply or scheduling draft requiring explicit human approval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftProposal {
    pub id: String,
    pub kind: DraftProposalKind,
    pub context_id: ContextKind,
    pub account_id: AccountId,
    pub conversation_id: Option<String>,
    pub body: String,
    pub event_id: Option<String>,
    pub title: Option<String>,
    pub start_epoch_secs: Option<i64>,
    pub end_epoch_secs: Option<i64>,
    pub description: Option<String>,
    pub location: Option<String>,
}

/// Companion widget mounted inside the active **Call** Variant-B cockpit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CompanionWidget {
    Chat,
    Mails,
    Kalender,
}

/// Dockable slot of the Variant-B **Call** widget cockpit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CockpitSlot {
    Bottom,
    RightTop,
    RightBottom,
}

/// Persisted placement and open state for one **Call** cockpit widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetPlacement {
    pub slot: CockpitSlot,
    pub open: bool,
}

/// Persisted 3-slot Variant-B cockpit configuration for the active **Call** surface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CallCockpitLayout {
    pub chat: WidgetPlacement,
    pub mails: WidgetPlacement,
    pub kalender: WidgetPlacement,
}

impl Default for CallCockpitLayout {
    fn default() -> Self {
        Self {
            chat: WidgetPlacement {
                slot: CockpitSlot::Bottom,
                open: true,
            },
            mails: WidgetPlacement {
                slot: CockpitSlot::RightTop,
                open: true,
            },
            kalender: WidgetPlacement {
                slot: CockpitSlot::RightBottom,
                open: true,
            },
        }
    }
}

impl CallCockpitLayout {
    pub fn placement(&self, widget: CompanionWidget) -> WidgetPlacement {
        match widget {
            CompanionWidget::Chat => self.chat,
            CompanionWidget::Mails => self.mails,
            CompanionWidget::Kalender => self.kalender,
        }
    }

    pub fn placement_mut(&mut self, widget: CompanionWidget) -> &mut WidgetPlacement {
        match widget {
            CompanionWidget::Chat => &mut self.chat,
            CompanionWidget::Mails => &mut self.mails,
            CompanionWidget::Kalender => &mut self.kalender,
        }
    }

    /// Move `widget` into `target_slot`, swapping slots with any existing occupant, and ensure it is open.
    pub fn move_widget(&mut self, widget: CompanionWidget, target_slot: CockpitSlot) {
        let old_slot = self.placement(widget).slot;
        if old_slot != target_slot {
            for other in [
                CompanionWidget::Chat,
                CompanionWidget::Mails,
                CompanionWidget::Kalender,
            ] {
                if other != widget && self.placement(other).slot == target_slot {
                    self.placement_mut(other).slot = old_slot;
                }
            }
            self.placement_mut(widget).slot = target_slot;
        }
        self.placement_mut(widget).open = true;
    }

    /// Ensure the three widgets occupy distinct slots (repairing any hand-edited duplicate slots).
    pub fn normalize(&mut self) {
        let mut used = [false; 3];
        let slot_idx = |slot: CockpitSlot| match slot {
            CockpitSlot::Bottom => 0,
            CockpitSlot::RightTop => 1,
            CockpitSlot::RightBottom => 2,
        };
        let all_slots = [
            CockpitSlot::Bottom,
            CockpitSlot::RightTop,
            CockpitSlot::RightBottom,
        ];
        for widget in [
            CompanionWidget::Chat,
            CompanionWidget::Mails,
            CompanionWidget::Kalender,
        ] {
            let idx = slot_idx(self.placement(widget).slot);
            if !used[idx] {
                used[idx] = true;
            } else if let Some(free_idx) = used.iter().position(|&taken| !taken) {
                used[free_idx] = true;
                self.placement_mut(widget).slot = all_slots[free_idx];
            }
        }
    }
}
