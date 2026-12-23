//! The interactive **Hub** open begins every Teams **Account**'s windowless **Session** at once
//! and returns; the tick takes the finished starts (spec `teams-session-start-off-the-ui`,
//! ticket 02). A Teams Org **Call** opens and closes its Teams window the same way (ticket 03),
//! and so do a borrowing **MeetingStage**, the sign-in window, Settings and Chats (ticket 04).

use super::*;
use crate::controller::session_lifecycle::{LiveTeamsBridge, TeamsProbeStatus};
use std::collections::HashMap;
use std::sync::Condvar;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use xbabel_core::{
    ChromiumProfileLock, ManagedProcess, ProcessCommand, ProcessSpawner, ProviderError,
    RecordingProcessSpawner,
};
use xbabel_teams::session::{
    TeamsLaunchMode, TeamsSessionManager, TeamsSessionPageReader, TeamsSessionProbe,
    TeamsSessionReadiness,
};

impl HubController {
    /// Takes every Teams **Session** start the interactive **Hub** open began, as the next
    /// ticks do. The test side waits for the background parts; the take itself never waits.
    pub(crate) fn finish_teams_session_starts(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            self.take_teams_session_starts();
            let Some(runtime) = self.teams_runtime.as_ref() else {
                return;
            };
            let pending = self
                .teams_session_specs()
                .iter()
                .any(|spec| runtime.session_start_pending(&spec.account_id));
            if !pending {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "a Teams Session start never finished"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// Readiness that holds each wait until the test releases that DevTools port.
#[derive(Default)]
struct HeldReadiness {
    outcomes: Mutex<HashMap<u16, Result<(), ProviderError>>>,
    changed: Condvar,
}

impl HeldReadiness {
    fn release(&self, devtools: u16, outcome: Result<(), ProviderError>) {
        self.outcomes
            .lock()
            .expect("held")
            .insert(devtools, outcome);
        self.changed.notify_all();
    }
}

/// A wait the test never releases gives up after this, so a caller that waits on the UI side
/// fails the test instead of hanging it.
const HELD_AT_MOST: Duration = Duration::from_secs(2);

impl TeamsSessionReadiness for HeldReadiness {
    fn wait_for_page(&self, devtools: u16, _timeout: Duration) -> Result<(), ProviderError> {
        let deadline = Instant::now() + HELD_AT_MOST;
        let mut outcomes = self.outcomes.lock().expect("held");
        loop {
            if let Some(outcome) = outcomes.get(&devtools) {
                return outcome.clone();
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(ProviderError::new("held readiness never released"));
            }
            outcomes = self.changed.wait_timeout(outcomes, left).expect("held").0;
        }
    }
}

/// The live Teams bridge: records each **Account** it was asked to connect.
#[derive(Clone, Default)]
struct RecordingBridge {
    attached: Arc<Mutex<Vec<AccountId>>>,
}

impl RecordingBridge {
    fn attached(&self) -> Vec<AccountId> {
        self.attached.lock().expect("bridge").clone()
    }
}

impl LiveTeamsBridge for RecordingBridge {
    fn attach_session(&mut self, spec: &TeamsSessionSpec, _port: u16) {
        self.attached
            .lock()
            .expect("bridge")
            .push(spec.account_id.clone());
    }
    fn persist_msal_key(&mut self, _account_id: &AccountId) {}
    fn detach_session(&mut self, _account_id: &AccountId) {}
}

/// A file the test puts into a Teams profile after the **HubBackup** was written, so a
/// restored profile no longer has it.
const BEFORE_RESTORE: &str = "before-restore";

/// Spawns like the recording spawner, counts the Chromium processes it was told to stop and
/// records the DevTools port of each and whether its profile still held [`BEFORE_RESTORE`].
struct StopCountingSpawner {
    inner: RecordingProcessSpawner,
    stops: Arc<AtomicUsize>,
    stopped_ports: Arc<Mutex<Vec<u16>>>,
    stopped_before_restore: Arc<Mutex<Vec<bool>>>,
}

struct StopCountingChild {
    inner: Box<dyn ManagedProcess>,
    stops: Arc<AtomicUsize>,
    devtools: Option<u16>,
    stopped_ports: Arc<Mutex<Vec<u16>>>,
    profile_dir: Option<std::path::PathBuf>,
    stopped_before_restore: Arc<Mutex<Vec<bool>>>,
}

impl ManagedProcess for StopCountingChild {
    fn try_exited(&mut self) -> bool {
        self.inner.try_exited()
    }

    fn stop(&mut self) {
        self.stops.fetch_add(1, Ordering::SeqCst);
        if let Some(port) = self.devtools {
            self.stopped_ports.lock().expect("stopped").push(port);
        }
        if let Some(dir) = &self.profile_dir {
            self.stopped_before_restore
                .lock()
                .expect("stopped")
                .push(dir.join(BEFORE_RESTORE).exists());
        }
        self.inner.stop();
    }
}

impl ProcessSpawner for StopCountingSpawner {
    fn chromium_binary(&self) -> Option<String> {
        self.inner.chromium_binary()
    }

    fn spawn(&self, command: &ProcessCommand) -> Result<Box<dyn ManagedProcess>, ProviderError> {
        Ok(Box::new(StopCountingChild {
            inner: self.inner.spawn(command)?,
            stops: Arc::clone(&self.stops),
            devtools: devtools_of(command),
            stopped_ports: Arc::clone(&self.stopped_ports),
            profile_dir: command
                .args
                .iter()
                .find_map(|arg| arg.strip_prefix("--user-data-dir="))
                .map(std::path::PathBuf::from),
            stopped_before_restore: Arc::clone(&self.stopped_before_restore),
        }))
    }
}

/// A page that tells which window was asked to come to the front, and refuses.
struct FrontRecordingPage(std::sync::mpsc::Sender<u16>);

impl TeamsSessionPageReader for FrontRecordingPage {
    fn graph_token(&self, _devtools: u16) -> Result<Option<String>, ProviderError> {
        Ok(None)
    }

    fn probe(&self, _devtools: u16) -> Result<TeamsSessionProbe, ProviderError> {
        Err(ProviderError::new("no probe in this test"))
    }

    fn bring_to_front(&self, devtools: u16) -> Result<(), ProviderError> {
        self.0.send(devtools).expect("test alive");
        Err(ProviderError::new("stays behind"))
    }
}

struct ThreeAccountHub {
    hub: HubController,
    bridge: RecordingBridge,
    accounts: Vec<AccountId>,
    spawner: RecordingProcessSpawner,
    stops: Arc<AtomicUsize>,
    stopped_ports: Arc<Mutex<Vec<u16>>>,
    stopped_before_restore: Arc<Mutex<Vec<bool>>>,
    readiness: Arc<HeldReadiness>,
    _profiles: tempfile::TempDir,
}

impl ThreeAccountHub {
    fn new() -> Self {
        let store = SqliteHubStore::open_in_memory().expect("store");
        Self::around(HubController::boot(HubConfig::default(), Box::new(store)).expect("boot"))
    }

    /// The same three **Account**s on a **Hub** with a config file in `dir`, so a **HubBackup**
    /// can be written next to it.
    fn with_config_dir(dir: &std::path::Path) -> Self {
        let store = SqliteHubStore::open_in_memory().expect("store");
        Self::around(
            HubController::boot_with_secrets(
                HubConfig::default(),
                Some(dir.join("config.toml")),
                Box::new(store),
                Box::new(xbabel_store::InMemorySecretStore::default()),
            )
            .expect("boot"),
        )
    }

    fn around(mut hub: HubController) -> Self {
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        hub.add_teams_account("Kunde", TeamsAccountKind::Org, ContextKind::Work)
            .expect("second org");
        hub.add_teams_account("Privat", TeamsAccountKind::Personal, ContextKind::Personal)
            .expect("personal");
        let accounts = hub
            .teams_session_specs()
            .into_iter()
            .map(|spec| spec.account_id)
            .collect();
        let profiles = tempfile::tempdir().expect("profiles");
        let spawner = RecordingProcessSpawner::with_binary("chromium-test");
        let readiness = Arc::new(HeldReadiness::default());
        let stops = Arc::new(AtomicUsize::new(0));
        let stopped_ports = Arc::new(Mutex::new(Vec::new()));
        let stopped_before_restore = Arc::new(Mutex::new(Vec::new()));
        let mut manager = TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(StopCountingSpawner {
                inner: spawner.clone(),
                stops: Arc::clone(&stops),
                stopped_ports: Arc::clone(&stopped_ports),
                stopped_before_restore: Arc::clone(&stopped_before_restore),
            }),
            Duration::from_secs(5),
        );
        manager.set_readiness(readiness.clone());
        hub.attach_teams_runtime(manager);
        let bridge = RecordingBridge::default();
        hub.set_live_teams_bridge(Box::new(bridge.clone()));
        Self {
            hub,
            bridge,
            accounts,
            spawner,
            stops,
            stopped_ports,
            stopped_before_restore,
            readiness,
            _profiles: profiles,
        }
    }

    /// The DevTools port the Chromium of this **Account** was spawned with.
    fn port_of(&self, account_id: &AccountId) -> u16 {
        let spec = self
            .hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
            .expect("spec");
        let command = self
            .spawner
            .commands()
            .into_iter()
            .rev()
            .find(|command| spawned_for(command, &spec.partition_name))
            .expect("spawned");
        devtools_of(&command).expect("devtools id")
    }

    fn release(&self, account_id: &AccountId) {
        self.readiness.release(self.port_of(account_id), Ok(()));
    }

    /// Ticks until this **Account** is live. The test side waits for the background part;
    /// the take on the tick never waits.
    fn tick_until_live(&mut self, account_id: &AccountId) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !self.is_live(account_id) {
            assert!(Instant::now() < deadline, "{account_id:?} never went live");
            std::thread::sleep(Duration::from_millis(5));
            self.hub.take_teams_session_starts();
        }
    }

    /// Ticks until this **Account** runs in `mode`. The test side waits for the background
    /// part; the take on the tick never waits.
    fn tick_until_running(&mut self, account_id: &AccountId, mode: TeamsLaunchMode) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while self.hub.teams_runtime().launch_mode(account_id) != Some(mode) {
            assert!(
                Instant::now() < deadline,
                "{account_id:?} never ran {mode:?}"
            );
            std::thread::sleep(Duration::from_millis(5));
            self.hub.take_teams_session_starts();
        }
    }

