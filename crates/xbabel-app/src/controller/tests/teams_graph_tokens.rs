//! The Graph access token read of the 15-second round runs off the tick (ticket 01).

use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use xbabel_core::{
    ChromiumProfileLock, InMemorySecretStore, ProviderError, RecordingProcessSpawner, SecretStore,
    outlook_graph_secret_key,
};
use xbabel_teams::session::{
    TeamsLaunchMode, TeamsSessionManager, TeamsSessionPageReader, TeamsSessionProbe,
};

/// Counts its token reads and answers what the test hands it; with no answer it holds.
struct FakePageReader {
    reads: Arc<AtomicUsize>,
    answers: Mutex<mpsc::Receiver<Option<String>>>,
}

impl TeamsSessionPageReader for FakePageReader {
    fn graph_token(&self, _debug_port: u16) -> Result<Option<String>, ProviderError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let answers = self.answers.lock().expect("answers");
        answers
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| ProviderError::new("held"))
    }

    fn probe(&self, _debug_port: u16) -> Result<TeamsSessionProbe, ProviderError> {
        Err(ProviderError::new("not probed here"))
    }
}

/// The test's end of the fake reader.
struct PageReaderHandle {
    reads: Arc<AtomicUsize>,
    answers: mpsc::Sender<Option<String>>,
}

impl PageReaderHandle {
    fn answer(&self, token: Option<&str>) {
        self.answers
            .send(token.map(str::to_string))
            .expect("reader alive");
    }

    fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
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

struct RunningOrgSession {
    hub: HubController,
    account_id: AccountId,
    reader: PageReaderHandle,
    keyring_writes: Arc<AtomicUsize>,
    /// Config, store and Chromium profiles of this Hub: every file it writes.
    root: tempfile::TempDir,
}

fn running_org_session() -> RunningOrgSession {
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
    manager.set_page_reader(Arc::new(FakePageReader {
        reads: reads.clone(),
        answers: Mutex::new(answers_rx),
    }));
    hub.attach_teams_runtime(manager);
    hub.teams_runtime_mut()
        .start_session(&spec, TeamsLaunchMode::Headless)
        .expect("session");
    RunningOrgSession {
        hub,
        account_id: spec.account_id,
        reader: PageReaderHandle {
            reads,
            answers: answers_tx,
        },
        keyring_writes,
        root,
    }
}

fn wait_until(mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_graph_token_round_returns_while_the_page_reader_holds() {
    let mut session = running_org_session();

    let started = Instant::now();
    session.hub.refresh_teams_graph_tokens();

    assert!(started.elapsed() < Duration::from_secs(1));
    wait_until(|| session.reader.reads() == 1);
    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored, None);
}

#[test]
fn a_finished_graph_token_is_in_the_keyring_after_the_next_tick() {
    let mut session = running_org_session();
    session.reader.answer(Some("graph-token-a"));

    session.hub.refresh_teams_graph_tokens();
    wait_until(|| {
        !session
            .hub
            .teams_runtime()
            .graph_token_read_pending(&session.account_id)
    });
    session.hub.take_teams_graph_tokens();

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored.as_deref(), Some("graph-token-a"));
}

fn finish_round(session: &mut RunningOrgSession, token: Option<&str>) {
    session.reader.answer(token);
    session.hub.refresh_teams_graph_tokens();
    wait_until(|| {
        !session
            .hub
            .teams_runtime()
            .graph_token_read_pending(&session.account_id)
    });
    session.hub.take_teams_graph_tokens();
}

#[test]
fn two_rounds_reading_the_same_graph_token_write_the_keyring_once() {
    let mut session = running_org_session();

    finish_round(&mut session, Some("graph-token-a"));
    finish_round(&mut session, Some("graph-token-a"));

    assert_eq!(session.reader.reads(), 2);
    assert_eq!(session.keyring_writes.load(Ordering::SeqCst), 1);
}

#[test]
fn a_round_whose_reader_finds_no_graph_token_deletes_the_keyring_entry() {
    let mut session = running_org_session();
    finish_round(&mut session, Some("graph-token-a"));

    finish_round(&mut session, None);

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored, None);
}

fn files_under(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).expect("read dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

#[test]
fn the_graph_token_round_writes_the_token_to_no_file() {
    let mut session = running_org_session();

    finish_round(&mut session, Some("graph-token-zero-file"));

    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored.as_deref(), Some("graph-token-zero-file"));
    let files = files_under(session.root.path());
    assert!(!files.is_empty());
    for file in files {
        let bytes = std::fs::read(&file).expect("read file");
        let needle = b"graph-token-zero-file";
        assert!(
            !bytes.windows(needle.len()).any(|window| window == needle),
            "token written to {}",
            file.display()
        );
    }
}

#[test]
fn the_shell_leaves_the_graph_token_to_the_hub() {
    let ui_stage = include_str!("../../ui_stage.rs");
    let hub_tick = include_str!("../../hub_tick.rs");

    assert!(ui_stage.contains("self.hub.refresh_teams_graph_tokens()"));
    assert!(!ui_stage.contains("install_runtime_graph_token"));
    assert!(!ui_stage.contains("read_graph_token"));
    assert!(hub_tick.contains("self.hub.take_teams_graph_tokens()"));
}
