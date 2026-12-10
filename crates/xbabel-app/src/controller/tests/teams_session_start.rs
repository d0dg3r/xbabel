//! The interactive **Hub** open begins every Teams **Account**'s windowless **Session** at once
//! and returns; the tick takes the finished starts (spec `teams-session-start-off-the-ui`,
//! ticket 02).

use super::*;
use std::collections::HashMap;
use std::sync::Condvar;
use std::time::{Duration, Instant};
use xbabel_core::{ChromiumProfileLock, ProcessCommand, ProviderError, RecordingProcessSpawner};
use xbabel_teams::session::{TeamsSessionManager, TeamsSessionReadiness};

/// Readiness that holds each wait until the test releases that DevTools port.
#[derive(Default)]
struct HeldReadiness {
    outcomes: Mutex<HashMap<u16, Result<(), ProviderError>>>,
    changed: Condvar,
}

impl HeldReadiness {
    fn release(&self, debug_port: u16, outcome: Result<(), ProviderError>) {
        self.outcomes
            .lock()
            .expect("held")
            .insert(debug_port, outcome);
        self.changed.notify_all();
    }
}

/// A wait the test never releases gives up after this, so a caller that waits on the UI side
/// fails the test instead of hanging it.
const HELD_AT_MOST: Duration = Duration::from_secs(2);

impl TeamsSessionReadiness for HeldReadiness {
    fn wait_for_page(&self, debug_port: u16, _timeout: Duration) -> Result<(), ProviderError> {
        let deadline = Instant::now() + HELD_AT_MOST;
        let mut outcomes = self.outcomes.lock().expect("held");
        loop {
            if let Some(outcome) = outcomes.get(&debug_port) {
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

struct ThreeAccountHub {
    hub: HubController,
    accounts: Vec<AccountId>,
    spawner: RecordingProcessSpawner,
    readiness: Arc<HeldReadiness>,
    _profiles: tempfile::TempDir,
}

impl ThreeAccountHub {
    fn new() -> Self {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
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
        let mut manager = TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawner.clone()),
            Duration::from_secs(5),
        );
        manager.set_readiness(readiness.clone());
        hub.attach_teams_runtime(manager);
        Self {
            hub,
            accounts,
            spawner,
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
        command
            .args
            .iter()
            .find_map(|arg| arg.strip_prefix("--remote-debugging-port="))
            .and_then(|port| port.parse().ok())
            .expect("debug port")
    }

    fn is_live(&self, account_id: &AccountId) -> bool {
        self.hub.teams_runtime().launch_mode(account_id).is_some()
            && self.hub.has_chat_provider(account_id)
    }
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
        assert!(!fixture.is_live(account_id), "{account_id:?} is not live yet");
    }
    for account_id in fixture.accounts.clone() {
        let port = fixture.port_of(&account_id);
        fixture.readiness.release(port, Ok(()));
    }
}
