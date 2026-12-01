//! Capability contracts implemented by built-in providers and IPC plugin bridges.

use crate::domain::{
    AccountId, CallState, ConversationSummary, PresenceStatus, SessionHealth, UnifiedEvent,
};
use std::fmt;

/// Uniform error returned by `Provider` capability calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderError {
    pub message: String,
}

impl ProviderError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ProviderError {}

/// Contract for reading and replying to `Conversation`s.
pub trait ChatProvider {
    fn account_id(&self) -> &AccountId;
    fn session_health(&self) -> SessionHealth;
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError>;
}

/// Contract for native audio/video/SIP `Call`s.
pub trait CallProvider {
    fn account_id(&self) -> &AccountId;
    fn call_state(&self) -> Option<CallState>;
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError>;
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
}
