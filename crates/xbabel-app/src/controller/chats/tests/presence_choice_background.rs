//! A tray Presence choice shows at once and is published in the background (ticket 03).

use super::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use xbabel_core::{PresenceStatus, SessionHealth, TrayMenuRow};
use xbabel_teams::org_presence::{OrgPresencePublisher, TeamsOrgLibraryPresence};
use xbabel_teams::teams_engine::chatsvc;
use xbabel_teams::teams_engine::session::{ApiResponse, Request, Scope};

/// Teams answers each forced availability only after the test lets that choice go.
/// The HTTP status per choice decides whether Teams accepts it.
#[derive(Clone)]
struct HeldChoices {
    answers: Arc<HashMap<&'static str, (u16, Arc<tokio::sync::Semaphore>)>>,
    answered: Arc<AtomicUsize>,
}

impl chatsvc::cards::CardTransport for HeldChoices {
    async fn send(&self, request: Request, _scope: Scope) -> chatsvc::Result<ApiResponse> {
        let availability = request
            .body
            .as_ref()
            .and_then(|body| body["availability"].as_str())
            .unwrap_or_default()
            .to_string();
        let (status, gate) = self
            .answers
            .get(availability.as_str())
            .cloned()
            .unwrap_or_else(|| (500, Arc::new(tokio::sync::Semaphore::new(1))));
        let _answer = gate.acquire().await.expect("gate open");
        self.answered.fetch_add(1, Ordering::SeqCst);
        Ok(ApiResponse {
            status,
            body: serde_json::Value::Null,
            retry_after: None,
        })
    }
}

/// One publishing Org Account whose Teams holds every choice until the test releases it.
struct HeldAccount {
    gates: HashMap<&'static str, Arc<tokio::sync::Semaphore>>,
    answered: Arc<AtomicUsize>,
}

impl HeldAccount {
    fn release(&self, availability: &str) {
        self.gates[availability].add_permits(1);
    }

    fn answered(&self) -> usize {
        self.answered.load(Ordering::SeqCst)
    }
}

impl Drop for HeldAccount {
    fn drop(&mut self) {
        for gate in self.gates.values() {
            gate.add_permits(16);
        }
    }
}

struct HeldTray {
    hub: HubController,
    accounts: Vec<HeldAccount>,
    _runtime: tokio::runtime::Runtime,
}

impl HeldTray {
    fn choose(&mut self, status: PresenceStatus) {
        self.hub
            .choose_tray_row(&TrayMenuRow::PresenceChoice { status })
            .expect("pick");
    }

    fn marked(&self) -> Vec<PresenceStatus> {
        presence_marks(&self.hub.tray_snapshot().menu)
            .into_iter()
            .filter(|(_, marked)| *marked)
            .map(|(status, _)| status)
            .collect()
    }

    fn notice(&self) -> Option<String> {
        self.hub
            .chat_error()
            .map(|error| self.hub.settings_shown_message(error))
    }

