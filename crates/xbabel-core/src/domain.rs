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

/// Lightweight summary of a `Conversation` for list rendering and FTS indexing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationSummary {
    pub id: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub title: String,
    pub unread_count: u32,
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

/// Agent-generated reply or reaction draft requiring explicit human approval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftProposal {
    pub id: String,
    pub account_id: AccountId,
    pub conversation_id: String,
    pub body: String,
}
