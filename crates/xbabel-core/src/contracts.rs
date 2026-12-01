//! Capability contracts implemented by built-in providers and IPC plugin bridges.

use crate::domain::{
    AccountId, CallState, ChatLine, ConversationSummary, PresenceStatus, SessionHealth,
    UnifiedEvent,
};
use crate::person_mail::{AddressBookEntry, MailMessage, Person};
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
    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError>;
    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError>;
    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError>;
}

/// Contract for native audio/video/SIP `Call`s.
pub trait CallProvider {
    fn account_id(&self) -> &AccountId;
    fn call_state(&self) -> Option<CallState>;
    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError>;
    fn answer(&mut self) -> Result<(), ProviderError>;
    fn reject(&mut self) -> Result<(), ProviderError>;
    fn hangup(&mut self) -> Result<(), ProviderError>;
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

/// Read-only contacts directory for an **AddressBookSource**.
pub trait AddressBookProvider {
    fn account_id(&self) -> &AccountId;
    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError>;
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