    /// The Org **Account** live and windowless, with a **Call** provider that connects at once.
    fn org_ready_to_call(&mut self) -> AccountId {
        self.hub.open_hub(HubOpenMode::Interactive);
        let org = self.accounts[0].clone();
        self.release(&org);
        self.tick_until_live(&org);
        self.hub.cached_conversations.push(chat_summary(
            "ada",
            &org.0,
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        ));
        self.hub.attach_call_provider(Box::new(FakeCall {
            account_id: org.clone(),
            state: None,
        }));
        org
    }

    /// The Org **Account** with its sign-in window up, and how many starts that took so far.
    fn org_at_the_sign_in(&mut self) -> (AccountId, usize) {
        self.hub.open_hub(HubOpenMode::Interactive);
        let org = self.accounts[0].clone();
        self.release(&org);
        self.tick_until_live(&org);
        self.hub
            .apply_teams_probe_status(&org, TeamsProbeStatus::NeedsSignIn);
        self.release(&org);
        self.tick_until_running(&org, TeamsLaunchMode::Visible);
        let spawned = self.spawner.commands().len();
        (org, spawned)
    }

    fn is_live(&self, account_id: &AccountId) -> bool {
        self.hub.teams_runtime().launch_mode(account_id).is_some()
            && self.hub.has_chat_provider(account_id)
    }
}

