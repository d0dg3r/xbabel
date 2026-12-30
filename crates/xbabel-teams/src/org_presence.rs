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

pub(crate) async fn within_timeout<T>(
    request: impl std::future::Future<Output = chatsvc::Result<T>>,
) -> Result<T, ProviderError> {
    match tokio::time::timeout(PRESENCE_WRITE_TIMEOUT, request).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(err)) => Err(ProviderError::new(err.to_string())),
        Err(_) => Err(ProviderError::new("Teams-Presence antwortet nicht")),
    }
}

/// One Presence request that runs in the background. The caller never waits: it asks whether
/// the answer is there and takes it on a later tick.
#[derive(Debug)]
pub struct PresenceRequest<T> {
    answer: Option<PresenceAnswer<T>>,
}

/// The answer of a `PresenceRequest`: already known, or still with Teams.
#[derive(Debug)]
enum PresenceAnswer<T> {
    Ready(Result<T, ProviderError>),
    Running(std::thread::JoinHandle<Result<T, ProviderError>>),
}

impl<T: Send + 'static> PresenceRequest<T> {
    pub(crate) fn begin(work: impl FnOnce() -> Result<T, ProviderError> + Send + 'static) -> Self {
        Self {
            answer: Some(PresenceAnswer::Running(std::thread::spawn(work))),
        }
    }

    /// A request whose answer is known without asking Teams. No background job starts.
    fn ready(answer: Result<T, ProviderError>) -> Self {
        Self {
            answer: Some(PresenceAnswer::Ready(answer)),
        }
    }

    /// The request still waits for Teams.
    pub fn is_pending(&self) -> bool {
        matches!(&self.answer, Some(PresenceAnswer::Running(job)) if !job.is_finished())
    }

    /// The answer, once Teams gave it. `None` while the request runs or after a take.
    pub fn take(&mut self) -> Option<Result<T, ProviderError>> {
        if self.is_pending() {
            return None;
        }
        Some(match self.answer.take()? {
            PresenceAnswer::Ready(answer) => answer,
            PresenceAnswer::Running(job) => job
                .join()
                .unwrap_or_else(|_| Err(ProviderError::new("abgebrochene Presence-Anfrage"))),
        })
    }
}

impl OrgPresencePublisher {
    /// Starts the read of the signed-in Account's own Presence in the background.
    pub fn begin_own_presence(&self) -> PresenceRequest<PresenceStatus> {
        let own_presence = Arc::clone(&self.own_presence);
        PresenceRequest::begin(move || own_presence())
    }

    /// Starts publishing one forced availability in the background.
    pub fn begin_publish(&self, kind: ForcedKind) -> PresenceRequest<()> {
        let publish = Arc::clone(&self.publish);
        PresenceRequest::begin(move || publish(kind))
    }
}

/// A Presence choice whose publish may still wait for Teams.
#[derive(Debug)]
pub(crate) struct PendingChoice {
    sequence: u64,
    choice: PresenceStatus,
    request: PresenceRequest<()>,
}

impl PendingChoice {
    /// Starts `publish` for a choice Teams knows; without a way to publish the answer is a refusal.
    pub(crate) fn begin(
        choice: PresenceStatus,
        sequence: u64,
        publish: Option<impl FnOnce(ForcedKind) -> PresenceRequest<()>>,
    ) -> Self {
        let refused = |what| PresenceRequest::ready(Err(ProviderError::unsupported(what)));
        let request = match (publish, forced_kind(choice)) {
            (Some(publish), Some(kind)) => publish(kind),
            (None, _) => refused("begin_presence_choice"),
            (Some(_), None) => refused("InCall"),
        };
        Self {
            sequence,
            choice,
            request,
        }
    }

    /// The answer in `slot`, once Teams gave it: the sequence, the choice, and whether it took.
    pub(crate) fn take(
        slot: &mut Option<Self>,
    ) -> Option<(u64, PresenceStatus, Result<(), ProviderError>)> {
        let pending = slot.as_mut()?;
        let answer = pending.request.take()?;
        let (sequence, choice) = (pending.sequence, pending.choice);
        *slot = None;
        Some((sequence, choice, answer))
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
#[derive(Debug)]
pub struct TeamsOrgLibraryPresence {
    account_id: AccountId,
    health: SessionHealth,
    account_presence: Option<PresenceStatus>,
    participant_presence: HashMap<String, Option<PresenceStatus>>,
    publisher: Option<OrgPresencePublisher>,
    own_presence_read: Option<PresenceRequest<PresenceStatus>>,
    pending_choice: Option<PendingChoice>,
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
            own_presence_read: None,
            pending_choice: None,
        }
    }

