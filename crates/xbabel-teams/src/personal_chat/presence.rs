//! Personal **Presence** from the consumer presence service on `teams.live.com`.
//!
//! One `getpresence` POST carries the **Participant** MRIs plus the own MRI. The answer fills a
//! book that the Personal Chat provider (rows, header) and the Personal Presence provider
//! (own **Account**) share. A **Presence** choice goes to `forceavailability` of the same
//! service. SkypeToken and cookies stay in the page (page fetch).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use chatsvc::messages::MessageTransport;
use chatsvc::personal::{PRESENCE_GET, PersonalOperation, PersonalProtocol};
use chatsvc::presence::{ForcedAvailability, ForcedKind};
use serde_json::{Value, json};
use session::{Method, Request};
use xbabel_core::{AccountId, PresenceProvider, PresenceStatus, ProviderError};

use super::PersonalLivePageFetchTransport;
use crate::org_presence::{PendingChoice, PresenceRequest, within_timeout};

/// Post one `getpresence` for `mris` and map each answered entry to a **Presence**.
/// `None` is a person Teams knows no **Presence** for (`participant_presence_reading`).
pub(super) async fn fetch_personal_presence<T: MessageTransport>(
    transport: &T,
    mris: &[String],
) -> Result<Vec<(String, Option<PresenceStatus>)>, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::Presence)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let body = Value::Array(mris.iter().map(|mri| json!({ "mri": mri })).collect());
    let mut request = Request::with_body(Method::Post, PRESENCE_GET.to_owned(), body);
    // Without a consumer client type Teams answers 400 «Consumer client type header must not be
    // empty» (live 2026-12-10). The values are the Teams web page's own; no secret.
    request.headers = vec![
        (
            "x-ms-client-consumer-type".to_owned(),
            "teams4life".to_owned(),
        ),
        ("x-ms-client-type".to_owned(), "cdlworker".to_owned()),
    ];
    let answer = transport
        .send(request)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Personal presence failed (HTTP {})",
            answer.status
        )));
    }
    Ok(answer
        .body
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(presence_entry)
        .collect())
}

/// Force the own **Presence**; Teams Personal takes the same body as an Org **Account**.
pub(super) async fn force_presence<T: MessageTransport>(
    transport: T,
    kind: ForcedKind,
) -> Result<(), ProviderError> {
    let forced = ForcedAvailability {
        kind,
        expires_at: None,
    };
    let service = chatsvc::personal::presence_service_with(transport, None);
    within_timeout(service.set_availability(Some(&forced))).await
}

fn presence_entry(entry: &Value) -> Option<(String, Option<PresenceStatus>)> {
    let mri = entry.get("mri")?.as_str()?;
    let presence = entry.get("presence")?;
    let availability = presence.get("availability")?.as_str()?;
    let activity = presence.get("activity").and_then(Value::as_str);
    let device_type = presence.get("deviceType").and_then(Value::as_str);
    let reading =
        crate::org_presence::participant_presence_reading(availability, activity, device_type);
    Some((mri.to_owned(), reading))
}

/// The MRI `getpresence` takes for a **Participant** id. An Org peer of a Personal 1:1 arrives
/// as its bare objectId (the Hub drops `8:orgid:`); the consumer service answers it as
/// `8:orgid:<guid>` (Teams web capture 2026-12-10). Any other id is no MRI and stays out.
fn presence_mri(id: &str) -> Option<String> {
    if id.starts_with("8:") {
        Some(id.to_owned())
    } else if is_object_id(id) {
        Some(format!("8:orgid:{id}"))
    } else {
        None
    }
}

