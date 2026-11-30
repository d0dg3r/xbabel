//! Core domain model, provider capability contracts, and Smart-Join URL detection for xbabel.

pub mod contracts;
pub mod domain;
pub mod meeting_link;

pub use contracts::{
    CalendarProvider, CallProvider, ChatProvider, PresenceProvider, ProviderError,
};
pub use domain::{
    AccountId, CalendarSourceKind, CallState, ContextFilter, ContextKind, ConversationSummary,
    DraftProposal, MeetingLink, MeetingPlatform, PresenceStatus, ProviderKind, RsvpStatus,
    SessionHealth, UnifiedEvent,
};
pub use meeting_link::{detect_meeting_platform, normalize_join_url};
