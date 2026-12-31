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
/// A stored value outside the rail sections resolves to **Today**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HubLaunchSection {
    #[default]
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

impl<'de> Deserialize<'de> for HubLaunchSection {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(match raw.as_str() {
            "calendar" => Self::Calendar,
            "chats" => Self::Chats,
            "groups" => Self::Groups,
            "channels" => Self::Channels,
            "personen" => Self::Personen,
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
    /// The **InvitationCalendar**: id of the **CalendarSource** this IMAP mailbox writes its
    /// **Invitation**s into. `None`: the **Hub** ignores this mailbox's **Invitation**s.
    #[serde(default)]
    pub invitation_calendar_id: Option<String>,
    /// How far the **Invitation** scan read the INBOX for this **InvitationCalendar**. `None`:
    /// the next scan searches the last 30 days.
    #[serde(default)]
    pub invitation_scan: Option<InvitationScanMark>,
    /// The SMTP server for the replies to this mailbox's **Invitation**s, when it is not the
    /// IMAP host (`url`). Port 587 with STARTTLS either way.
    #[serde(default)]
    pub smtp_host: Option<String>,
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

/// Who spoke one line of a **Transcript**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptSide {
    /// The user's microphone: «Ich».
    Own,
    /// The other side of the **Call**.
    Remote,
}

/// One timed line of a **Transcript**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptSegment {
    /// Time from the start of capture, in milliseconds.
    pub offset_ms: u64,
    pub side: TranscriptSide,
    /// A remote line: the **Participant** the **Provider** reported as dominant speaker at the
    /// line's start. `None` for «Ich», or when the **Provider** reports none («Gegenseite»).
    pub speaker: Option<String>,
    pub text: String,
}

/// One remote **Participant**'s answer to the request to transcribe a **Call**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptConsentAnswer {
    Waiting,
    Agreed,
    /// Refused, or withdrew an earlier yes.
    Refused,
}

/// How a **TranscriptConsent** answer was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptConsentWay {
    /// A reply in the **Conversation** or **MeetingChat** of the **Call**.
    Reply,
    /// A reaction on the request message.
    Reaction,
    /// The user marked it by hand after asking aloud: «mündlich».
    Spoken,
}

/// **TranscriptConsent**: one remote **Participant**'s answer, kept with the **Transcript**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptConsent {
    pub participant_id: String,
    pub display_name: String,
    pub answer: TranscriptConsentAnswer,
    /// `None` while waiting.
    pub way: Option<TranscriptConsentWay>,
    /// When the answer came, seconds since the epoch, when known.
    pub answered_epoch_secs: Option<i64>,
}

/// The text of one native **Call**, written on this computer after it ended. No audio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    /// Store id; `0` before the store saved it.
    pub id: i64,
    pub account_id: AccountId,
    /// The **Conversation** of the **Call**.
    pub conversation_id: String,
    pub call_started_epoch_secs: Option<i64>,
    pub segments: Vec<TranscriptSegment>,
    /// Who agreed to *Whole call*, when and how. Empty for *Own voice*.
    pub consents: Vec<TranscriptConsent>,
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
        message_id: Option<String>,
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
    /// The picture this computer sends. `None` while it sends no video.
    pub own_video: Option<OwnVideoHealth>,
}

/// Size, frame rate and bit rate of the video this computer sends in the **Call**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnVideoHealth {
    pub width: u32,
    pub height: u32,
    pub frames_per_second: u32,
    pub kilobits_per_second: u32,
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
    /// How loud the others are, in percent; 0 mutes the speaker. Every **Call** starts at 100.
    SetSpeakerVolume(u8),
    /// `true`: the room has its own microphone and speaker. This computer stays muted and plays
    /// nothing until `false`; then it plays again and stays muted.
    SetRoomSound(bool),
    /// How wide everybody in the **Call** is drawn, so each picture comes in that size.
    SetTileWidths(Vec<ParticipantTile>),
    /// Start the **MeetingTimer** for everybody in the meeting, for this many milliseconds.
    StartMeetingTimer(u64),
    CancelMeetingTimer,
    /// Put the **Call** on **Hold** aside, so this **Account** can have a second one.
    KeepHeldCall,
    /// The **Call** kept aside is the only one again.
    TakeBackHeldCall,
    /// Take the person of the **Call** kept aside into the live one.
    MergeHeldCall {
        held: Participant,
        /// The other person of a live 1:1 **Call**. The three get a group chat.
        live: Option<Participant>,
    },
    RefreshDevices,
    SetCamera(bool),
    ListCameras,
    SelectCamera(DeviceChoice),
    RefreshShareSources,
    StartPortalShare(ShareKind),
    StartShare(ShareSource),
    StopShare,
    SetShareSound(bool),
    /// Let one **Participant** in from the meeting lobby.
    Admit {
        participant_id: String,
    },
    /// Let every **Participant** in the meeting lobby in.
    AdmitAll,
    /// Put a connected Teams Org 1:1 **Call** on **Hold** (`true`) or resume it (`false`).
    Hold(bool),
    /// Give **RecordingConsent** for the Teams cloud recording of the live meeting.
    RecordingConsent,
    Hangup,
    EndMeeting,
}