fn devtools_of(command: &ProcessCommand) -> Option<u16> {
    command.devtools
}

fn spawned_for(command: &ProcessCommand, partition: &str) -> bool {
    command
        .args
        .iter()
        .any(|arg| arg.starts_with("--user-data-dir=") && arg.contains(partition))
}

#[test]
fn hub_open_returns_with_every_teams_account_spawned_and_none_live() {
    let mut fixture = ThreeAccountHub::new();

    let started = Instant::now();
    fixture.hub.open_hub(HubOpenMode::Interactive);

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(fixture.spawner.commands().len(), 3);
    for account_id in &fixture.accounts {
        assert!(
            !fixture.is_live(account_id),
            "{account_id:?} is not live yet"
        );
    }
    for account_id in fixture.accounts.clone() {
        let port = fixture.port_of(&account_id);
        fixture.readiness.release(port, Ok(()));
    }
}

#[test]
fn each_released_teams_account_goes_live_on_the_tick_in_any_order() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    assert!(fixture.bridge.attached().is_empty());
    let [first, second, third] = <[AccountId; 3]>::try_from(fixture.accounts.clone()).expect("3");

    fixture.release(&third);
    fixture.tick_until_live(&third);
    assert!(!fixture.is_live(&first) && !fixture.is_live(&second));

    fixture.release(&first);
    fixture.tick_until_live(&first);
    assert!(!fixture.is_live(&second));

    fixture.release(&second);
    fixture.tick_until_live(&second);

    assert_eq!(fixture.bridge.attached(), vec![third, first, second]);
}

#[test]
fn a_pending_teams_account_shows_teams_starting_until_its_start_is_taken() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let account_id = fixture.accounts[0].clone();
    fixture
        .hub
        .set_interface_language(InterfaceLanguage::German)
        .expect("german");
    assert_eq!(
        fixture.hub.teams_session_state(&account_id),
        "Teams startet…"
    );
    fixture
        .hub
        .set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(
        fixture.hub.teams_session_state(&account_id),
        "Teams is starting…"
    );

    fixture.release(&account_id);
    fixture.tick_until_live(&account_id);
    fixture
        .hub
        .set_interface_language(InterfaceLanguage::German)
        .expect("german");

    assert_eq!(
        fixture.hub.teams_session_state(&account_id),
        "Aktiv (ohne Fenster)"
    );
}

