//! A Hub with one running Teams Org **Session** whose page reader the test drives: it counts
//! its Graph token reads and health probes and answers what the test hands it, or holds. The
//! **Session** starts the way the interactive **Hub** open starts it, so it has a live port.

use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use xbabel_core::{
    ChromiumProfileLock, InMemorySecretStore, ProviderError, RecordingProcessSpawner, SecretStore,
};
use xbabel_teams::session::{
    TeamsLaunchMode, TeamsSessionManager, TeamsSessionPageReader, TeamsSessionProbe,
};

/// One kind of page read: counts its calls and answers what the test hands it; with no
/// answer it holds.
struct HeldReads<T> {
    calls: Arc<AtomicUsize>,
    answers: Mutex<mpsc::Receiver<T>>,
}

impl<T> HeldReads<T> {
    fn next(&self) -> Result<T, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let answers = self.answers.lock().expect("answers");
        answers
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| ProviderError::new("held"))
    }
}

struct FakePageReader {
    tokens: HeldReads<Option<String>>,
    probes: HeldReads<TeamsSessionProbe>,
}

impl TeamsSessionPageReader for FakePageReader {
    fn graph_token(&self, _devtools: u16) -> Result<Option<String>, ProviderError> {
        self.tokens.next()
    }

    fn probe(&self, _devtools: u16) -> Result<TeamsSessionProbe, ProviderError> {
        self.probes.next()
    }

    fn bring_to_front(&self, _devtools: u16) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// The test's end of the fake reader.
pub(super) struct PageReaderHandle {
    reads: Arc<AtomicUsize>,
    answers: mpsc::Sender<Option<String>>,
    probes: Arc<AtomicUsize>,
    probe_answers: mpsc::Sender<TeamsSessionProbe>,
}

impl PageReaderHandle {
    pub(super) fn answer(&self, token: Option<&str>) {
        self.answers
            .send(token.map(str::to_string))
            .expect("reader alive");
    }

    pub(super) fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }

    pub(super) fn answer_probe(&self, probe: TeamsSessionProbe) {
        self.probe_answers.send(probe).expect("reader alive");
    }

    pub(super) fn probes(&self) -> usize {
        self.probes.load(Ordering::SeqCst)
    }
}

/// Counts keyring writes.
struct CountingSecretStore {
    inner: InMemorySecretStore,
    writes: Arc<AtomicUsize>,
}

impl SecretStore for CountingSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, ProviderError> {
        self.inner.get_secret(key)
    }
    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), ProviderError> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        self.inner.set_secret(key, value)
    }
    fn delete_secret(&mut self, key: &str) -> Result<(), ProviderError> {
        self.inner.delete_secret(key)
    }
}

pub(super) struct RunningOrgSession {
    pub(super) hub: HubController,
    pub(super) account_id: AccountId,
    pub(super) reader: PageReaderHandle,
    pub(super) keyring_writes: Arc<AtomicUsize>,
    /// Config, store and Chromium profiles of this Hub: every file it writes.
    pub(super) root: tempfile::TempDir,
}

pub(super) fn running_org_session() -> RunningOrgSession {
    let keyring_writes = Arc::new(AtomicUsize::new(0));
    let secrets = CountingSecretStore {
        inner: InMemorySecretStore::default(),
        writes: keyring_writes.clone(),
    };
    let root = tempfile::tempdir().expect("hub root");
    let store = SqliteHubStore::open(&root.path().join("hub.sqlite")).expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(root.path().join("config.toml")),
        Box::new(store),
        Box::new(secrets),
    )
    .expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let spec = hub
        .teams_session_specs()
        .into_iter()
        .next()
        .expect("org spec");
    let mut manager = TeamsSessionManager::with_runtime(
        root.path().join("profiles"),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(RecordingProcessSpawner::with_binary("chromium-test")),
        Duration::ZERO,
    );
    let reads = Arc::new(AtomicUsize::new(0));
    let (answers_tx, answers_rx) = mpsc::channel();
    let probes = Arc::new(AtomicUsize::new(0));
    let (probe_answers_tx, probe_answers_rx) = mpsc::channel();
    manager.set_page_reader(Arc::new(FakePageReader {
        tokens: HeldReads {
            calls: reads.clone(),
            answers: Mutex::new(answers_rx),
        },
        probes: HeldReads {
            calls: probes.clone(),
            answers: Mutex::new(probe_answers_rx),
        },
    }));
    hub.attach_teams_runtime(manager);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    assert_eq!(
        hub.teams_runtime().launch_mode(&spec.account_id),
        Some(TeamsLaunchMode::Headless)
    );
    RunningOrgSession {
        hub,
        account_id: spec.account_id,
        reader: PageReaderHandle {
            reads,
            answers: answers_tx,
            probes,
            probe_answers: probe_answers_tx,
        },
        keyring_writes,
        root,
    }
}

pub(super) fn wait_until(mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}