/// Why a meeting could not be joined natively as a **Call** (a Jitsi refusal from the wire).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeetingRefusal {
    /// The room has a password.
    PasswordRequired,
    /// The room has a lobby; a moderator must let the user in.
    Lobby,
    /// The room is not created yet; a signed-in host must open it first.
    WaitingForHost,
    /// The server rejects this client; carries the missing hard features.
    ClientRefused(Vec<String>),
    /// The deployment admits signed-in users only.
    SignInRequired,
    /// The server redirects to a visitor node, which the native path does not follow.
    Unsupported,
    /// A **Participant** encrypts end to end; native media would only play noise.
    E2ee,
    /// Not Jitsi, a transport failure, or the session ended before media.
    Unavailable,
}

/// **Hold** of a connected Teams Org 1:1 **Call**: neither side, this **Account**, or the other side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallHoldState {
    Active,
    Local,
    Remote,
}

/// Latest audio sample fields of a live Teams Org **Call**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallAudioSample {
    pub codec: String,
    pub bytes: u64,
    pub loss: u64,
    pub concealed_samples: u64,
    /// Engine time the counters were read at, in milliseconds.
    pub collected_ms: u64,
}

/// Audio summary of one Teams Org **Call** after it ends. Session-only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallReport {
    pub codec: String,
    pub bitrate_bps: u32,
    pub loss: u64,
    pub dropouts: u64,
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
    /// How a placed or connected **Call** ended. The **Provider** sends it right before
    /// `State(CallState::Ended)`; the **Hub** picks the busy tone or end tone from it (ADR-0035).
    EndKind(CallEndKind),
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
    /// The whiteboard or file somebody presents (`None`: nobody does any more).
    PresentedContent(Option<PresentedContent>),
    VideoReady(Vec<(VideoKey, VideoPicture)>),
    VideoStopped(VideoKey),
    Renegotiating {
        kind: CallRenegotiationKind,
        active: bool,
    },
    Media(CallMediaSurface),
    /// The **Participant**s waiting in the meeting lobby of the live **Call** (empty: nobody waits).
    Lobby(Vec<Participant>),
    /// This **Account** is waiting in the meeting **Lobby** (`true`) or has been admitted (`false`).
    LobbyWait(bool),
    /// Engine **Hold** state of the live Teams Org 1:1 **Call**.
    Hold(CallHoldState),
    /// The **MeetingTimer** of the live **Call** (`None`: there is none any more).
    MeetingTimer(Option<MeetingTimer>),
    /// This **Account** may start and cancel the **MeetingTimer** (`true`) or not (`false`).
    MayRunMeetingTimer(bool),
    /// What the organizer of the live meeting turned off for this **Account** now.
    TurnedOffForMe(TurnedOffForMe),
    /// Somebody else is in the live meeting (`true`), or this **Account** is alone in it (`false`).
    /// Never said about a 1:1 or a group **Call**.
    OthersInMeeting(bool),
    /// Where these people of the **Call** or its **Lobby** come from, by **Participant** id. It adds
    /// to what was said before; about everybody else the **Provider** knows nothing.
    ParticipantOrigins(Vec<(String, ParticipantOrigin)>),
    /// The **Provider** did `KeepHeldCall` or `TakeBackHeldCall`: what follows is about the
    /// other **Call**.
    HeldCallMoved,
    /// The **Call** kept aside with `CallCommand::KeepHeldCall` ended.
    HeldCallEnded,
    /// The person of the **Call** kept aside is in the live one now, with this group chat if
    /// Teams needed a new one.
    HeldCallMerged {
        conversation_id: Option<String>,
    },
    /// Teams did not merge the two **Call**s. Both go on.
    MergeFailed,
    /// The live Teams Org meeting requires **RecordingConsent** (`true`) or no longer does (`false`).
    RecordingConsentRequired(bool),
    /// The Teams cloud recording of the live **Call** is running (`true`) or stopped (`false`).
    RecordingRunning(bool),
    /// Someone started the cloud recording or transcription, or it already ran when we joined.
    /// `by` is the id of that **Participant**, if the **Provider** knows it.
    CaptureStarted {
        recording: bool,
        transcription: bool,
        by: Option<String>,
    },
    /// Latest audio sample of the live Teams Org **Call**.
    AudioSample(CallAudioSample),
    Notice(String),
    Failed(String),
    /// The meeting cannot be joined natively; the **Call** ends with this reason.
    Refused(MeetingRefusal),
    /// Mute and camera per **Participant**, and the dominant speaker, of the live **Call**.
    ParticipantMarks(CallParticipantMarks),
    /// One message in the meeting's own chat, the **MeetingChat** of the live **Call**.
    MeetingChat(ChatLine),
    /// Reactions one **Participant** of the live **Call** sent. The **Hub** shows them, never sends.
    Reactions {
        participant_id: String,
        reactions: Vec<CallReaction>,
    },
}

/// A reaction a **Participant** sends in a meeting (the jitsi-meet set and the raised hand).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallReaction {
    Like,
    Love,
    Clap,
    Laugh,
    Surprised,
    Boo,
    Silence,
    RaisedHand,
}