#[test]
fn a_teams_start_whose_chromium_exited_shows_its_notice_and_the_others_go_live() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let [first, second, third] = <[AccountId; 3]>::try_from(fixture.accounts.clone()).expect("3");
    fixture.spawner.mark_latest_exited();

    fixture.readiness.release(
        fixture.port_of(&third),
        Err(ProviderError::new("kein CDP page target gefunden")),
    );
    fixture.release(&first);
    fixture.release(&second);
    fixture.tick_until_live(&first);
    fixture.tick_until_live(&second);
    let deadline = Instant::now() + Duration::from_secs(5);
    while fixture.hub.teams_start_status(&third).is_none() {
        assert!(
            Instant::now() < deadline,
            "the failed start was never taken"
        );
        std::thread::sleep(Duration::from_millis(5));
        fixture.hub.take_teams_session_starts();
    }

    assert_eq!(
        fixture.hub.teams_session_state(&third),
        "kein CDP page target gefunden"
    );
    assert!(!fixture.is_live(&third));
    assert!(!fixture.hub.has_chat_provider(&third));
}

#[test]
fn closing_the_hub_stops_pending_teams_starts_without_waiting_for_readiness() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let ThreeAccountHub { hub, stops, .. } = fixture;

    let started = Instant::now();
    drop(hub);

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(stops.load(Ordering::SeqCst), 3);
}

#[test]
fn a_teams_org_call_returns_while_its_window_starts_and_the_window_arrives_on_a_tick() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.org_ready_to_call();

    let started = Instant::now();
    fixture.hub.place_call("ada").expect("call");

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(fixture.hub.session_use(&org), SessionUse::InCall);
    assert_eq!(
        fixture.hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);
    assert_eq!(fixture.hub.session_use(&org), SessionUse::InCall);
}

#[test]
fn ending_a_teams_org_call_returns_while_the_windowless_session_starts() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.org_ready_to_call();
    fixture.hub.place_call("ada").expect("call");
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);

    let started = Instant::now();
    fixture.hub.hangup_call(&org).expect("hangup");

    assert!(started.elapsed() < Duration::from_secs(1));
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Headless);
}

#[test]
fn a_teams_org_call_started_and_ended_before_either_restart_ends_windowless() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.org_ready_to_call();
    fixture.hub.place_call("ada").expect("call");
    let visible_port = fixture.port_of(&org);
    fixture.hub.hangup_call(&org).expect("hangup");

    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Headless);
    fixture.readiness.release(visible_port, Ok(()));
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(5));
        fixture.hub.take_teams_session_starts();
    }

    assert_eq!(
        fixture.hub.teams_runtime().launch_mode(&org),
        Some(TeamsLaunchMode::Headless)
    );
    assert!(
        fixture
            .stopped_ports
            .lock()
            .expect("stopped")
            .contains(&visible_port)
    );
}

/// A Teams Personal **Call** provider whose page can dial an audio **Call**.
struct AudioReadyCall(FakeCall);

impl CallProvider for AudioReadyCall {
    fn account_id(&self) -> &AccountId {
        self.0.account_id()
    }
    fn call_state(&self) -> Option<CallState> {
        self.0.call_state()
    }
    fn audio_call_ready(&self) -> bool {
        true
    }
    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.0.place_call(conversation_id)
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        self.0.answer()
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        self.0.reject()
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.0.hangup()
    }
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.0.set_muted(muted)
    }
}

#[test]
fn a_teams_personal_call_stays_windowless_and_begins_no_restart() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let personal = fixture.accounts[2].clone();
    fixture.release(&personal);
    fixture.tick_until_live(&personal);
    fixture.hub.cached_conversations.push(chat_summary(
        "bea",
        &personal.0,
        ContextKind::Personal,
        ConversationKind::Direct,
        "Bea",
        0,
        "hi",
    ));
    fixture
        .hub
        .attach_call_provider(Box::new(AudioReadyCall(FakeCall {
            account_id: personal.clone(),
            state: None,
        })));
    let spawned_before = fixture.spawner.commands().len();

    fixture.hub.place_call("bea").expect("call");

    assert_eq!(fixture.hub.session_use(&personal), SessionUse::InCall);
    assert_eq!(fixture.spawner.commands().len(), spawned_before);
    assert_eq!(
        fixture.hub.teams_runtime().launch_mode(&personal),
        Some(TeamsLaunchMode::Headless)
    );
}

