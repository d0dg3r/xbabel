//! Org Account and Participant Presence via chatsvc (library path, no page bridge).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chatsvc::PresenceService;
use chatsvc::cards::{CardTransport, SessionCardTransport};
use chatsvc::presence::{ForcedAvailability, ForcedKind};
use xbabel_core::{AccountId, PresenceProvider, PresenceStatus, ProviderError, SessionHealth};

use crate::org_chat::org_directory::run_on_runtime;

/// How long a Presence choice or own-Presence read waits for Teams.
const PRESENCE_WRITE_TIMEOUT: Duration = Duration::from_secs(5);

type PublishFn = dyn Fn(ForcedKind) -> Result<(), ProviderError> + Send + Sync;
type OwnPresenceFn = dyn Fn() -> Result<PresenceStatus, ProviderError> + Send + Sync;

/// Writes the signed-in Org Account's Presence through the Teams presence service.
/// Each request builds its own `CardTransport` on the given runtime; no token leaves the Session.
#[derive(Clone)]
pub struct OrgPresencePublisher {
    publish: Arc<PublishFn>,
    own_presence: Arc<OwnPresenceFn>,
}

impl std::fmt::Debug for OrgPresencePublisher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrgPresencePublisher")
            .finish_non_exhaustive()
    }
}

impl OrgPresencePublisher {
    /// Publisher on a live Org **Session**.
    pub fn for_session(
        runtime: tokio::runtime::Handle,
        session: session::Session,
        signed_in_mri: impl Into<String>,
    ) -> Self {
        Self::with_transport(
            runtime,
            move || SessionCardTransport::new(&session),
            signed_in_mri,
        )
    }

    /// Publisher over any `CardTransport` factory (fake in tests).
    pub fn with_transport<T, Make>(
        runtime: tokio::runtime::Handle,
        make_transport: Make,
        signed_in_mri: impl Into<String>,
    ) -> Self
    where
        T: CardTransport + 'static,
        Make: Fn() -> T + Send + Sync + 'static,
    {
        let make_transport = Arc::new(make_transport);
        let signed_in_mri = signed_in_mri.into();
        let publish_runtime = runtime.clone();
        let publish_make = Arc::clone(&make_transport);
        let publish = move |kind: ForcedKind| {
            let make = Arc::clone(&publish_make);
            run_on_runtime(&publish_runtime, move || async move {
                let forced = ForcedAvailability {
                    kind,
                    expires_at: None,
                };
                let service = PresenceService::with_transport(make());
                within_timeout(service.set_availability(Some(&forced))).await
            })
        };
        let own_presence = move || {
            let make = Arc::clone(&make_transport);
            let mri = signed_in_mri.clone();
            run_on_runtime(&runtime, move || async move {
                let service = PresenceService::with_transport(make());
                let status = within_timeout(service.status(&mri)).await?;
                map_service_presence(&status.availability, status.activity.as_deref())
                    .ok_or_else(|| ProviderError::new("unbekannte Presence-Antwort"))
            })
        };
        Self {
            publish: Arc::new(publish),
            own_presence: Arc::new(own_presence),
        }
    }
}

async fn within_timeout<T>(
    request: impl std::future::Future<Output = chatsvc::Result<T>>,
) -> Result<T, ProviderError> {
    match tokio::time::timeout(PRESENCE_WRITE_TIMEOUT, request).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(err)) => Err(ProviderError::new(err.to_string())),
        Err(_) => Err(ProviderError::new("Teams-Presence antwortet nicht")),
    }
}

fn forced_kind(choice: PresenceStatus) -> Option<ForcedKind> {
    match choice {
        PresenceStatus::Available => Some(ForcedKind::Available),
        PresenceStatus::Busy => Some(ForcedKind::Busy),
        PresenceStatus::Away => Some(ForcedKind::Away),
        PresenceStatus::Offline => Some(ForcedKind::Offline),
        PresenceStatus::InCall => None,
    }
}

/// Org PresenceProvider backed by a chatsvc presence snapshot (no Chromium).
#[derive(Debug, Clone)]
pub struct TeamsOrgLibraryPresence {
    account_id: AccountId,
    health: SessionHealth,
    account_presence: Option<PresenceStatus>,
    participant_presence: HashMap<String, PresenceStatus>,
    publisher: Option<OrgPresencePublisher>,
}

impl TeamsOrgLibraryPresence {
    /// Connected Org PresenceProvider holding an already-mapped Account Presence.
    pub fn connected(account_id: AccountId, account_presence: PresenceStatus) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            account_presence: Some(account_presence),
            participant_presence: HashMap::new(),
            publisher: None,
        }
    }

    /// Let this Account accept a Presence choice through `publisher`.
    pub fn with_publisher(mut self, publisher: OrgPresencePublisher) -> Self {
        self.publisher = Some(publisher);
        self
    }

    /// Read the signed-in Account's own Presence through the publisher and keep it.
    pub fn refresh_own_presence(&mut self) -> Result<PresenceStatus, ProviderError> {
        let publisher = self
            .publisher
            .as_ref()
            .ok_or_else(|| ProviderError::unsupported("refresh_own_presence"))?;
        let presence = (publisher.own_presence)()?;
        self.account_presence = Some(presence);
        Ok(presence)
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

    fn accepts_presence_choice(&self) -> bool {
        self.publisher.is_some() && self.health == SessionHealth::Connected
    }

    fn accept_presence_choice(&mut self, choice: PresenceStatus) -> Result<(), ProviderError> {
        let Some(publisher) = self.publisher.as_ref() else {
            return Err(ProviderError::unsupported("accept_presence_choice"));
        };
        let kind = forced_kind(choice).ok_or_else(|| ProviderError::unsupported("InCall"))?;
        (publisher.publish)(kind)?;
        self.account_presence = Some(choice);
        Ok(())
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