/// One participant tile on the Hub **Call** surface (no raw video frames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallTile {
    pub participant: Participant,
}

/// Where a **Participant** comes from, seen from this **Account**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipantOrigin {
    OwnOrganization,
    /// Has an **Account** of another organization, or a private one.
    External,
    /// Has a guest account in the own organization.
    Guest,
    /// Joined without an **Account**: the name is whatever the person typed.
    Unverified,
}

/// The devices of this **Account** the organizer of a meeting turned off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TurnedOffForMe {
    pub microphone: bool,
    pub camera: bool,
}

/// The countdown everybody in a meeting sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeetingTimer {
    /// `false` while somebody paused it.
    pub running: bool,
    pub total_ms: u64,
    /// Time left at `as_of_ms`; negative once it ran over.
    pub left_ms: i64,
    /// Unix time in milliseconds.
    pub as_of_ms: i64,
}

impl MeetingTimer {
    /// Time left at `now_ms`. A paused timer stands still.
    pub fn left_at(&self, now_ms: i64) -> i64 {
        let passed = if self.running {
            now_ms.saturating_sub(self.as_of_ms).max(0)
        } else {
            0
        };
        self.left_ms.saturating_sub(passed)
    }
}

/// How wide the picture of one **Participant** is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipantTile {
    pub participant_id: String,
    /// In device pixels.
    pub width: u32,
}

/// A whiteboard or file somebody presents in the live **Call**. It is no video stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentedContent {
    /// Id of the **Participant** who presents it, if the **Provider** knows it.
    pub presenter: Option<String>,
    /// Name of the file; the **Hub** has its own word for a whiteboard.
    pub title: String,
    pub whiteboard: bool,
}

/// Shared screen shown on the Hub **Call** surface (no raw frames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallScreenShare {
    pub participant: Participant,
}

/// Mute and camera state of one **Participant** in the live **Call**, as its **Provider** knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallParticipantState {
    pub participant_id: String,
    pub muted: bool,
    pub camera: bool,
}

/// The **Participant** markers of the live **Call**. Any **Provider** may fill them; a **Call**
/// whose **Provider** reports none shows no dominant speaker and no mute or camera state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CallParticipantMarks {
    pub states: Vec<CallParticipantState>,
    /// The **Participant** id of the dominant speaker.
    pub dominant_speaker: Option<String>,
}

/// Observable **Call** media the Hub paints without real media hardware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallMediaSurface {
    pub tiles: Vec<CallTile>,
    pub shared_screen: Option<CallScreenShare>,
}

/// Kind of chat the Hub is willing to store. Channels are rejected.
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
        matches!(
            self,
            Self::Direct | Self::Group | Self::Bot | Self::MeetingChat
        )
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
    /// True when the signed-in user sent the latest line.
    pub latest_from_self: bool,
    pub presence: Option<PresenceStatus>,
    /// Email of the other **Participant** on a Direct, when known.
    /// Groups and unresolved Directs leave this empty.
    pub direct_participant_email: Option<String>,
    /// Object id of the other **Participant** on a Direct, when known.
    /// Presence updates use this id, not the email.
    pub direct_participant_id: Option<String>,
}

/// The kind of a latest message that has no words to show. A list row keeps one text, so a
/// **Provider** writes a marker there and the Hub shows it as a word of its language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatestContent {
    Picture,
    File,
    Voice,
    Deleted,
}

impl LatestContent {
    /// What a message is that has these parts and no words; a picture goes before a file.
    pub fn of_parts(parts: &[MessagePart]) -> Option<Self> {
        let any = |wanted: fn(&MessagePart) -> bool| parts.iter().any(wanted);
        if any(|part| matches!(part, MessagePart::Image { .. } | MessagePart::Gif { .. })) {
            Some(Self::Picture)
        } else if any(|part| matches!(part, MessagePart::File { .. })) {
            Some(Self::File)
        } else if any(|part| matches!(part, MessagePart::Voice { .. })) {
            Some(Self::Voice)
        } else {
            None
        }
    }

    /// The latest line that stands for this kind. It starts with a character no message can
    /// hold, so nothing a person types reads as a marker.
    pub const fn latest_line(self) -> &'static str {
        match self {
            Self::Picture => "\u{FDD2}picture",
            Self::File => "\u{FDD2}file",
            Self::Voice => "\u{FDD2}voice",
            Self::Deleted => "\u{FDD2}deleted",
        }
    }

    /// A latest line in English words, for readers outside the Hub's own surface.
    pub fn in_words(latest_line: &str) -> &str {
        match Self::of_latest_line(latest_line) {
            None => latest_line,
            Some(Self::Picture) => "Image",
            Some(Self::File) => "File",
            Some(Self::Voice) => "Voice message",
            Some(Self::Deleted) => "Deleted message",
        }
    }

    /// The kind a latest line stands for; `None` for the words of a message.
    pub fn of_latest_line(line: &str) -> Option<Self> {
        [Self::Picture, Self::File, Self::Voice, Self::Deleted]
            .into_iter()
            .find(|kind| kind.latest_line() == line)
    }
}

