//! Org Account and Participant Presence via chatsvc (library path, no page bridge).

use std::collections::HashMap;

use chatsvc::PresenceService;
use chatsvc::cards::CardTransport;
use xbabel_core::{AccountId, PresenceProvider, PresenceStatus, ProviderError, SessionHealth};

/// Org PresenceProvider backed by a chatsvc presence snapshot (no Chromium).
#[derive(Debug, Clone)]
pub struct TeamsOrgLibraryPresence {
    account_id: AccountId,
    health: SessionHealth,
    account_presence: Option<PresenceStatus>,
    participant_presence: HashMap<String, PresenceStatus>,
}

impl TeamsOrgLibraryPresence {
    /// Connected Org PresenceProvider holding an already-mapped Account Presence.
    pub fn connected(account_id: AccountId, account_presence: PresenceStatus) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            account_presence: Some(account_presence),
            participant_presence: HashMap::new(),
        }
    }

    /// Load Org Account Presence through a `CardTransport` (fake in tests).
    pub async fn fetch_account_with_transport<T: CardTransport>(
        transport: T,
        account_id: AccountId,
        user_id: &str,
    ) -> Result<Self, ProviderError> {
        let status = PresenceService::with_transport(transport)
            .status(user_id)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let presence = map_service_presence(&status.availability, status.activity.as_deref())
            .ok_or_else(|| ProviderError::new("unbekannte Presence-Antwort"))?;
        Ok(Self::connected(account_id, presence))
    }

    /// Load one Participant Presence through a `CardTransport` and cache it.
    pub async fn fetch_participant_with_transport<T: CardTransport>(
        &mut self,
        transport: T,
        participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        self.lookup_open_direct(transport, participant_id).await
    }

    /// Presence for the other person when a Teams direct opens.
    /// The request uses the participant id (`8:orgid:…`). The stored key is that id, not a mail address.
    pub async fn lookup_open_direct<T: CardTransport>(
        &mut self,
        transport: T,
        participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        let status = PresenceService::with_transport(transport)
            .status(participant_id)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let presence = map_service_presence(&status.availability, status.activity.as_deref())
            .ok_or_else(|| ProviderError::new("unbekannte Presence-Antwort"))?;
        self.participant_presence
            .insert(participant_id.to_string(), presence);
        Ok(presence)
    }

    pub fn session_health(&self) -> SessionHealth {
        self.health
    }

    /// Mark the Session down; cached Presence values stay readable.
    pub fn mark_session_down(&mut self) {
        self.health = SessionHealth::Offline;
    }

    /// Subscribe visible Direct participants on the presence pubsub endpoint.
    pub async fn subscribe_visible<T: CardTransport>(
        transport: T,
        endpoint_id: &str,
        trouter_uri: &str,
        user_ids: &[String],
    ) -> Result<(), ProviderError> {
        let additions: Vec<serde_json::Value> = user_ids
            .iter()
            .map(|user_id| {
                let mri = if user_id.contains(':') {
                    user_id.clone()
                } else {
                    format!("8:orgid:{user_id}")
                };
                serde_json::json!({"mri": mri, "source": "ups"})
            })
            .collect();
        let body = serde_json::json!({
            "trouterUri": trouter_uri,
            "shouldPurgePreviousSubscriptions": true,
            "subscriptionsToAdd": additions,
            "subscriptionsToRemove": [],
        });
        let url =
            format!("https://presence.teams.microsoft.com/v1/pubsub/subscriptions/{endpoint_id}");
        let request = session::Request {
            method: session::Method::Post,
            headers: Vec::new(),
            body: Some(body),
            ..session::Request::get(url)
        };
        let answer = transport
            .send(
                request,
                session::Scope::new(session::PRESENCE, "user_impersonation"),
            )
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        if !(200..300).contains(&answer.status) {
            return Err(ProviderError::new(format!(
                "presence subscribe HTTP {}",
                answer.status
            )));
        }
        Ok(())
    }

    /// Apply a live `PresenceUpdate` pushed from Org realtime.
    pub fn apply_presence_update(&mut self, participant_id: &str, status: PresenceStatus) {
        self.participant_presence
            .insert(participant_id.to_string(), status);
    }
}

impl PresenceProvider for TeamsOrgLibraryPresence {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
        self.account_presence
            .ok_or_else(|| ProviderError::new("keine Account-Presence gecacht"))
    }

    fn presence_for_participant(
        &self,
        participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        self.participant_presence
            .get(participant_id)
            .copied()
            .ok_or_else(|| ProviderError::new("keine Participant-Presence gecacht"))
    }
}

pub(crate) fn map_service_presence(
    availability: &str,
    activity: Option<&str>,
) -> Option<PresenceStatus> {
    if activity.is_some_and(|a| matches!(a, "InACall" | "InAConferenceCall")) {
        return Some(PresenceStatus::InCall);
    }
    if activity.is_some_and(|a| a == "OutOfOffice") {
        return Some(PresenceStatus::Away);
    }
    match availability {
        "Available" => Some(PresenceStatus::Available),
        "Busy" | "BusyIdle" | "DoNotDisturb" => Some(PresenceStatus::Busy),
        "Away" | "BeRightBack" | "AvailableIdle" => Some(PresenceStatus::Away),
        "Offline" => Some(PresenceStatus::Offline),
        _ => None,
    }
}