    /// Connected Org PresenceProvider whose own Presence is unknown until a read lands.
    pub fn awaiting_own_presence(account_id: AccountId) -> Self {
        Self {
            account_presence: None,
            ..Self::connected(account_id, PresenceStatus::Offline)
        }
    }

    /// Let this Account accept a Presence choice through `publisher`.
    pub fn with_publisher(mut self, publisher: OrgPresencePublisher) -> Self {
        self.publisher = Some(publisher);
        self
    }

    /// Start reading the signed-in Account's own Presence in the background through the
    /// publisher, unless a read still runs. Never waits for Teams.
    pub fn begin_own_presence_read(&mut self) {
        if self.own_presence_read.is_some() {
            return;
        }
        if let Some(publisher) = self.publisher.as_ref() {
            self.own_presence_read = Some(publisher.begin_own_presence());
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
    ) -> Result<Option<PresenceStatus>, ProviderError> {
        self.lookup_open_direct(transport, participant_id).await
    }

    /// Presence for the other person when a Teams direct opens.
    /// The request uses the participant id (`8:orgid:…`). The stored key is that id, not a mail address.
    pub async fn lookup_open_direct<T: CardTransport>(
        &mut self,
        transport: T,
        participant_id: &str,
    ) -> Result<Option<PresenceStatus>, ProviderError> {
        let status = PresenceService::with_transport(transport)
            .status(participant_id)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        if status.availability.is_empty() {
            return Err(ProviderError::new("leere Presence-Antwort"));
        }
        let presence = match map_service_presence(&status.availability, status.activity.as_deref())
        {
            // The lookup names «out of office» in the calendar, not in the activity. It explains
            // an Offline; what the person does right now stays.
            Some(PresenceStatus::Offline) if status.out_of_office => Some(PresenceStatus::Away),
            _ => participant_presence_reading(
                &status.availability,
                status.activity.as_deref(),
                status.device_type.as_deref(),
            ),
        };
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
    pub fn apply_presence_update(&mut self, participant_id: &str, status: Option<PresenceStatus>) {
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
            .flatten()
            .ok_or_else(|| ProviderError::new("keine Participant-Presence gecacht"))
    }

    fn accepts_presence_choice(&self) -> bool {
        self.publisher.is_some() && self.health == SessionHealth::Connected
    }

    fn begin_presence_choice(&mut self, choice: PresenceStatus, sequence: u64) {
        let publisher = self.publisher.as_ref();
        self.pending_choice = Some(PendingChoice::begin(
            choice,
            sequence,
            publisher.map(|publisher| |kind| publisher.begin_publish(kind)),
        ));
    }

    fn take_presence_choice(&mut self) -> Option<(u64, Result<(), ProviderError>)> {
        let (sequence, choice, answer) = PendingChoice::take(&mut self.pending_choice)?;
        if answer.is_ok() {
            self.account_presence = Some(choice);
        }
        Some((sequence, answer))
    }

    fn take_own_presence(&mut self) -> bool {
        let Some(answer) = self
            .own_presence_read
            .as_mut()
            .and_then(PresenceRequest::take)
        else {
            return false;
        };
        self.own_presence_read = None;
        if let Ok(presence) = answer {
            self.account_presence = Some(presence);
        }
        true
    }
}

/// What Teams says about another person; `None` when it knows no **Presence**.
///
/// «Offline» without a device means nobody reported this person, not that they left. A value the
/// Hub does not know is no **Presence** either. The own **Account** does not go through here.
pub(crate) fn participant_presence_reading(
    availability: &str,
    activity: Option<&str>,
    device_type: Option<&str>,
) -> Option<PresenceStatus> {
    match map_service_presence(availability, activity) {
        Some(PresenceStatus::Offline) if device_type.is_none_or(|d| d.trim().is_empty()) => None,
        presence => presence,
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