/// Lightweight summary of a Teams Org **Channel** for the separate channel list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelSummary {
    pub id: String,
    pub account_id: AccountId,
    pub title: String,
    pub unread_count: u32,
    pub latest_line: String,
    /// Optional backing Microsoft 365 Team/Group GUID for Team logo lookup (`groups/{team_id}/photo/$value`).
    #[serde(default)]
    pub team_id: Option<String>,
    /// Optional local file path or URL for the team/channel logo image.
    #[serde(default)]
    pub image: Option<String>,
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

/// A file, Adaptive Card, reaction, GIF, or **CodeBlock** on a message in a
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
    Image {
        url: String,
        alt: String,
    },
    CodeBlock {
        source: String,
        language: Option<String>,
    },
    /// The recording of a voice message. `seconds` is what the sender's app wrote, 0 when it
    /// wrote nothing.
    Voice {
        url: String,
        seconds: u32,
    },
    /// A rule blocked the message or warns about it. When it is blocked for the reader, the
    /// **Provider** gives nothing else of the message.
    Policy(crate::PolicyMark),
}

/// Message text plus the **CodeBlock**s lifted out of it, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitMessage {
    pub text: String,
    pub code_blocks: Vec<MessagePart>,
}

/// Lift fenced blocks and Teams `<pre>` or `<code>` regions out of a message body.
/// Surrounding words stay the text.
pub fn split_message_code_blocks(body: &str) -> SplitMessage {
    split_code_blocks(body, CodeSyntax::FencesAndHtml)
}