/// A Teams meeting of this **Account** on the calendar, id `meet`.
fn teams_meeting(account_id: AccountId) -> UnifiedEvent {
    UnifiedEvent {
        id: "meet".into(),
        title: "Teams".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        source_accounts: vec![account_id],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.microsoft.com/l/meetup-join/abc".into(),
        }],
        ..UnifiedEvent::default()
    }
}

impl ThreeAccountHub {
    /// The Personal **Account** live and windowless, with a Teams meeting on the calendar.
    fn personal_with_a_meeting(&mut self) -> AccountId {
        self.hub.open_hub(HubOpenMode::Interactive);
        let personal = self.accounts[2].clone();
        self.release(&personal);
        self.tick_until_live(&personal);
        self.hub.cached_events.push(teams_meeting(personal.clone()));
        personal
    }
}

#[test]
fn joining_a_teams_meeting_returns_while_the_borrowed_window_starts() {
    let mut fixture = ThreeAccountHub::new();
    let personal = fixture.personal_with_a_meeting();

    let started = Instant::now();
    fixture.hub.join_event_meeting("meet", 11).expect("borrow");

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(
        fixture.hub.session_use(&personal),
        SessionUse::BorrowedByMeeting
    );
    fixture.release(&personal);
    fixture.tick_until_running(&personal, TeamsLaunchMode::Visible);
    assert!(fixture.hub.active_stage().is_some());
}

#[test]
fn leaving_a_borrowed_teams_meeting_returns_while_the_windowless_session_starts() {
    let mut fixture = ThreeAccountHub::new();
    let personal = fixture.personal_with_a_meeting();
    fixture.hub.join_event_meeting("meet", 11).expect("borrow");
    fixture.release(&personal);
    fixture.tick_until_running(&personal, TeamsLaunchMode::Visible);

    let started = Instant::now();
    fixture.hub.leave_stage().expect("leave");

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(fixture.hub.session_use(&personal), SessionUse::TeamsClient);
    fixture.release(&personal);
    fixture.tick_until_running(&personal, TeamsLaunchMode::Headless);
}

#[test]
fn a_sign_in_window_returns_while_it_starts_and_arrives_on_a_tick() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let org = fixture.accounts[0].clone();
    fixture.release(&org);
    fixture.tick_until_live(&org);

    let started = Instant::now();
    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::NeedsSignIn);

    assert!(started.elapsed() < Duration::from_secs(1));
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);
}

#[test]
fn a_connected_sign_in_window_returns_while_the_windowless_session_starts() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let org = fixture.accounts[0].clone();
    fixture.release(&org);
    fixture.tick_until_live(&org);
    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::NeedsSignIn);
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);

    let started = Instant::now();
    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::Connected);

    assert!(started.elapsed() < Duration::from_secs(1));
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Headless);
}

#[test]
fn the_teams_window_from_settings_returns_while_it_starts_and_arrives_on_a_tick() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let org = fixture.accounts[0].clone();
    fixture.release(&org);
    fixture.tick_until_live(&org);

    let started = Instant::now();
    fixture.hub.open_teams_window_from_settings(&org);

    assert!(started.elapsed() < Duration::from_secs(1));
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);
}

#[test]
fn the_teams_window_from_chats_returns_while_it_starts_and_arrives_on_a_tick() {
    let mut fixture = ThreeAccountHub::new();
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let org = fixture.accounts[0].clone();
    fixture.release(&org);
    fixture.tick_until_live(&org);
    fixture.hub.stop_teams_account(&org);

    let started = Instant::now();
    fixture.hub.open_teams_window_from_chats_or_calls(&org);

    assert!(started.elapsed() < Duration::from_secs(1));
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);
}

#[test]
fn the_start_control_keeps_the_open_sign_in_window() {
    let mut fixture = ThreeAccountHub::new();
    let (org, spawned) = fixture.org_at_the_sign_in();
    let stopped = fixture.stops.load(Ordering::SeqCst);
    assert!(fixture.hub.chats_and_calls_offer_start_control(&org));

    fixture.hub.open_teams_window_from_chats_or_calls(&org);

    assert_eq!(fixture.spawner.commands().len(), spawned);
    assert_eq!(fixture.stops.load(Ordering::SeqCst), stopped);
}

#[test]
fn the_start_control_keeps_a_window_that_is_still_starting() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.accounts[0].clone();
    fixture.hub.open_teams_window_from_chats_or_calls(&org);
    let spawned = fixture.spawner.commands().len();

    fixture.hub.open_teams_window_from_chats_or_calls(&org);

    assert_eq!(fixture.spawner.commands().len(), spawned);
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);
}

