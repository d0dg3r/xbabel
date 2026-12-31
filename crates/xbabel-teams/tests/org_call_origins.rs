//! Who in a **Call** is external, a guest, or not verified (hub-upstream-ui-ports 28).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use chatsvc::pins::CsaTransport;
use chatsvc::{Result as ChatResult, UserProfiles};
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, CallStartMedia, ParticipantOrigin};
use xbabel_teams::org_call::{
    OrgCallEnginePort, OriginAnswer, OriginLookup, look_up_origins, spawn_org_call_bridge,
};
use xbabel_teams::teams_engine::calling::{
    AcceptMode, CallControl, CallHandle, CallSpec, CallState as EngineState, CallUpdate, EndReason,
    RosterEntry, call_channel,
};

/// Whether a request went to the federated profiles, and the ids it asked for.
type Asked = (bool, Vec<String>);

/// The directory of the organization: Ada is a member, Cem a guest, Bea works elsewhere.
#[derive(Clone, Default)]
struct Directory {
    asked: Arc<Mutex<Vec<Asked>>>,
    federation_down: bool,
}

impl CsaTransport for Directory {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let federated = request.url.contains("fetchFederated");
        let mris: Vec<String> = serde_json::from_value(request.body.unwrap()).unwrap();
        self.asked.lock().unwrap().push((federated, mris.clone()));
        let people = if federated {
            vec![("BEA", "bea@other.example")]
        } else {
            vec![
                ("ada", "ada@contoso.example"),
                ("cem", "cem_example.com#EXT#@contoso.example"),
            ]
        };
        let found: Vec<Value> = people
            .into_iter()
            .filter(|(id, _)| mris.contains(&format!("8:orgid:{}", id.to_lowercase())))
            .map(|(id, name)| json!({ "objectId": id, "userPrincipalName": name }))
            .collect();
        let down = federated && self.federation_down;
        Ok(ApiResponse {
            status: if down { 503 } else { 200 },
            body: json!({ "value": found }),
            retry_after: None,
        })
    }
}

async fn look_up(directory: &Directory, names: &[&str]) -> OriginAnswer {
    let mris = names.iter().map(|name| format!("8:orgid:{name}")).collect();
    look_up_origins(
        UserProfiles::with_transport(directory.clone(), "emea"),
        mris,
    )
    .await
}

fn answer(name: &str, origin: Option<ParticipantOrigin>) -> (String, Option<ParticipantOrigin>) {
    (format!("8:orgid:{name}"), origin)
}