/// Lift fenced blocks only, for a **Provider** whose text is not HTML. Tags are words, and a
/// block keeps its source as written, so the **Provider** decodes it once.
pub fn split_message_fenced_blocks(body: &str) -> SplitMessage {
    split_code_blocks(body, CodeSyntax::Fences)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CodeSyntax {
    Fences,
    FencesAndHtml,
}

/// The first match at or behind a position that only moves forward. A match still ahead, or
/// the answer that none follows, is kept: the rest of the message is not searched again.
#[derive(Default)]
struct Ahead(Option<Option<usize>>);

impl Ahead {
    fn at_or_behind(
        &mut self,
        from: usize,
        find: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<usize> {
        match self.0 {
            Some(None) => None,
            Some(Some(found)) if found >= from => Some(found),
            _ => *self.0.insert(find(from)),
        }
    }
}

/// The marks of one message body, each searched once from front to back.
struct CodeMarks<'a> {
    body: &'a str,
    /// Tags count in any case. Lowering ASCII letters moves no position.
    lower: String,
    syntax: CodeSyntax,
    fence: Ahead,
    inner_fence: Ahead,
    line_end: Ahead,
    closing_fence: Ahead,
    pre: Ahead,
    code: Ahead,
    tag_end: Ahead,
    pre_close: Ahead,
    code_close: Ahead,
}

impl<'a> CodeMarks<'a> {
    fn new(body: &'a str, syntax: CodeSyntax) -> Self {
        Self {
            body,
            lower: match syntax {
                CodeSyntax::FencesAndHtml => body.to_ascii_lowercase(),
                CodeSyntax::Fences => String::new(),
            },
            syntax,
            fence: Ahead::default(),
            inner_fence: Ahead::default(),
            line_end: Ahead::default(),
            closing_fence: Ahead::default(),
            pre: Ahead::default(),
            code: Ahead::default(),
            tag_end: Ahead::default(),
            pre_close: Ahead::default(),
            code_close: Ahead::default(),
        }
    }

    /// The next fence or code tag at or behind `from`.
    fn next(&mut self, from: usize) -> Option<usize> {
        let body = self.body;
        let fence = self
            .fence
            .at_or_behind(from, |from| find_from(body, from, "```"));
        // Without HTML there is no lowered copy, so no tag is found.
        let lower = self.lower.as_str();
        let pre = self
            .pre
            .at_or_behind(from, |from| find_lower_tag(lower, from, "pre"));
        let code = self
            .code
            .at_or_behind(from, |from| find_lower_tag(lower, from, "code"));
        [fence, pre, code].into_iter().flatten().min()
    }

    /// The block whose fence stands at `at`, and where the words behind it start.
    fn take_fenced(&mut self, at: usize) -> Option<(usize, MessagePart)> {
        let body = self.body;
        let start = at + "```".len();
        let line_end = self
            .line_end
            .at_or_behind(start, |from| find_from(body, from, "\n"));
        let next_fence = self
            .inner_fence
            .at_or_behind(start, |from| find_from(body, from, "```"));
        if let Some(close) = next_fence
            && line_end.is_none_or(|end| close < end)
        {
            let inner = body[start..close].trim();
            if inner.is_empty() {
                return None;
            }
            let (language, source) = split_inline_fence_language(inner);
            return Some((
                close + "```".len(),
                MessagePart::CodeBlock {
                    source: match self.syntax {
                        CodeSyntax::FencesAndHtml => decode_html(source),
                        CodeSyntax::Fences => source.to_string(),
                    },
                    language,
                },
            ));
        }
        let info_end = line_end?;
        let info = body[start..info_end].trim();
        // Without HTML around it, a person typed the first line: only a single word names a language.
        let info_is_code = self.syntax == CodeSyntax::Fences && !info.chars().all(is_language_char);
        if !info_is_code && info.contains('`') {
            return None;
        }
        let language = info
            .split_whitespace()
            .next()
            .filter(|token| !token.is_empty() && !info_is_code)
            .map(str::to_string);
        let close = self
            .closing_fence
            .at_or_behind(info_end + 1, |from| find_closing_fence(body, from))?;
        let source_start = if info_is_code { start } else { info_end + 1 };
        let source = body[source_start..close]
            .trim_end_matches(['\r', '\n'])
            .to_string();
        // Only blanks stand behind a closing fence; they go with its line.
        let tail = &body[close..];
        let end = close + tail.find('\n').map_or(tail.len(), |index| index + 1);
        Some((end, MessagePart::CodeBlock { source, language }))
    }

    /// The block whose tag stands at `at`, and where the words behind it start.
    fn take_html(&mut self, at: usize) -> Option<(usize, MessagePart)> {
        let body = self.body;
        let lower = self.lower.as_str();
        let is_pre = lower[at..].starts_with("<pre");
        let open_end = self
            .tag_end
            .at_or_behind(at, |from| find_from(body, from, ">"))?;
        let inner_start = open_end + 1;
        let (close, closing_tag) = if is_pre {
            (&mut self.pre_close, "</pre>")
        } else {
            (&mut self.code_close, "</code>")
        };
        let close_at =
            close.at_or_behind(inner_start, |from| find_from(lower, from, closing_tag))?;
        let inner = &body[inner_start..close_at];
        let (source, wrapped_language) = if is_pre {
            code_wrapper(inner).unwrap_or_else(|| (inner.to_string(), None))
        } else {
            (inner.to_string(), None)
        };
        Some((
            close_at + closing_tag.len(),
            MessagePart::CodeBlock {
                source: decode_html(&source),
                language: language_from_tag(&body[at..inner_start]).or(wrapped_language),
            },
        ))
    }
}

fn split_code_blocks(body: &str, syntax: CodeSyntax) -> SplitMessage {
    let mut marks = CodeMarks::new(body, syntax);
    let mut text = String::new();
    let mut code_blocks = Vec::new();
    let mut from = 0;
    while let Some(at) = marks.next(from) {
        text.push_str(&body[from..at]);
        let is_fence = body[at..].starts_with("```");
        let block = if is_fence {
            marks.take_fenced(at)
        } else {
            marks.take_html(at)
        };
        from = match block {
            Some((end, block)) => {
                code_blocks.push(block);
                end
            }
            // The mark opens nothing: it is words, and the search goes on behind it.
            None => {
                let end = at + if is_fence { "```".len() } else { "<".len() };
                text.push_str(&body[at..end]);
                end
            }
        };
    }
    text.push_str(&body[from..]);
    if code_blocks.is_empty() {
        text = body.to_string();
    }
    SplitMessage { text, code_blocks }
}

fn find_from(text: &str, from: usize, needle: &str) -> Option<usize> {
    text.get(from..)?.find(needle).map(|found| from + found)
}

/// The first fence that closes a block, in the lines from `from` on. It is the first fence of
/// its line, at the line start or right behind the last code, and only blanks follow it.
fn find_closing_fence(body: &str, from: usize) -> Option<usize> {
    let mut line_start = from;
    for line in body[from..].split_inclusive('\n') {
        if let Some(at) = line.find("```")
            && !line[..at].ends_with(char::is_whitespace)
            && line[at + "```".len()..].trim().is_empty()
        {
            return Some(line_start + at);
        }
        line_start += line.len();
    }
    None
}

fn is_language_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '+' | '#' | '-' | '_')
}

fn split_inline_fence_language(inner: &str) -> (Option<String>, &str) {
    let Some(ws) = inner.find(char::is_whitespace) else {
        return (None, inner);
    };
    let head = &inner[..ws];
    let tail = inner[ws..].trim_start();
    let is_known_lang = matches!(
        head.to_ascii_lowercase().as_str(),
        "rust"
            | "rs"
            | "python"
            | "py"
            | "js"
            | "javascript"
            | "ts"
            | "typescript"
            | "bash"
            | "sh"
            | "zsh"
            | "shell"
            | "sql"
            | "json"
            | "yaml"
            | "yml"
            | "toml"
            | "go"
            | "c"
            | "cpp"
            | "java"
            | "csharp"
            | "cs"
            | "html"
            | "css"
            | "xml"
            | "dockerfile"
            | "hcl"
            | "terraform"
    );
    if is_known_lang && !tail.is_empty() {
        (Some(head.to_string()), tail)
    } else {
        (None, inner)
    }
}