#[test]
fn settings_keeps_the_open_sign_in_window_and_it_stays_after_the_sign_in() {
    let mut fixture = ThreeAccountHub::new();
    let (org, spawned) = fixture.org_at_the_sign_in();
    let stopped = fixture.stops.load(Ordering::SeqCst);

    fixture.hub.open_teams_window_from_settings(&org);
    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::Connected);

    assert_eq!(fixture.spawner.commands().len(), spawned);
    assert_eq!(fixture.stops.load(Ordering::SeqCst), stopped);
}

/// The window of the start control is not a remembered one: the next probe finds the sign-in
/// page in it and must not start it again under the typing user.
#[test]
fn a_probe_that_needs_a_sign_in_keeps_the_window_the_start_control_opened() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.accounts[0].clone();
    fixture.hub.open_teams_window_from_chats_or_calls(&org);
    fixture.release(&org);
    fixture.tick_until_live(&org);
    let spawned = fixture.spawner.commands().len();

    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::NeedsSignIn);

    assert_eq!(fixture.spawner.commands().len(), spawned);
    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::Connected);
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Headless);
}

#[test]
fn the_start_control_brings_the_open_sign_in_window_to_the_front() {
    let mut fixture = ThreeAccountHub::new();
    let (sender, fronted) = std::sync::mpsc::channel();
    fixture
        .hub
        .teams_runtime_mut()
        .set_page_reader(Arc::new(FrontRecordingPage(sender)));
    let (org, _) = fixture.org_at_the_sign_in();

    fixture.hub.open_teams_window_from_chats_or_calls(&org);

    let asked = fronted.recv_timeout(Duration::from_secs(5));
    assert_eq!(asked, Ok(fixture.port_of(&org)));
    fixture.hub.take_teams_session_starts();
    assert_eq!(fixture.hub.teams_start_status(&org), None);
}

#[test]
fn settings_brings_the_open_sign_in_window_to_the_front() {
    let mut fixture = ThreeAccountHub::new();
    let (sender, fronted) = std::sync::mpsc::channel();
    fixture
        .hub
        .teams_runtime_mut()
        .set_page_reader(Arc::new(FrontRecordingPage(sender)));
    let (org, _) = fixture.org_at_the_sign_in();

    fixture.hub.open_teams_window_from_settings(&org);

    let asked = fronted.recv_timeout(Duration::from_secs(5));
    assert_eq!(asked, Ok(fixture.port_of(&org)));
    fixture.hub.take_teams_session_starts();
    assert_eq!(fixture.hub.teams_start_status(&org), None);
}

/// The round that notices a closed window comes every 15 seconds; the click must not wait for it.
#[test]
fn the_start_control_opens_a_new_window_after_the_user_closed_the_sign_in_window() {
    let mut fixture = ThreeAccountHub::new();
    let (org, spawned) = fixture.org_at_the_sign_in();
    fixture.spawner.mark_latest_exited();

    fixture.hub.open_teams_window_from_chats_or_calls(&org);

    assert_eq!(fixture.spawner.commands().len(), spawned + 1);
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);
}

/// The chats give up while the user still types; the finished sign-in connects them in the
/// same window.
#[test]
fn a_sign_in_that_took_long_connects_the_chats_without_a_new_window() {
    let mut fixture = ThreeAccountHub::new();
    let (org, spawned) = fixture.org_at_the_sign_in();
    fixture.hub.open_teams_window_from_settings(&org);
    fixture
        .hub
        .apply_live_teams_event(LiveTeamsEvent::SessionFailed {
            account_id: org.clone(),
            message: "sign in in the browser window".into(),
        });
    let attached = fixture.bridge.attached().len();

    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::Connected);

    assert_eq!(fixture.bridge.attached()[attached..], [org]);
    assert_eq!(fixture.spawner.commands().len(), spawned);
}

#[test]
fn a_probe_that_newly_needs_a_sign_in_brings_the_kept_window_to_the_front() {
    let mut fixture = ThreeAccountHub::new();
    let (sender, fronted) = std::sync::mpsc::channel();
    fixture
        .hub
        .teams_runtime_mut()
        .set_page_reader(Arc::new(FrontRecordingPage(sender)));
    let org = fixture.accounts[0].clone();
    fixture.hub.open_teams_window_from_chats_or_calls(&org);
    fixture.release(&org);
    fixture.tick_until_live(&org);

    for _ in 0..2 {
        fixture
            .hub
            .apply_teams_probe_status(&org, TeamsProbeStatus::NeedsSignIn);
    }

    let asked = fronted.recv_timeout(Duration::from_secs(5));
    assert_eq!(asked, Ok(fixture.port_of(&org)));
    let again = fronted.recv_timeout(Duration::from_millis(200));
    assert!(again.is_err(), "only once per expired sign-in");
}