fn is_object_id(id: &str) -> bool {
    id.len() == 36
        && id.char_indices().all(|(at, c)| match at {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

/// Personal **Presence** answers shared by the Chat and Presence providers of one **Account**.
#[derive(Debug, Default)]
pub(super) struct PersonalPresenceBook {
    own_mri: Mutex<Option<String>>,
    known: Mutex<HashMap<String, Option<PresenceStatus>>>,
    fresh: Mutex<Vec<(String, Option<PresenceStatus>)>>,
    running: AtomicBool,
}

impl PersonalPresenceBook {
    pub(super) fn set_own_mri(&self, mri: &str) {
        *self.own_mri.lock().expect("Personal-Presence") = Some(mri.to_owned());
    }

    /// Keep the own MRI a listing found, unless one is already known.
    pub(super) fn learn_own_mri(&self, mri: Option<&str>) {
        let mut own = self.own_mri.lock().expect("Personal-Presence");
        if own.is_none() {
            *own = mri.map(str::to_owned);
        }
    }

    /// One `getpresence` for `participant_ids` plus the own MRI. A refused request keeps the
    /// values already known. Only MRIs (`8:…`) go out: one bare objectId made Teams answer 400
    /// to the whole request (live 2026-12-10). An answer is filed under the id that was asked.
    pub(super) fn refresh(
        &self,
        runtime: &tokio::runtime::Handle,
        transport: &dyn PersonalLivePageFetchTransport,
        participant_ids: &[String],
    ) -> Result<(), ProviderError> {
        let asked: Vec<(String, &String)> = participant_ids
            .iter()
            .filter_map(|id| presence_mri(id).map(|mri| (mri, id)))
            .collect();
        let mut mris: Vec<String> = asked.iter().map(|(mri, _)| mri.clone()).collect();
        if let Some(own) = self.own_mri.lock().expect("Personal-Presence").clone()
            && !mris.contains(&own)
        {
            mris.push(own);
        }
        if mris.is_empty() {
            return Ok(());
        }
        let answered = transport.get_presence(runtime, &mris)?;
        let mut known = self.known.lock().expect("Personal-Presence");
        let mut fresh = self.fresh.lock().expect("Personal-Presence");
        for (mri, status) in answered {
            let participant_id = asked
                .iter()
                .find(|(asked_mri, _)| *asked_mri == mri)
                .map(|(_, id)| (*id).clone());
            if let Some(participant_id) = &participant_id {
                fresh.push((participant_id.clone(), status));
                known.insert(participant_id.clone(), status);
            }
            known.insert(mri, status);
        }
        Ok(())
    }

    /// Run `refresh` in the background unless one already runs. Never waits.
    pub(super) fn begin(
        self: &Arc<Self>,
        runtime: tokio::runtime::Handle,
        transport: Arc<dyn PersonalLivePageFetchTransport>,
        participant_ids: &[String],
    ) -> bool {
        if self.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let book = Arc::clone(self);
        let participant_ids = participant_ids.to_vec();
        std::thread::spawn(move || {
            let _ = book.refresh(&runtime, transport.as_ref(), &participant_ids);
            book.running.store(false, Ordering::Release);
        });
        true
    }

    pub(super) fn take_fresh(&self) -> Option<(String, Option<PresenceStatus>)> {
        self.fresh.lock().expect("Personal-Presence").pop()
    }

    fn participant(&self, participant_id: &str) -> Option<PresenceStatus> {
        self.known
            .lock()
            .expect("Personal-Presence")
            .get(participant_id)
            .copied()
            .flatten()
    }

    /// Teams took this choice, so it is the own **Presence** until the next answer.
    fn set_own(&self, choice: PresenceStatus) {
        let Some(own) = self.own_mri.lock().expect("Personal-Presence").clone() else {
            return;
        };
        let mut known = self.known.lock().expect("Personal-Presence");
        known.insert(own, Some(choice));
    }

    /// The own **Presence**. Unlike another person, an unknown own reading is Offline.
    fn own(&self) -> Option<PresenceStatus> {
        let own = self.own_mri.lock().expect("Personal-Presence").clone()?;
        let known = self.known.lock().expect("Personal-Presence");
        known
            .get(&own)
            .map(|reading| reading.unwrap_or(PresenceStatus::Offline))
    }
}

/// Personal **Account** and **Participant** **Presence** read from the shared book.
pub struct TeamsPersonalLibraryPresence {
    account_id: AccountId,
    account_presence: Option<PresenceStatus>,
    book: Arc<PersonalPresenceBook>,
    live: Option<LivePage>,
    pending_choice: Option<PendingChoice>,
}

/// The page of the **Account** a **Presence** choice goes through.
type LivePage = (
    tokio::runtime::Handle,
    Arc<dyn PersonalLivePageFetchTransport>,
);

impl TeamsPersonalLibraryPresence {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            account_presence: None,
            book: Arc::default(),
            live: None,
            pending_choice: None,
        }
    }

    /// Personal Account Presence already mapped from chatsvc.
    pub fn connected(account_id: AccountId, status: PresenceStatus) -> Self {
        Self {
            account_presence: Some(status),
            ..Self::new(account_id)
        }
    }

    pub(super) fn sharing(
        account_id: AccountId,
        book: Arc<PersonalPresenceBook>,
        live: Option<LivePage>,
    ) -> Self {
        Self {
            book,
            live,
            ..Self::new(account_id)
        }
    }
}

impl PresenceProvider for TeamsPersonalLibraryPresence {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
        self.account_presence
            .or_else(|| self.book.own())
            .ok_or_else(|| ProviderError::new("keine Account-Presence gecacht"))
    }

    fn presence_for_participant(
        &self,
        participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        self.book
            .participant(participant_id)
            .ok_or_else(|| ProviderError::new("keine Participant-Presence gecacht"))
    }

    fn accepts_presence_choice(&self) -> bool {
        self.live.is_some()
    }

    fn begin_presence_choice(&mut self, choice: PresenceStatus, sequence: u64) {
        let publish = self.live.clone().map(|(runtime, transport)| {
            move |kind| PresenceRequest::begin(move || transport.force_presence(&runtime, kind))
        });
        self.pending_choice = Some(PendingChoice::begin(choice, sequence, publish));
    }

    fn take_presence_choice(&mut self) -> Option<(u64, Result<(), ProviderError>)> {
        let (sequence, choice, answer) = PendingChoice::take(&mut self.pending_choice)?;
        if answer.is_ok() {
            self.book.set_own(choice);
        }
        Some((sequence, answer))
    }
}