/// The first `<name` in `lower`, which is in lower case, that is a whole tag name.
fn find_lower_tag(lower: &str, from: usize, name: &str) -> Option<usize> {
    let needle = format!("<{name}");
    let mut offset = from;
    while let Some(at) = find_from(lower, offset, &needle) {
        let after = at + needle.len();
        let boundary = lower.as_bytes().get(after).copied();
        if boundary.is_none_or(|byte| byte == b'>' || byte == b'/' || byte.is_ascii_whitespace()) {
            return Some(at);
        }
        offset = after;
    }
    None
}

fn decode_html(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
}

/// One `<code>` element that fills a `<pre>`, so the pair stays one **CodeBlock**.
fn code_wrapper(inner: &str) -> Option<(String, Option<String>)> {
    let trimmed = inner.trim();
    let lower = trimmed.to_ascii_lowercase();
    if find_lower_tag(&lower, 0, "code") != Some(0) {
        return None;
    }
    let open_end = trimmed.find('>')?;
    let open_tag = &trimmed[..=open_end];
    let after = &trimmed[open_end + 1..];
    let close_at = lower[open_end + 1..].find("</code>")?;
    if close_at + "</code>".len() != after.len() {
        return None;
    }
    Some((after[..close_at].to_string(), language_from_tag(open_tag)))
}

fn language_from_tag(tag: &str) -> Option<String> {
    if let Some(lang) = html_attr(tag, "lang").or_else(|| html_attr(tag, "language"))
        && !lang.is_empty()
    {
        return Some(lang);
    }
    let class = html_attr(tag, "class")?;
    class.split_whitespace().find_map(|token| {
        token
            .strip_prefix("language-")
            .filter(|rest| !rest.is_empty())
            .map(str::to_string)
    })
}

fn html_attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let pattern = format!("{}=\"", name.to_ascii_lowercase());
    let start = lower.find(&pattern)? + pattern.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

/// A link of a message: which bytes of the plain body are its words, and where it leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageLink {
    pub range: std::ops::Range<usize>,
    pub target: String,
}

impl MessageLink {
    /// The address as a reader sees it: a mail address and a phone number without their scheme.
    pub fn shown_address(&self) -> &str {
        self.target
            .strip_prefix("mailto:")
            .or_else(|| self.target.strip_prefix("tel:"))
            .unwrap_or(&self.target)
    }

    /// « (address)», as it stands behind the words of a link.
    pub fn address_in_brackets(&self) -> String {
        format!(" ({})", self.shown_address())
    }
}

/// One line on the latest page of a `Conversation` or **Channel**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatLine {
    pub id: String,
    /// The first post of the **Channel** exchange this message answers. `None` for a first
    /// post and in a **Conversation**.
    pub root_id: Option<String>,
    pub body: String,
    /// The links the **Provider** read beside the body. A bare address is not listed here.
    pub links: Vec<MessageLink>,
    pub parts: Vec<MessagePart>,
    /// True when the service says the message was edited.
    pub edited: bool,
    /// True when saving `body` as plain text would lose something the message holds, such as a
    /// mention: the **Hub** then offers no edit. Set by the **Provider**.
    pub edit_locked: bool,
    /// What the composer holds for an edit, where `body` also shows words the user did not
    /// write, such as a reply quote. `None` when `body` is what gets edited.
    pub own_text: Option<String>,
    /// True for an entry the service wrote in the user's name, such as a join notice: the
    /// **Hub** then offers no delete. Set by the **Provider**.
    pub delete_locked: bool,
    /// True when the message is soft-deleted (`deletetime`).
    pub deleted: bool,
    /// True when the signed-in user wrote the message.
    pub from_self: bool,
    /// Optional sender identifier (e.g. Teams MRI or user OID) for multi-party streams.
    pub sender_id: Option<String>,
    /// Optional sender display name for multi-party streams.
    pub sender_name: Option<String>,
    /// When the service says the message was sent, in Unix seconds. `None` when it says nothing.
    pub sent_epoch_secs: Option<i64>,
}

impl ChatLine {
    /// Plain-text line with no message parts, written by someone else.
    pub fn plain(id: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            root_id: None,
            body: body.into(),
            links: Vec::new(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }
    }

    /// The body with the address of each web link behind its words, where no click opens it.
    pub fn body_with_addresses(&self) -> String {
        let mut text = self.body.clone();
        for link in self.links.iter().rev() {
            let words = self.body.get(link.range.clone());
            if crate::is_web_link(&link.target) && words.is_some_and(|words| words != link.target) {
                text.insert_str(link.range.end, &link.address_in_brackets());
            }
        }
        text
    }

    /// The body as the latest line of a list shows it: one line, and each link as its label,
    /// without the address a link that cannot be opened keeps in brackets. A message without
    /// words gives the marker of its [`LatestContent`].
    pub fn list_line(&self) -> String {
        if self.deleted {
            return LatestContent::Deleted.latest_line().to_owned();
        }
        let mut text = self.body.clone();
        for link in self.links.iter().rev() {
            let brackets = link.address_in_brackets();
            let end = link.range.end;
            if text
                .get(end..)
                .is_some_and(|rest| rest.starts_with(&brackets))
            {
                text.replace_range(end..end + brackets.len(), "");
            }
        }
        let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
        let words = lines.collect::<Vec<_>>().join(" ");
        if !words.is_empty() {
            return words;
        }
        LatestContent::of_parts(&self.parts)
            .map(|kind| kind.latest_line().to_owned())
            .unwrap_or_default()
    }