#[test]
fn a_probe_that_needs_a_sign_in_leaves_a_window_the_user_just_closed_closed() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.accounts[0].clone();
    fixture.hub.open_teams_window_from_chats_or_calls(&org);
    fixture.release(&org);
    fixture.tick_until_live(&org);
    let spawned = fixture.spawner.commands().len();
    fixture.spawner.mark_latest_exited();

    fixture
        .hub
        .apply_teams_probe_status(&org, TeamsProbeStatus::NeedsSignIn);
    fixture.hub.reconcile_teams_processes();

    assert_eq!(fixture.spawner.commands().len(), spawned);
    assert_eq!(fixture.hub.session_use(&org), SessionUse::Down);
}

/// A restart would end the meeting and lose the half-finished sign-in.
#[test]
fn a_probe_that_needs_a_sign_in_keeps_the_borrowed_meeting_window() {
    let mut fixture = ThreeAccountHub::new();
    let account = fixture.personal_with_a_meeting();
    fixture.hub.join_event_meeting("meet", 11).expect("borrow");
    fixture.release(&account);
    fixture.tick_until_running(&account, TeamsLaunchMode::Visible);
    let spawned = fixture.spawner.commands().len();

    fixture
        .hub
        .apply_teams_probe_status(&account, TeamsProbeStatus::NeedsSignIn);
    fixture.hub.open_teams_window_from_settings(&account);

    assert_eq!(fixture.spawner.commands().len(), spawned);
    assert!(fixture.hub.teams_meeting_window(&account));
}

#[test]
fn a_chat_failure_on_the_stopped_chromium_does_not_replace_a_pending_restart() {
    let mut fixture = ThreeAccountHub::new();
    let personal = fixture.personal_with_a_meeting();
    fixture.hub.join_event_meeting("meet", 11).expect("borrow");
    fixture.release(&personal);
    fixture.tick_until_running(&personal, TeamsLaunchMode::Visible);
    fixture.hub.leave_stage().expect("leave");
    let spawned = fixture.spawner.commands().len();

    fixture
        .hub
        .note_teams_chat_token_failure(&personal, "no browser on 127.0.0.1:9222");

    assert_eq!(fixture.spawner.commands().len(), spawned);
    fixture.release(&personal);
    fixture.tick_until_running(&personal, TeamsLaunchMode::Headless);
}

#[test]
fn the_shell_launch_returns_while_it_starts_and_the_started_notice_follows_the_take() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.accounts[0].clone();
    let partition = fixture
        .hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.account_id == org)
        .expect("spec")
        .partition_name;

    let started = Instant::now();
    fixture
        .hub
        .launch_teams_session(&org, TeamsLaunchMode::Visible)
        .expect("begun");

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(fixture.hub.take_teams_launch_notice(), None);
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);
    let notice = fixture.hub.take_teams_launch_notice().expect("notice");
    assert!(
        notice.starts_with(&format!("Teams-Session «{partition}» gestartet (")),
        "{notice}"
    );
}

#[test]
fn creating_a_hub_backup_returns_while_the_paused_teams_accounts_start_again() {
    let config_dir = tempfile::tempdir().expect("config dir");
    let mut fixture = ThreeAccountHub::with_config_dir(config_dir.path());
    fixture.hub.open_hub(HubOpenMode::Interactive);
    for account_id in fixture.accounts.clone() {
        fixture.release(&account_id);
        fixture.tick_until_live(&account_id);
    }
    let spawned = fixture.spawner.commands().len();

    let started = Instant::now();
    fixture
        .hub
        .create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(fixture.spawner.commands().len(), spawned + 3);
    for account_id in fixture.accounts.clone() {
        assert_eq!(fixture.hub.teams_runtime().launch_mode(&account_id), None);
        fixture.release(&account_id);
        fixture.tick_until_running(&account_id, TeamsLaunchMode::Headless);
    }
}

#[test]
fn a_shell_launch_replaced_by_another_begin_shows_no_started_notice() {
    let mut fixture = ThreeAccountHub::new();
    let org = fixture.accounts[0].clone();
    fixture
        .hub
        .launch_teams_session(&org, TeamsLaunchMode::Headless)
        .expect("begun");

    fixture.hub.open_teams_window_from_settings(&org);
    fixture.release(&org);
    fixture.tick_until_running(&org, TeamsLaunchMode::Visible);

    assert_eq!(fixture.hub.take_teams_launch_notice(), None);
}

