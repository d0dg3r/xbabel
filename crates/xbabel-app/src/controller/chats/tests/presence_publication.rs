//! The live Org ChatProvider hands its Presence publisher to the Hub (fake Teams transport).

use super::*;
use std::sync::{Arc, Mutex};
use xbabel_core::{PresenceStatus, SessionHealth, TrayMenuRow};
use xbabel_teams::org_presence::{OrgPresencePublisher, TeamsOrgLibraryPresence};
use xbabel_teams::teams_engine::chatsvc;
use xbabel_teams::teams_engine::session::{ApiResponse, Method, Request, Scope};

#[derive(Clone)]
struct FakeTeamsPresence {
    own: &'static str,
    put_status: u16,
    sent: Arc<Mutex<Vec<Request>>>,
}

impl chatsvc::cards::CardTransport for FakeTeamsPresence {
    async fn send(&self, request: Request, _scope: Scope) -> chatsvc::Result<ApiResponse> {
        let method = request.method;
        self.sent.lock().unwrap().push(request);
        let (status, body) = if method == Method::Put {
            (self.put_status, serde_json::Value::Null)
        } else {
            (
                200,
                serde_json::json!([{
                    "mri": "8:orgid:me-guid",
                    "presence": {"availability": self.own, "activity": self.own}
                }]),
            )
        };
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn org_hub_with_live_publisher(
    own: &'static str,
    put_status: u16,
) -> (
    HubController,
    Arc<Mutex<Vec<Request>>>,
    tokio::runtime::Runtime,
) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .expect("runtime");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let work = AccountId("work".into());
    hub.config.accounts.push(AccountConfig {
        id: work.clone(),
        display_name: "Arbeit".into(),
        provider: ProviderKind::TeamsOrg,
        context: ContextKind::Work,
    });
    hub.attach_org_library_presence(TeamsOrgLibraryPresence::connected(
        work.clone(),
        PresenceStatus::Offline,
    ));
    hub.observe_session_health(&work, SessionHealth::Connected);
    let fake = FakeTeamsPresence {
        own,
        put_status,
        sent: Arc::new(Mutex::new(Vec::new())),
    };
    let sent = Arc::clone(&fake.sent);
    let publisher = OrgPresencePublisher::with_transport(
        runtime.handle().clone(),
        move || fake.clone(),
        "8:orgid:me-guid",
    );
    hub.apply_org_library_chat(
        TeamsOrgLibraryChat::connected(work, Vec::new()).with_presence_publisher(publisher),
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !hub.take_own_presence_reads() {
        assert!(std::time::Instant::now() < deadline, "own Presence read");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    (hub, sent, runtime)
}

/// Ticks until the tray choice's answers landed.
fn tick_until_the_choice_settles(hub: &mut HubController) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !hub.take_presence_choice_answers() {
        assert!(std::time::Instant::now() < deadline, "choice answers");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn forced_availability(sent: &Arc<Mutex<Vec<Request>>>) -> Vec<serde_json::Value> {
    sent.lock()
        .unwrap()
        .iter()
        .filter(|request| {
            request.method == Method::Put && request.url.ends_with("/me/forceavailability/")
        })
        .filter_map(|request| request.body.clone())
        .collect()
}

#[test]
fn live_org_publisher_shows_the_tray_choice_marked_with_what_teams_reports() {
    let (hub, sent, _runtime) = org_hub_with_live_publisher("Busy", 200);

    assert_eq!(
        presence_marks(&hub.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, false),
            (PresenceStatus::Busy, true),
            (PresenceStatus::Away, false),
            (PresenceStatus::Offline, false),
        ]
    );
    assert!(sent.lock().unwrap().iter().any(|request| {
        request.url.ends_with("/presence/getpresence/")
            && request.body == Some(serde_json::json!([{"mri": "8:orgid:me-guid"}]))
    }));
}

#[test]
fn tray_choice_publishes_through_the_live_org_publisher() {
    let (mut hub, sent, _runtime) = org_hub_with_live_publisher("Available", 200);

    hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
        status: PresenceStatus::Busy,
    })
    .expect("pick");
    tick_until_the_choice_settles(&mut hub);

    assert_eq!(
        forced_availability(&sent),
        vec![serde_json::json!({"availability": "Busy"})]
    );
    assert!(presence_marks(&hub.tray_snapshot().menu).contains(&(PresenceStatus::Busy, true)));
    assert!(hub.chat_error().is_none());
}

#[test]
fn teams_rejecting_the_choice_keeps_the_previous_mark_and_names_the_account() {
    let (mut hub, sent, _runtime) = org_hub_with_live_publisher("Available", 500);

    hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
        status: PresenceStatus::Away,
    })
    .expect("pick");
    tick_until_the_choice_settles(&mut hub);

    assert_eq!(forced_availability(&sent).len(), 1);
    assert!(presence_marks(&hub.tray_snapshot().menu).contains(&(PresenceStatus::Available, true)));
    assert_eq!(
        hub.settings_shown_message(hub.chat_error().expect("error")),
        "Erreichbarkeit für «Arbeit» fehlgeschlagen"
    );
}

#[test]
fn org_chat_without_a_publisher_leaves_the_presence_provider_alone() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let work = AccountId("work".into());
    hub.attach_org_library_presence(TeamsOrgLibraryPresence::connected(
        work.clone(),
        PresenceStatus::Away,
    ));
    hub.observe_session_health(&work, SessionHealth::Connected);

    hub.apply_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));

    assert_eq!(
        hub.presence_from_provider(&work).expect("presence"),
        PresenceStatus::Away
    );
    assert!(tray_presence(&hub.tray_snapshot().menu).is_none());
}