    /// Ticks until the Hub settled the current choice.
    fn tick_until_the_choice_settles(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !self.hub.take_presence_choice_answers() {
            assert!(Instant::now() < deadline, "the answers never landed");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// How Teams answers one forced availability: `(availability, HTTP status)`.
type ChoiceAnswer = (&'static str, u16);

/// Publishing Org Accounts, each `(name, own Presence, answers)`.
fn held_tray(accounts: &[(&str, PresenceStatus, &[ChoiceAnswer])]) -> HeldTray {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let mut held = Vec::new();
    for (name, own, answers) in accounts {
        let account_id = AccountId(name.to_lowercase());
        hub.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: (*name).into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        let gates: HashMap<&'static str, Arc<tokio::sync::Semaphore>> = answers
            .iter()
            .map(|(availability, _)| (*availability, Arc::new(tokio::sync::Semaphore::new(0))))
            .collect();
        let fake = HeldChoices {
            answers: Arc::new(
                answers
                    .iter()
                    .map(|(availability, status)| {
                        (*availability, (*status, Arc::clone(&gates[availability])))
                    })
                    .collect(),
            ),
            answered: Arc::new(AtomicUsize::new(0)),
        };
        let answered = Arc::clone(&fake.answered);
        let publisher = OrgPresencePublisher::with_transport(
            runtime.handle().clone(),
            move || fake.clone(),
            "8:orgid:me-guid",
        );
        hub.attach_org_library_presence(
            TeamsOrgLibraryPresence::connected(account_id.clone(), *own).with_publisher(publisher),
        );
        hub.observe_session_health(&account_id, SessionHealth::Connected);
        held.push(HeldAccount { gates, answered });
    }
    HeldTray {
        hub,
        accounts: held,
        _runtime: runtime,
    }
}

#[test]
fn a_tray_choice_shows_at_once_while_teams_holds_the_publish() {
    let mut tray = held_tray(&[("Arbeit", PresenceStatus::Available, &[("Busy", 200)])]);

    let started = Instant::now();
    tray.choose(PresenceStatus::Busy);

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(tray.marked(), vec![PresenceStatus::Busy]);
}

#[test]
fn every_account_rejecting_clears_the_choice_and_shows_the_notice_after_the_answers_land() {
    let mut tray = held_tray(&[
        ("Arbeit", PresenceStatus::Available, &[("Busy", 500)]),
        ("Privat", PresenceStatus::Available, &[("Busy", 500)]),
    ]);
    tray.choose(PresenceStatus::Busy);
    tray.hub.take_presence_choice_answers();
    assert_eq!(tray.notice(), None);

    tray.accounts[0].release("Busy");
    tray.accounts[1].release("Busy");
    tray.tick_until_the_choice_settles();

    assert_eq!(tray.marked(), vec![PresenceStatus::Available]);
    assert_eq!(
        tray.notice().as_deref(),
        Some("Erreichbarkeit für «Arbeit» und «Privat» fehlgeschlagen")
    );
}

#[test]
fn one_account_accepting_keeps_the_choice_and_the_notice_names_the_rejecting_account() {
    let mut tray = held_tray(&[
        ("Arbeit", PresenceStatus::Available, &[("Away", 200)]),
        ("Privat", PresenceStatus::Available, &[("Away", 500)]),
    ]);
    tray.choose(PresenceStatus::Away);

    tray.accounts[0].release("Away");
    tray.accounts[1].release("Away");
    tray.tick_until_the_choice_settles();

    assert_eq!(tray.marked(), vec![PresenceStatus::Away]);
    assert_eq!(
        tray.notice().as_deref(),
        Some("Erreichbarkeit für «Privat» fehlgeschlagen")
    );
}

#[test]
fn the_late_answer_of_an_older_choice_changes_neither_the_choice_nor_the_notice() {
    let mut tray = held_tray(&[(
        "Arbeit",
        PresenceStatus::Available,
        &[("Busy", 500), ("Away", 200)],
    )]);
    tray.choose(PresenceStatus::Busy);
    tray.choose(PresenceStatus::Away);

    tray.accounts[0].release("Busy");
    let deadline = Instant::now() + Duration::from_secs(5);
    while tray.accounts[0].answered() < 1 {
        assert!(
            Instant::now() < deadline,
            "Teams never answered the first choice"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(20));
    tray.hub.take_presence_choice_answers();

    assert_eq!(tray.marked(), vec![PresenceStatus::Away]);
    assert_eq!(tray.notice(), None);
}

#[test]
fn the_notice_names_the_rejecting_accounts_in_account_order_whichever_answers_first() {
    let mut tray = held_tray(&[
        ("Arbeit", PresenceStatus::Available, &[("Busy", 500)]),
        ("Privat", PresenceStatus::Available, &[("Busy", 500)]),
    ]);
    tray.choose(PresenceStatus::Busy);
    tray.accounts[1].release("Busy");
    let deadline = Instant::now() + Duration::from_secs(5);
    while tray.accounts[1].answered() < 1 {
        assert!(Instant::now() < deadline, "«Privat» never answered");
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(20));
    tray.hub.take_presence_choice_answers();

    tray.accounts[0].release("Busy");
    tray.tick_until_the_choice_settles();

    assert_eq!(
        tray.notice().as_deref(),
        Some("Erreichbarkeit für «Arbeit» und «Privat» fehlgeschlagen")
    );
}

#[test]
fn a_choice_whose_every_publishing_account_was_removed_before_answering_is_cleared() {
    let mut tray = held_tray(&[
        ("Arbeit", PresenceStatus::Available, &[("Busy", 200)]),
        ("Privat", PresenceStatus::Available, &[]),
    ]);
    let privat = AccountId("privat".into());
    tray.hub
        .observe_session_health(&privat, SessionHealth::Offline);
    tray.choose(PresenceStatus::Busy);

    tray.hub
        .remove_account(&AccountId("arbeit".into()))
        .expect("remove");
    tray.tick_until_the_choice_settles();
    tray.hub
        .observe_session_health(&privat, SessionHealth::Connected);

    assert_eq!(tray.marked(), vec![PresenceStatus::Available]);
    assert_eq!(tray.notice(), None);
}