#[tokio::test]
async fn the_directory_tells_members_guests_and_other_organizations_apart() {
    let directory = Directory::default();
    assert_eq!(
        look_up(&directory, &["ada", "Bea", "cem", "nobody"]).await,
        [
            answer("ada", Some(ParticipantOrigin::OwnOrganization)),
            answer("Bea", Some(ParticipantOrigin::External)),
            answer("cem", Some(ParticipantOrigin::Guest)),
            answer("nobody", None),
        ]
    );
    // Without strangers there is no second question.
    directory.asked.lock().unwrap().clear();
    look_up(&directory, &["ada"]).await;
    assert_eq!(directory.asked.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn who_got_no_answer_is_missing_and_nobody_is_called_external_by_guess() {
    let directory = Directory {
        federation_down: true,
        ..Directory::default()
    };
    assert_eq!(
        look_up(&directory, &["ada", "bea"]).await,
        [answer("ada", Some(ParticipantOrigin::OwnOrganization))]
    );
}

/// An engine with the directory above; every ring it answers is a **Call** the test drives.
struct Engine {
    calls: Arc<Mutex<Vec<CallControl>>>,
    directory: Directory,
    own_mri: &'static str,
}

impl OrgCallEnginePort for Engine {
    fn start_call(&self, _: CallSpec, _: bool) -> CallHandle {
        unreachable!("these tests answer rings")
    }

    fn accept_ring(
        &self,
        _: u64,
        _: AcceptMode,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>> {
        let (handle, control) = call_channel();
        self.calls.lock().unwrap().push(control);
        Box::pin(async move { Some(handle) })
    }

    fn decline_ring(&self, _: u64) {}

    fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async {})
    }

    fn look_up_origins(&self, mris: Vec<String>) -> OriginLookup {
        let profiles = UserProfiles::with_transport(self.directory.clone(), "emea");
        Box::pin(look_up_origins(profiles, mris))
    }

    fn own_mri(&self) -> Option<String> {
        Some(self.own_mri.into())
    }
}

/// What the **Hub** hears in one **Call** per roster in `rosters`, sorted.
async fn heard(
    directory: &Directory,
    own_mri: &'static str,
    rosters: &[&[&str]],
) -> Vec<Vec<(String, ParticipantOrigin)>> {
    let calls: Arc<Mutex<Vec<CallControl>>> = Arc::default();
    let engine = Engine {
        calls: Arc::clone(&calls),
        directory: directory.clone(),
        own_mri,
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel();
    let (event_tx, mut events) = mpsc::unbounded_channel();
    let commands = spawn_org_call_bridge(engine, engine_rx, event_tx, Default::default());
    let mut heard = Vec::new();
    for (call, roster) in rosters.iter().enumerate() {
        let (ring_id, media) = (call as u64, CallStartMedia::Audio);
        commands
            .send(CallCommand::Answer { ring_id, media })
            .unwrap();
        while calls.lock().unwrap().len() <= call {
            tokio::task::yield_now().await;
        }
        let entries = roster.iter().map(|mri| RosterEntry {
            mri: (*mri).into(),
            // Somebody in the **Lobby** is looked up before anybody lets them in.
            in_lobby: true,
            ..RosterEntry::default()
        });
        let entries: Vec<_> = entries.collect();
        let ended = CallUpdate::State(EngineState::Ended {
            reason: EndReason::LocalHangup,
        });
        let mut said = Vec::new();
        for update in [CallUpdate::Roster(entries), ended] {
            calls.lock().unwrap()[call].send(update);
            let quiet = Duration::from_millis(100);
            while let Ok(Some(event)) = tokio::time::timeout(quiet, events.recv()).await {
                if let CallEvent::ParticipantOrigins(origins) = event {
                    said.extend(origins);
                }
            }
        }
        said.sort_by(|one, other| one.0.cmp(&other.0));
        heard.push(said);
    }
    heard
}

fn origin(mri: &str, origin: ParticipantOrigin) -> (String, ParticipantOrigin) {
    (mri.into(), origin)
}

#[tokio::test]
async fn the_hub_hears_where_everybody_comes_from_once() {
    let directory = Directory::default();
    let people = [
        "8:orgid:me",
        "8:orgid:ada",
        "8:orgid:bea",
        "8:orgid:nobody",
        "8:live:dan",
        "8:teamsvisitor:1",
        "28:recorder",
        "4:+41000000000",
    ];
    let heard = heard(&directory, "8:orgid:me", &[&people, &people]).await;
    assert_eq!(
        heard,
        [
            vec![
                origin("8:live:dan", ParticipantOrigin::External),
                origin("8:orgid:ada", ParticipantOrigin::OwnOrganization),
                origin("8:orgid:bea", ParticipantOrigin::External),
                origin("8:teamsvisitor:1", ParticipantOrigin::Unverified),
            ],
            vec![],
        ]
    );
    // One question for each part of the directory, although there were two **Call**s.
    assert_eq!(directory.asked.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn whoever_got_no_answer_is_looked_up_in_the_next_call_again() {
    let directory = Directory {
        federation_down: true,
        ..Directory::default()
    };
    let bea: &[&str] = &["8:orgid:bea"];
    heard(&directory, "8:orgid:me", &[bea, bea]).await;
    let asked = directory.asked.lock().unwrap();
    assert_eq!(asked.iter().filter(|(federated, _)| *federated).count(), 2);
}

#[tokio::test]
async fn for_a_personal_account_another_one_is_nothing_special() {
    let directory = Directory::default();
    let people: &[&str] = &["8:live:me", "8:live:dan", "8:orgid:ada", "8:teamsvisitor:1"];
    assert_eq!(
        heard(&directory, "8:live:me", &[people]).await,
        [vec![origin(
            "8:teamsvisitor:1",
            ParticipantOrigin::Unverified
        )]]
    );
    assert!(directory.asked.lock().unwrap().is_empty());
}
