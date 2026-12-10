//! A Teams **Session** start as begin / pending / take: the begin spawns Chromium and returns,
//! the wait for the DevTools page target runs in the background, a later take hands over the
//! finished start (spec `teams-session-start-off-the-ui`, ticket 01).

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use xbabel_core::{
    AccountId, ChromiumProfileLock, ContextKind, ProviderError, RecordingProcessSpawner,
    stage_partition_name,
};
use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager, TeamsSessionReadiness};
use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

/// Readiness that holds every wait until the test releases it.
#[derive(Default)]
struct HeldReadiness {
    inner: Mutex<HeldInner>,
    changed: Condvar,
}

#[derive(Default)]
struct HeldInner {
    calls: usize,
    outcome: Option<Result<(), ProviderError>>,
}

impl HeldReadiness {
    fn release(&self, outcome: Result<(), ProviderError>) {
        self.inner.lock().expect("held").outcome = Some(outcome);
        self.changed.notify_all();
    }

    fn calls(&self) -> usize {
        self.inner.lock().expect("held").calls
    }
}

impl TeamsSessionReadiness for HeldReadiness {
    fn wait_for_page(&self, _debug_port: u16, _timeout: Duration) -> Result<(), ProviderError> {
        let mut inner = self.inner.lock().expect("held");
        inner.calls += 1;
        self.changed.notify_all();
        loop {
            if let Some(outcome) = inner.outcome.clone() {
                return outcome;
            }
            inner = self.changed.wait(inner).expect("held");
        }
    }
}

struct Fixture {
    manager: TeamsSessionManager,
    spawner: RecordingProcessSpawner,
    readiness: Arc<HeldReadiness>,
    spec: TeamsSessionSpec,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let profiles: PathBuf = std::env::temp_dir().join(format!(
            "xbabel-session-start-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&profiles).expect("profiles");
        let spawner = RecordingProcessSpawner::with_binary("chromium-test");
        let readiness = Arc::new(HeldReadiness::default());
        let mut manager = TeamsSessionManager::with_runtime(
            profiles,
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawner.clone()),
            Duration::from_secs(5),
        );
        manager.set_readiness(readiness.clone());
        let account = AccountId("teams:org:7".into());
        let spec = TeamsSessionSpec {
            account_id: account.clone(),
            context: ContextKind::Work,
            kind: TeamsAccountKind::Org,
            partition_name: stage_partition_name(&account, ContextKind::Work),
        };
        Self {
            manager,
            spawner,
            readiness,
            spec,
        }
    }

    fn begin(&mut self) -> u16 {
        let spec = self.spec.clone();
        self.manager
            .begin_session_start(&spec, TeamsLaunchMode::Headless, spec.entry_url())
            .expect("begin")
    }
}

#[test]
fn a_begun_session_start_returns_while_readiness_holds() {
    let mut fixture = Fixture::new("held");

    let started = Instant::now();
    let port = fixture.begin();

    assert!(started.elapsed() < Duration::from_secs(1));
    let commands = fixture.spawner.commands();
    assert_eq!(commands.len(), 1);
    assert!(
        commands[0]
            .args
            .contains(&format!("--remote-debugging-port={port}"))
    );
    assert!(fixture.manager.take_session_starts().is_empty());
    fixture.readiness.release(Ok(()));
}