    /// Marks whether the signed-in user wrote this line.
    pub fn with_from_self(mut self, from_self: bool) -> Self {
        self.from_self = from_self;
        self
    }

    /// Attach individual sender identity metadata for Group and Channel streams.
    pub fn with_sender(
        mut self,
        sender_id: Option<impl Into<String>>,
        sender_name: Option<impl Into<String>>,
    ) -> Self {
        self.sender_id = sender_id.map(Into::into);
        self.sender_name = sender_name.map(Into::into);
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

/// How far the **Invitation** scan of an IMAP **MailSource** read its INBOX: the mailbox's
/// `UIDVALIDITY` and the highest UID already read. A later scan reads only UIDs above it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InvitationScanMark {
    pub uid_validity: u32,
    pub last_uid: u32,
}

/// iTIP method of an **Invitation**: a new or changed event, or its cancellation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InvitationMethod {
    Request,
    Cancel,
}

/// An **Invitation**: the iTIP iCalendar part of a **MailMessage**, read as one event.
/// `raw_ics` is the text as it arrived; the event is written from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invitation {
    pub method: InvitationMethod,
    pub uid: String,
    pub sequence: u32,
    /// `ORGANIZER` address without `mailto:`, and its `CN`.
    pub organizer: Option<String>,
    pub organizer_name: Option<String>,
    pub attendees: Vec<InvitationAttendee>,
    pub summary: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    /// When the last occurrence ends: `end_epoch_secs` for a single event, the end of the last
    /// `RRULE` occurrence for a series, `None` for a series without `UNTIL` or `COUNT`.
    pub last_end_epoch_secs: Option<i64>,
    /// An all-day event (`VALUE=DATE`): its first day and the day after its last
    /// (`YYYY-MM-DD`), as `UnifiedEvent` keeps them.
    pub all_day_date: Option<String>,
    pub all_day_end_date: Option<String>,
    /// The IANA zone of `DTSTART`'s `TZID` (a Windows name mapped), when it is one; `None` for
    /// UTC, floating and all-day times and for a zone known only by its `VTIMEZONE`.
    pub time_zone: Option<String>,
    /// The first join URL of a known meeting platform (`URL`, Teams/Google conference
    /// properties, location, description).
    pub meeting_link: Option<MeetingLink>,
    pub raw_ics: String,
}