#[test]
fn a_cancelled_teams_start_shows_its_failure_notice_in_english() {
    let mut fixture = ThreeAccountHub::new();
    fixture
        .hub
        .set_interface_language(InterfaceLanguage::English)
        .expect("english");

    let notice = fixture
        .hub
        .teams_start_failure_notice(xbabel_teams::session::TEAMS_START_CANCELLED);

    assert_eq!(notice, "Teams failed to start: Teams start was cancelled");
}

#[test]
fn creating_a_hub_backup_stops_pending_teams_starts_and_begins_them_again() {
    let config_dir = tempfile::tempdir().expect("config dir");
    let mut fixture = ThreeAccountHub::with_config_dir(config_dir.path());
    fixture.hub.open_hub(HubOpenMode::Interactive);
    let spawned = fixture.spawner.commands().len();

    fixture
        .hub
        .create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");

    assert_eq!(fixture.stops.load(Ordering::SeqCst), 3);
    assert_eq!(fixture.spawner.commands().len(), spawned + 3);
    for account_id in fixture.accounts.clone() {
        fixture.release(&account_id);
        fixture.tick_until_running(&account_id, TeamsLaunchMode::Headless);
    }
}

#[test]
fn restoring_a_hub_backup_stops_pending_teams_starts_before_replacing_profiles() {
    let config_dir = tempfile::tempdir().expect("config dir");
    let mut fixture = ThreeAccountHub::with_config_dir(config_dir.path());
    fixture
        .hub
        .create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    fixture.hub.open_hub(HubOpenMode::Interactive);
    for spec in fixture.hub.teams_session_specs() {
        let profile = fixture.hub.teams_runtime().profile_dir(&spec);
        std::fs::create_dir_all(&profile).expect("profile");
        std::fs::write(profile.join(BEFORE_RESTORE), b"x").expect("marker");
    }
    fixture
        .hub
        .begin_hub_backup_import_from_list("Reise", "correct horse")
        .expect("unseal");

    fixture.hub.confirm_hub_backup_import().expect("confirm");

    let stopped = fixture
        .stopped_before_restore
        .lock()
        .expect("stopped")
        .clone();
    assert_eq!(stopped, vec![true; 3]);
    for account_id in fixture.accounts.clone() {
        fixture.release(&account_id);
        fixture.tick_until_live(&account_id);
    }
}

struct KillOnDrop(std::process::Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// An earlier Chromium of the profile that ignores `SIGTERM`, so a start of that profile defers
/// its spawn to a background part that clears it for the full orphan wait.
fn leftover_chromium_ignoring_term(profile: &std::path::Path) -> KillOnDrop {
    let script = format!(
        "trap '' TERM; exec -a 'chromium --user-data-dir={}' sleep 60",
        profile.display()
    );
    let child = std::process::Command::new("bash")
        .arg("-c")
        .arg(script)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("leftover chromium");
    let leftover = KillOnDrop(child);
    // `exec` renames the process only after the `trap`, so the new name means it ignores `SIGTERM`.
    let deadline = Instant::now() + Duration::from_secs(10);
    let cmdline = format!("/proc/{}/cmdline", leftover.0.id());
    while !std::fs::read(&cmdline).is_ok_and(|name| name.starts_with(b"chromium ")) {
        assert!(Instant::now() < deadline, "leftover chromium did not start");
        std::thread::sleep(Duration::from_millis(5));
    }
    leftover
}

#[test]
fn restoring_a_hub_backup_waits_while_a_stopped_teams_start_may_still_spawn_on_its_profile() {
    let config_dir = tempfile::tempdir().expect("config dir");
    let mut fixture = ThreeAccountHub::with_config_dir(config_dir.path());
    fixture
        .hub
        .create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let org_spec = fixture.hub.teams_session_specs().remove(0);
    let profile = fixture.hub.teams_runtime().profile_dir(&org_spec);
    std::fs::create_dir_all(&profile).expect("profile");
    std::fs::write(profile.join(BEFORE_RESTORE), b"x").expect("marker");
    let _leftover = leftover_chromium_ignoring_term(&profile);
    // Unsealing is slow on a busy machine; the start clears its profile for two seconds only.
    fixture
        .hub
        .begin_hub_backup_import_from_list("Reise", "correct horse")
        .expect("unseal");
    fixture.hub.open_hub(HubOpenMode::Interactive);

    let started = Instant::now();
    let refused = fixture.hub.confirm_hub_backup_import();

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(
        refused.expect_err("refused").to_string(),
        fixture
            .hub
            .settings_hub_backup_import_teams_still_stopping()
    );
    assert!(profile.join(BEFORE_RESTORE).exists());
    assert!(
        fixture
            .hub
            .hub_backup_accounts_that_will_disappear()
            .is_some()
    );
}
