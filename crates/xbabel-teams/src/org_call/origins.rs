//! Which **Participant**s are from another organization, are guests, or typed their own name
//! (hub-upstream-ui-ports 28).

use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;

use chatsvc::UserProfiles;
use chatsvc::pins::CsaTransport;
use xbabel_core::ParticipantOrigin;

const WORK_ACCOUNT: &str = "8:orgid:";
const PERSONAL_ACCOUNT: &str = "8:live:";
const GUEST: &str = "8:guest:";
/// Joined in a browser or by phone app without an **Account**: the name is whatever was typed.
const WITHOUT_ACCOUNT: [&str; 3] = ["8:teamsvisitor:", "8:acs:", "8:gcch-acs:"];
/// Entra puts this into the sign-in name of a guest, such as
/// `ada_example.com#EXT#@contoso.onmicrosoft.com`.
const GUEST_SIGN_IN_NAME: &str = "#EXT#";

/// What the directory said about the ids it was asked for. `None`: it does not know the person.
/// An id that is missing here got no answer.
pub type OriginAnswer = Vec<(String, Option<ParticipantOrigin>)>;

/// A running question to the directory.
pub type OriginLookup = Pin<Box<dyn Future<Output = OriginAnswer> + Send>>;

/// Everybody this **Account** met in a **Call** since the start, so nobody is looked up twice.
#[derive(Default)]
pub(super) struct Origins {
    seen: HashSet<String>,
    asked: HashSet<String>,
}

impl Origins {
    /// People who are new in `entries`: what their id says already, and whom to look up.
    pub(super) fn meet(
        &mut self,
        entries: &[calling::RosterEntry],
        own_mri: &str,
    ) -> (Vec<(String, ParticipantOrigin)>, Vec<String>) {
        let personal = own_mri.starts_with(PERSONAL_ACCOUNT);
        let (mut known, mut look_up) = (Vec::new(), Vec::new());
        for mri in entries.iter().map(|entry| &entry.mri) {
            if mri == own_mri || !self.seen.insert(mri.clone()) {
                continue;
            }
            if let Some(origin) = origin_of_id(mri, personal) {
                known.push((mri.clone(), origin));
            } else if !personal && mri.starts_with(WORK_ACCOUNT) {
                self.asked.insert(mri.clone());
                look_up.push(mri.clone());
            }
        }
        (known, look_up)
    }

    /// Take an answer of the directory.
    pub(super) fn learn(&mut self, answer: OriginAnswer) -> Vec<(String, ParticipantOrigin)> {
        answer
            .into_iter()
            .filter_map(|(mri, origin)| {
                self.asked.remove(&mri);
                Some((mri, origin?))
            })
            .collect()
    }

    /// The **Call** ended: whoever got no answer is looked up again in the next one.
    pub(super) fn forget_unanswered(&mut self) {
        for mri in self.asked.drain() {
            self.seen.remove(&mri);
        }
    }
}

fn origin_of_id(mri: &str, personal: bool) -> Option<ParticipantOrigin> {
    if WITHOUT_ACCOUNT.iter().any(|prefix| mri.starts_with(prefix)) {
        Some(ParticipantOrigin::Unverified)
    } else if mri.starts_with(GUEST) {
        Some(ParticipantOrigin::Guest)
    } else if mri.starts_with(PERSONAL_ACCOUNT) && !personal {
        Some(ParticipantOrigin::External)
    } else {
        None
    }
}

/// Look `mris` of work accounts up. The short profile knows the own organization and its guests;
/// only the federated one knows the rest.
pub async fn look_up_origins<T: CsaTransport>(
    profiles: UserProfiles<T>,
    mris: Vec<String>,
) -> OriginAnswer {
    let user_id = |mri: &str| mri.trim_start_matches(WORK_ACCOUNT).to_ascii_lowercase();
    let ids: Vec<String> = mris.iter().map(|mri| user_id(mri)).collect();
    let Ok(own) = profiles.fetch(&ids).await else {
        return Vec::new();
    };
    let (guests, members): (Vec<_>, Vec<_>) = own.into_iter().partition(|profile| {
        let name = profile.user_principal_name.as_deref().unwrap_or_default();
        name.to_ascii_uppercase().contains(GUEST_SIGN_IN_NAME)
    });
    let ids_of = |profiles: Vec<chatsvc::UserProfile>| -> HashSet<String> {
        let ids = profiles
            .into_iter()
            .map(|profile| user_id(&profile.user_id));
        ids.collect()
    };
    let (guests, members) = (ids_of(guests), ids_of(members));
    let elsewhere: Vec<String> = ids
        .into_iter()
        .filter(|id| !guests.contains(id) && !members.contains(id))
        .collect();
    let federated = if elsewhere.is_empty() {
        Some(HashSet::new())
    } else {
        profiles.fetch_federated(&elsewhere).await.ok().map(ids_of)
    };
    mris.into_iter()
        .filter_map(|mri| {
            let id = user_id(&mri);
            let origin = if members.contains(&id) {
                Some(ParticipantOrigin::OwnOrganization)
            } else if guests.contains(&id) {
                Some(ParticipantOrigin::Guest)
            } else {
                federated
                    .as_ref()?
                    .contains(&id)
                    .then_some(ParticipantOrigin::External)
            };
            Some((mri, origin))
        })
        .collect()
}