/// One `ATTENDEE` of an **Invitation**: address without `mailto:`, `CN`, `PARTSTAT`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationAttendee {
    pub address: String,
    pub name: Option<String>,
    pub partstat: Option<RsvpStatus>,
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
    /// `ORGANIZER` address (without `mailto:`) of the first stored copy that names one.
    #[serde(default)]
    pub organizer_address: Option<String>,
    /// Every `ATTENDEE` address (without `mailto:`) of the stored copies, each once.
    #[serde(default)]
    pub attendee_addresses: Vec<String>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fenced_block_becomes_one_code_block_and_keeps_surrounding_words() {
        let split = split_message_code_blocks("Look\n```rust\nfn main() {}\n```\nnow");
        assert_eq!(split.text, "Look\nnow");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "fn main() {}".into(),
                language: Some("rust".into()),
            }]
        );
    }

    #[test]
    fn teams_pre_region_becomes_one_code_block_and_keeps_surrounding_words() {
        let split =
            split_message_code_blocks("See <pre class=\"language-rust\">fn main() {}</pre> this");
        assert_eq!(split.text, "See  this");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "fn main() {}".into(),
                language: Some("rust".into()),
            }]
        );
    }

    #[test]
    fn teams_code_region_becomes_one_code_block_and_keeps_surrounding_words() {
        let split =
            split_message_code_blocks("Use <code class=\"language-sql\">select 1</code> here");
        assert_eq!(split.text, "Use  here");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "select 1".into(),
                language: Some("sql".into()),
            }]
        );
    }

    #[test]
    fn two_blocks_stay_two_code_blocks_in_order() {
        let split =
            split_message_code_blocks("alpha\n```rust\none\n```\nbeta\n```sql\ntwo\n```\ngamma");
        assert_eq!(split.text, "alpha\nbeta\ngamma");
        assert_eq!(
            split.code_blocks,
            vec![
                MessagePart::CodeBlock {
                    source: "one".into(),
                    language: Some("rust".into()),
                },
                MessagePart::CodeBlock {
                    source: "two".into(),
                    language: Some("sql".into()),
                },
            ]
        );
    }

    #[test]
    fn missing_language_stays_absent() {
        let split = split_message_code_blocks("```\nplain\n```");
        assert_eq!(split.text, "");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "plain".into(),
                language: None,
            }]
        );
    }

    #[test]
    fn message_without_code_gains_no_code_block() {
        let split = split_message_code_blocks("use `let` here");
        assert_eq!(split.text, "use `let` here");
        assert!(split.code_blocks.is_empty());
    }

    #[test]
    fn nested_pre_and_code_stay_one_code_block() {
        let split = split_message_code_blocks(
            "See <pre><code class=\"language-rust\">fn main() {}</code></pre> this",
        );
        assert_eq!(split.text, "See  this");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "fn main() {}".into(),
                language: Some("rust".into()),
            }]
        );
    }

    #[test]
    fn teams_pre_source_keeps_the_characters_not_the_escapes() {
        let split = split_message_code_blocks("<pre>a &lt; b &amp;&amp; c</pre>");
        assert_eq!(split.text, "");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "a < b && c".into(),
                language: None,
            }]
        );
    }

    #[test]
    fn single_line_fenced_block_with_language_becomes_code_block() {
        let split = split_message_code_blocks("<p>```python print(1)```</p>");
        assert_eq!(split.text, "<p></p>");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "print(1)".into(),
                language: Some("python".into()),
            }]
        );
    }

    #[test]
    fn a_web_link_is_written_with_its_address_behind_its_words() {
        let mut line = ChatLine::plain("1", "die Übersicht und https://example.org/b");
        line.links = vec![
            MessageLink {
                range: 0..14,
                target: "https://example.org/a".into(),
            },
            MessageLink {
                range: 19..40,
                target: "https://example.org/b".into(),
            },
        ];

        assert_eq!(
            line.body_with_addresses(),
            "die Übersicht (https://example.org/a) und https://example.org/b"
        );
    }

    #[test]
    fn a_fence_that_closes_right_behind_the_last_code_line_is_a_code_block() {
        let split = split_message_fenced_blocks("```let a = 1;\nlet b = 2;```\nthen\n```\nc\n```");
        let block = |source: &str| MessagePart::CodeBlock {
            source: source.into(),
            language: None,
        };
        assert_eq!(
            split.code_blocks,
            [block("let a = 1;\nlet b = 2;"), block("c")]
        );
    }

    #[test]
    fn a_first_code_line_stays_in_the_source_of_a_fence() {
        let split = split_message_fenced_blocks("```let a = 1;\nlet b = 2;\n```");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "let a = 1;\nlet b = 2;".into(),
                language: None,
            }]
        );
    }

    #[test]
    fn a_single_word_on_the_first_line_of_a_fence_names_the_language() {
        for language in ["rust", "c++", "c#", "objective-c", "shell_session"] {
            let split = split_message_fenced_blocks(&format!("```{language}\nx\n```"));
            assert_eq!(
                split.code_blocks,
                vec![MessagePart::CodeBlock {
                    source: "x".into(),
                    language: Some(language.into()),
                }]
            );
        }
    }

    #[test]
    fn a_first_code_line_with_a_backtick_stays_code() {
        let split = split_message_fenced_blocks("```echo `date`\nls\n```");
        assert_eq!(
            split.code_blocks,
            vec![MessagePart::CodeBlock {
                source: "echo `date`\nls".into(),
                language: None,
            }]
        );
    }

    #[test]
    fn tags_stay_words_without_html_syntax() {
        let split = split_message_fenced_blocks("<pre>a</pre> <code>b</code>\n```\nc\n```");
        assert_eq!(split.text, "<pre>a</pre> <code>b</code>\n");
        assert_eq!(split.code_blocks.len(), 1);
    }

    #[test]
    fn a_fenced_source_is_not_decoded() {
        for body in ["```\na &amp; b\n```", "```a &amp; b```"] {
            assert_eq!(
                split_message_fenced_blocks(body).code_blocks,
                vec![MessagePart::CodeBlock {
                    source: "a &amp; b".into(),
                    language: None,
                }]
            );
        }
    }

    /// How much longer eight times the marks take. Work in proportion to the length gives
    /// about 8, a search of the whole rest at every mark about 64.
    fn growth(split: fn(&str) -> SplitMessage, mark: &str) -> f64 {
        let fastest = |marks: usize| {
            let body = mark.repeat(marks);
            (0..5)
                .map(|_| {
                    let started = std::time::Instant::now();
                    std::hint::black_box(split(&body));
                    started.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min)
        };
        let few = fastest(500);
        fastest(4000) / few
    }

    #[test]
    fn marks_that_never_close_cost_work_in_proportion_to_the_length() {
        for mark in ["<code>", "<pre>", "<code ", "``` ", "```x\n", "```\n <pre>"] {
            let growth = growth(split_message_code_blocks, mark);
            assert!(growth < 24.0, "{mark:?} grows by {growth:.0}");
        }
        for mark in ["``` ", "```x\n"] {
            let growth = growth(split_message_fenced_blocks, mark);
            assert!(growth < 24.0, "{mark:?} without HTML grows by {growth:.0}");
        }
    }

    #[test]
    fn capital_tags_and_words_beyond_ascii_keep_their_places() {
        let split = split_message_code_blocks("Grüße İ <PRE>ä</Pre> ß <coder> <Code>é</CODE> 王");
        assert_eq!(split.text, "Grüße İ  ß <coder>  王");
        let block = |source: &str| MessagePart::CodeBlock {
            source: source.into(),
            language: None,
        };
        assert_eq!(split.code_blocks, [block("ä"), block("é")]);
    }
}
