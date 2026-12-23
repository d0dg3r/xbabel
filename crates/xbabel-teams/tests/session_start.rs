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
    fn wait_for_page(&self, _devtools: u16, _timeout: Duration) -> Result<(), ProviderError> {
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
    profile_lock: Arc<Mutex<ChromiumProfileLock>>,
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
        let profile_lock = Arc::new(Mutex::new(ChromiumProfileLock::default()));
        let mut manager = TeamsSessionManager::with_runtime(
            profiles,
            Arc::clone(&profile_lock),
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
            profile_lock,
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
    assert_eq!(commands[0].devtools, Some(port));
    assert!(
        commands[0]
            .args
            .iter()
            .any(|arg| arg == "--remote-debugging-pipe")
    );
    assert!(
        !commands[0]
            .args
            .iter()
            .any(|arg| arg.starts_with("--remote-debugging-port"))
    );
    assert!(fixture.manager.take_session_starts().is_empty());
    fixture.readiness.release(Ok(()));
}

/// The test side waits for the background part; the manager's take itself never waits.
fn take_within(
    manager: &mut TeamsSessionManager,
    limit: Duration,
) -> Vec<(AccountId, Result<u16, ProviderError>)> {
    let deadline = Instant::now() + limit;
    loop {
        let taken = manager.take_session_starts();
        if !taken.is_empty() || Instant::now() >= deadline {
            return taken;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_released_session_start_is_taken_as_a_running_session() {
    let mut fixture = Fixture::new("released");
    let port = fixture.begin();

    fixture.readiness.release(Ok(()));
    let taken = take_within(&mut fixture.manager, Duration::from_secs(5));

    assert_eq!(taken, vec![(fixture.spec.account_id.clone(), Ok(port))]);
    assert_eq!(
        fixture.manager.launch_mode(&fixture.spec.account_id),
        Some(TeamsLaunchMode::Headless)
    );
}

#[test]
fn a_session_start_whose_chromium_exited_fails_and_frees_the_profile_lock() {
    let mut fixture = Fixture::new("exited");
    fixture.begin();
    fixture.spawner.mark_latest_exited();

    fixture
        .readiness
        .release(Err(ProviderError::new("kein CDP page target gefunden")));
    let taken = take_within(&mut fixture.manager, Duration::from_secs(5));

    assert_eq!(
        taken,
        vec![(
            fixture.spec.account_id.clone(),
            Err(ProviderError::new("kein CDP page target gefunden"))
        )]
    );
    assert!(
        !fixture
            .profile_lock
            .lock()
            .expect("lock")
            .holds(&fixture.spec.partition_name)
    );
}

#[test]
fn a_session_start_whose_page_times_out_while_chromium_lives_counts_as_started() {
    let mut fixture = Fixture::new("timed-out");
    let port = fixture.begin();

    fixture
        .readiness
        .release(Err(ProviderError::new("CDP liefert noch kein page target")));
    let taken = take_within(&mut fixture.manager, Duration::from_secs(5));

    assert_eq!(taken, vec![(fixture.spec.account_id.clone(), Ok(port))]);
}

struct KillOnDrop(std::process::Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// An earlier Chromium of the profile that ignores `SIGTERM`, so clearing it takes the full
/// orphan wait before the `SIGKILL`.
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

fn wait_until(limit: Duration, done: impl Fn() -> bool) {
    let deadline = Instant::now() + limit;
    while !done() {
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_begin_leaves_clearing_earlier_chromium_and_the_readiness_wait_to_the_background() {
    let mut fixture = Fixture::new("orphan");
    let profile = fixture.manager.profile_dir(&fixture.spec);
    std::fs::create_dir_all(&profile).expect("profile");
    let mut leftover = leftover_chromium_ignoring_term(&profile);

    let started = Instant::now();
    fixture.begin();

    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(fixture.readiness.calls(), 0);
    assert!(fixture.spawner.commands().is_empty());
    wait_until(Duration::from_secs(10), || fixture.readiness.calls() == 1);
    // The SIGKILL went out before the spawn; the kernel may take a moment to reap it.
    let leftover = std::cell::RefCell::new(&mut leftover);
    wait_until(Duration::from_secs(1), || {
        leftover
            .borrow_mut()
            .0
            .try_wait()
            .expect("try_wait")
            .is_some()
    });
    assert_eq!(fixture.spawner.commands().len(), 1);
    fixture.readiness.release(Ok(()));
}

#[test]
fn a_begin_after_a_cancelled_start_spawns_only_once_that_start_has_cleared_the_profile() {
    let mut fixture = Fixture::new("replaced");
    let profile = fixture.manager.profile_dir(&fixture.spec);
    std::fs::create_dir_all(&profile).expect("profile");
    let _leftover = leftover_chromium_ignoring_term(&profile);
    fixture.begin();

    let started = Instant::now();
    let port = fixture.begin();

    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(fixture.spawner.commands().is_empty());
    wait_until(Duration::from_secs(10), || fixture.readiness.calls() == 1);
    fixture.readiness.release(Ok(()));
    let taken = take_within(&mut fixture.manager, Duration::from_secs(5));
    assert_eq!(taken, vec![(fixture.spec.account_id.clone(), Ok(port))]);
    assert_eq!(
        fixture.manager.launch_mode(&fixture.spec.account_id),
        Some(TeamsLaunchMode::Headless)
    );
    // A cancelled start that still spawned would have done so by now.
    std::thread::sleep(Duration::from_millis(300));
    let commands = fixture.spawner.commands();
    assert_eq!(commands.len(), 1, "the cancelled start never spawns");
    assert_eq!(commands[0].devtools, Some(port));
    assert!(
        commands[0]
            .args
            .iter()
            .any(|arg| arg == "--remote-debugging-pipe")
    );
    assert!(
        !commands[0]
            .args
            .iter()
            .any(|arg| arg.starts_with("--remote-debugging-port"))
    );
}

#[test]
fn a_teams_chromium_pins_one_password_store_with_and_without_a_window() {
    use xbabel_teams::session::{TeamsLaunchMode, teams_chromium_command};
    let store = |mode| {
        teams_chromium_command(
            "chromium",
            std::path::Path::new("/tmp/profile"),
            1,
            "teams-org-1",
            mode,
            "https://teams.microsoft.com/v2/",
        )
        .args
        .into_iter()
        .find(|arg| arg.starts_with("--password-store="))
    };
    let visible = store(TeamsLaunchMode::Visible).expect("pinned with a window");
    assert_eq!(store(TeamsLaunchMode::Headless), Some(visible));
}
