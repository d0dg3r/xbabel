//! Dedicated Org chat `chatsvc::Realtime` instance separate from `calling::CallEngine`.

use chatsvc::{
    InstanceNames, MessageEvent, Realtime, RealtimeConfig, RealtimeEvent, StatusEvent,
    TrouterEndpoint,
};
use session::Session;
use xbabel_core::{PresenceStatus, ProviderError, TypingHint};

use crate::org_presence::{map_service_presence, participant_presence_reading};

/// Distinct Trouter page-global names for Org chat realtime (never collides with `CallEngine`).
pub fn org_chat_instance_names() -> InstanceNames {
    InstanceNames {
        global: "__xbabelChatTrouter".into(),
        binding: "__xbabelChatRealtime".into(),
        endpoint_storage_key: "__xbabelChatEpid".into(),
    }
}

/// Non-ringable `RealtimeConfig` for Org chat messages, typing hints, and Presence updates.
pub fn org_chat_realtime_config() -> RealtimeConfig {
    RealtimeConfig {
        instance: org_chat_instance_names(),
        forward_callbacks: false,
        ringable: false,
        ..RealtimeConfig::default()
    }
}

/// Mapped participant **Presence** update from Org realtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgPresenceUpdate {
    pub participant_id: String,
    /// `None` when Teams knows no **Presence** for the person.
    pub status: Option<PresenceStatus>,
    /// «Offline» without a device: only a lookup can tell whether Teams knows a device.
    pub device_unstated: bool,
}

/// Events forwarded from the dedicated Org chat `chatsvc::Realtime` stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrgRealtimeEvent {
    Message(MessageEvent),
    Typing { hint: TypingHint, active: bool },
    Presence(Vec<OrgPresenceUpdate>),
    Status(StatusEvent),
    Endpoint(TrouterEndpoint),
}

/// Nobody has recorded a push with a device type yet, so an «Offline» without one does not say
/// «no device»: it stays Offline and is marked for a lookup.
fn presence_update(update: chatsvc::PresenceUpdate) -> OrgPresenceUpdate {
    let reading = participant_presence_reading(
        &update.availability,
        update.activity.as_deref(),
        update.device_type.as_deref(),
    );
    let status = map_service_presence(&update.availability, update.activity.as_deref());
    OrgPresenceUpdate {
        participant_id: update.user_id,
        status,
        device_unstated: reading != status,
    }
}

/// Org chat realtime stream running on its own `chatsvc::Realtime` instance.
pub struct OrgChatRealtime {
    inner: Realtime,
}

impl OrgChatRealtime {
    /// Start Org chat realtime on `session` with `org_chat_realtime_config()`.
    pub async fn start(session: &Session) -> Result<Self, ProviderError> {
        Self::start_with_config(session, org_chat_realtime_config()).await
    }

    /// Start Org chat realtime with an explicit `RealtimeConfig` (for tests).
    pub async fn start_with_config(
        session: &Session,
        config: RealtimeConfig,
    ) -> Result<Self, ProviderError> {
        let inner = Realtime::start_with(session, config)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        Ok(Self { inner })
    }

    /// Receive the next mapped Org realtime event.
    pub async fn recv(&mut self) -> Option<OrgRealtimeEvent> {
        while let Some(event) = self.inner.recv().await {
            match event {
                RealtimeEvent::Message(message) => return Some(OrgRealtimeEvent::Message(message)),
                RealtimeEvent::Typing(typing) => {
                    return Some(OrgRealtimeEvent::Typing {
                        hint: TypingHint {
                            conversation_or_channel_id: typing.conversation_id,
                            participant_id: typing.user_id,
                            display_name: typing.display_name,
                        },
                        active: typing.active,
                    });
                }
                RealtimeEvent::Status(status) => return Some(OrgRealtimeEvent::Status(status)),
                RealtimeEvent::Endpoint(endpoint) => {
                    return Some(OrgRealtimeEvent::Endpoint(endpoint));
                }
                RealtimeEvent::Presence(updates) => {
                    let mapped: Vec<OrgPresenceUpdate> = updates
                        .into_iter()
                        .filter(|update| !update.availability.is_empty())
                        .map(presence_update)
                        .collect();
                    if !mapped.is_empty() {
                        return Some(OrgRealtimeEvent::Presence(mapped));
                    }
                }
            }
        }
        None
    }

    /// Stop the underlying `chatsvc::Realtime` connection.
    pub async fn stop(self) {
        self.inner.stop().await;
    }
}
