//! The own Org Presence is read in the background when the Org list attaches (ticket 02).

use super::*;
use crate::controller::session_lifecycle::LiveTeamsBridge;
use std::sync::Arc;
use std::time::{Duration, Instant};
use xbabel_core::{PresenceStatus, SessionHealth};
use xbabel_teams::org_presence::OrgPresencePublisher;
use xbabel_teams::teams_engine::chatsvc;
use xbabel_teams::teams_engine::session::{ApiResponse, Method, Request, Scope};

/// Teams answers the own Presence read only after the test lets it go.
#[derive(Clone)]
struct HeldTeamsPresence {
    own_status: u16,
    own: &'static str,
    gate: Arc<tokio::sync::Semaphore>,
}

impl chatsvc::cards::CardTransport for HeldTeamsPresence {
    async fn send(&self, request: Request, _scope: Scope) -> chatsvc::Result<ApiResponse> {
        if request.method == Method::Put {
            return Ok(ApiResponse {
                status: 200,
                body: serde_json::Value::Null,
                retry_after: None,
            });
        }
        let _answer = self.gate.acquire().await.expect("gate open");
        Ok(ApiResponse {
            status: self.own_status,
            body: serde_json::json!([{
                "mri": "8:orgid:me-guid",
                "presence": {"availability": self.own, "activity": self.own}
            }]),
            retry_after: None,
        })
    }
}

/// The live bridge hands over the Org list it fetched, as the Teams runtime does.
struct FetchedOrgList(Option<TeamsOrgLibraryChat>);

impl LiveTeamsBridge for FetchedOrgList {
    fn attach_session(&mut self, _spec: &TeamsSessionSpec, _port: u16) {}
    fn persist_msal_key(&mut self, _account_id: &AccountId) {}
    fn detach_session(&mut self, _account_id: &AccountId) {}
    fn take_org_chat(&mut self, _account_id: &AccountId) -> Option<TeamsOrgLibraryChat> {
        self.0.take()
    }
}

struct HeldOrgSession {
    hub: HubController,
    work: AccountId,
    gate: Arc<tokio::sync::Semaphore>,
    _runtime: tokio::runtime::Runtime,
}

impl HeldOrgSession {
    fn release_own_presence(&self) {
        self.gate.add_permits(1);
    }

    fn attach_org_list(&mut self) {
        self.hub
            .apply_live_teams_event(LiveTeamsEvent::OrgChatAttached {
                account_id: self.work.clone(),
            });
    }
}

impl Drop for HeldOrgSession {
    fn drop(&mut self) {
        self.gate.add_permits(16);
    }
}

fn held_org_session(own_status: u16, own: &'static str) -> HeldOrgSession {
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
    hub.observe_session_health(&work, SessionHealth::Connected);
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let fake = HeldTeamsPresence {
        own_status,
        own,
        gate: Arc::clone(&gate),
    };
    let publisher = OrgPresencePublisher::with_transport(
        runtime.handle().clone(),
        move || fake.clone(),
        "8:orgid:me-guid",
    );
    let org_list = TeamsOrgLibraryChat::connected(
        work.clone(),
        vec![direct_summary(&work, "chat-ada", ContextKind::Work, 0)],
    )
    .with_presence_publisher(publisher);
    hub.set_live_teams_bridge(Box::new(FetchedOrgList(Some(org_list))));
    HeldOrgSession {
        hub,
        work,
        gate,
        _runtime: runtime,
    }
}

#[test]
fn the_org_list_attaches_while_teams_holds_the_own_presence_read() {
    let mut org = held_org_session(200, "Busy");

    let started = Instant::now();
    org.attach_org_list();

    assert!(started.elapsed() < Duration::from_secs(1));
    let listed: Vec<String> = org
        .hub
        .list_from_chat_provider(&org.work)
        .expect("Org list")
        .into_iter()
        .map(|chat| chat.id)
        .collect();
    assert_eq!(listed, vec!["chat-ada".to_string()]);
}

#[test]
fn the_tray_marks_the_own_org_presence_on_a_tick_after_teams_answers() {
    let mut org = held_org_session(200, "Busy");
    org.attach_org_list();
    org.hub.take_own_presence_reads();
    assert!(!presence_marks(&org.hub.tray_snapshot().menu).contains(&(PresenceStatus::Busy, true)));

    org.release_own_presence();

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        org.hub.take_own_presence_reads();
        if presence_marks(&org.hub.tray_snapshot().menu).contains(&(PresenceStatus::Busy, true)) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the own Presence never reached the tray"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_failed_own_presence_read_leaves_the_tray_unmarked_and_the_provider_attached() {
    let mut org = held_org_session(500, "Busy");
    org.attach_org_list();
    org.release_own_presence();

    let deadline = Instant::now() + Duration::from_secs(5);
    while !org.hub.take_own_presence_reads() {
        assert!(
            Instant::now() < deadline,
            "the own Presence read never finished"
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    assert!(org.hub.presence_from_provider(&org.work).is_err());
    assert_eq!(
        presence_marks(&org.hub.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, false),
            (PresenceStatus::Busy, false),
            (PresenceStatus::Away, false),
            (PresenceStatus::Offline, false),
        ]
    );
}
