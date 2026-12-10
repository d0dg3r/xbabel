//! Concurrent Teams Org & Personal session launcher, MSAL hydration probes,
//! and cookie presence verification with zero tokens written to disk (ADR-0004).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::json;
use xbabel_core::cdp::{pick_free_port, query_page_targets, send_cdp_command};
use xbabel_core::{
    AccountId, ChromiumProfileLock, ManagedProcess, OsProcessSpawner, ProcessCommand,
    ProcessSpawner, ProviderError, SecretStore, SessionHealth, outlook_graph_secret_key,
    stage_profile_dir,
};

use crate::TeamsSessionSpec;

mod start;

pub use start::{DevToolsReadiness, TeamsSessionReadiness};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamsLaunchMode {
    Visible,
    Headless,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamsSessionState {
    SignedIn,
    SignInRequired,
    Loading,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MsalStorageSummary {
    #[serde(default)]
    pub msal_keys: usize,
    #[serde(default)]
    pub tmp_auth_keys: usize,
    #[serde(default)]
    pub ts_keys: usize,
    #[serde(default)]
    pub local_total: usize,
    #[serde(default)]
    pub session_total: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamsSessionProbe {
    pub session_state: TeamsSessionState,
    pub target_url: String,
    pub target_title: String,
    pub storage: MsalStorageSummary,
    pub has_msal_encryption_cookie: bool,
    pub cookie_count: usize,
    pub hydrated: bool,
}

impl TeamsSessionProbe {
    pub fn session_health(&self) -> SessionHealth {
        match self.session_state {
            TeamsSessionState::SignedIn if self.hydrated && self.has_msal_encryption_cookie => {
                SessionHealth::Connected
            }
            TeamsSessionState::SignInRequired => SessionHealth::NeedsSignIn,
            _ => SessionHealth::Offline,
        }
    }
}

/// Resolves the isolated Chromium `--user-data-dir` matching `MeetingStage` partitioning.
pub fn teams_session_profile_dir(profiles_root: &Path, spec: &TeamsSessionSpec) -> PathBuf {
    stage_profile_dir(profiles_root, &spec.account_id, spec.context)
}

/// Chromium argv for a Teams session. Spawn goes through `ProcessSpawner`.
pub fn teams_chromium_command(
    binary: &str,
    profile_dir: &Path,
    port: u16,
    partition: &str,
    mode: TeamsLaunchMode,
    entry_url: &str,
) -> ProcessCommand {
    let mut args = vec![
        format!("--user-data-dir={}", profile_dir.display()),
        format!("--remote-debugging-port={port}"),
        format!("--class=xbabel-teams-{partition}"),
        "--ozone-platform-hint=auto".into(),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
    ];
    match mode {
        TeamsLaunchMode::Visible => args.push(format!("--app={entry_url}")),
        TeamsLaunchMode::Headless => {
            args.push("--headless=new".into());
            args.push(entry_url.to_string());
        }
    }
    ProcessCommand {
        program: binary.to_string(),
        args,
    }
}

/// Reads a Graph access token from the live Teams page. The token is returned in memory only.
pub fn read_graph_access_token(debug_port: u16) -> Result<Option<String>, ProviderError> {
    let targets = query_page_targets(debug_port)?;
    let target = targets
        .into_iter()
        .find(|page| !page.url.starts_with("devtools://"))
        .ok_or_else(|| ProviderError::new("Kein aktives Teams-Browser-Target gefunden"))?;

    let js = format!(
        "(async () => {{ {}\n return await xbabelAcquireGraphToken(); }})()",
        include_str!("graph_token.js")
    );

    let eval_resp = send_cdp_command(
        &target.web_socket_debugger_url,
        21,
        "Runtime.evaluate",
        json!({ "expression": js, "returnByValue": true, "awaitPromise": true }),
    )?;
    let token = eval_resp["result"]["result"]["value"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    if token.is_empty() {
        Ok(None)
    } else {
        Ok(Some(token))
    }
}

/// Stores a runtime Graph token in `SecretStore` (keyring or the in-memory double), never in a file.
pub fn install_runtime_graph_token(
    secrets: &mut dyn SecretStore,
    account_id: &AccountId,
    token: &str,
) -> Result<(), ProviderError> {
    secrets.set_secret(&outlook_graph_secret_key(account_id), token)
}

/// Classifies the current Teams navigation URL into signed-in vs auth gate vs loading.
pub fn classify_teams_session_state(url: &str) -> TeamsSessionState {
    let lower = url.trim().to_ascii_lowercase();
    let after_scheme = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    let Some(rest) = after_scheme else {
        return TeamsSessionState::Loading;
    };

    let (host_port, path_and_query) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let host = host_port.split(':').next().unwrap_or(host_port);
    let path = path_and_query.split(['?', '#']).next().unwrap_or("/");

    if matches!(
        host,
        "login.microsoftonline.com" | "login.live.com" | "account.live.com"
    ) {
        return TeamsSessionState::SignInRequired;
    }

    if matches!(
        host,
        "teams.cloud.microsoft" | "teams.microsoft.com" | "teams.live.com"
    ) {
        if path.starts_with("/login") || path.starts_with("/oauth") {
            return TeamsSessionState::SignInRequired;
        }
        return TeamsSessionState::SignedIn;
    }

    TeamsSessionState::Loading
}

/// Inspects an active Teams CDP session strictly for metadata (never reads or stores tokens/values).
pub fn probe_teams_session(debug_port: u16) -> Result<TeamsSessionProbe, ProviderError> {
    let targets = query_page_targets(debug_port)?;
    let target = targets
        .into_iter()
        .find(|t| !t.url.starts_with("devtools://"))
        .ok_or_else(|| ProviderError::new("Kein aktives Teams-Browser-Target gefunden"))?;

    let session_state = classify_teams_session_state(&target.url);

    let js = r#"(() => {
        const localKeys = Object.keys(localStorage || {});
        let msalKeys = 0, tmpAuthKeys = 0, tsKeys = 0;
        for (const k of localKeys) {
            const lk = k.toLowerCase();
            if (lk.includes('msal')) msalKeys++;
            else if (lk.includes('tmp_auth') || lk.includes('auth')) tmpAuthKeys++;
            else if (lk.startsWith('ts.') || lk.includes('teams')) tsKeys++;
        }
        return {
            msalKeys,
            tmpAuthKeys,
            tsKeys,
            localTotal: localKeys.length,
            sessionTotal: Object.keys(sessionStorage || {}).length
        };
    })()"#;

    let eval_resp = send_cdp_command(
        &target.web_socket_debugger_url,
        10,
        "Runtime.evaluate",
        json!({ "expression": js, "returnByValue": true }),
    )?;
    let storage: MsalStorageSummary =
        serde_json::from_value(eval_resp["result"]["result"]["value"].clone()).unwrap_or_default();

    let cookie_resp = send_cdp_command(
        &target.web_socket_debugger_url,
        11,
        "Network.getCookies",
        json!({}),
    )?;
    let cookies = cookie_resp["result"]["cookies"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let cookie_count = cookies.len();
    // Strictly check only the cookie name; never persist or return cookie values.
    let has_msal_encryption_cookie = cookies.iter().any(|c| {
        c["name"]
            .as_str()
            .is_some_and(|name| name.contains("msal.cache.encryption"))
    });

    let hydrated = storage.msal_keys > 0;

    Ok(TeamsSessionProbe {
        session_state,
        target_url: target.url,
        target_title: target.title,
        storage,
        has_msal_encryption_cookie,
        cookie_count,
        hydrated,
    })
}

/// Polls until MSAL keys and `msal.cache.encryption` cookie are hydrated or `timeout` elapses.
pub fn wait_for_msal_hydration(
    debug_port: u16,
    timeout: Duration,
) -> Result<TeamsSessionProbe, ProviderError> {
    let deadline = Instant::now() + timeout;
    let mut last_probe = None;
    while Instant::now() < deadline {
        if let Ok(probe) = probe_teams_session(debug_port) {
            if probe.session_state == TeamsSessionState::SignedIn
                && probe.hydrated
                && probe.has_msal_encryption_cookie
            {
                return Ok(probe);
            }
            last_probe = Some(probe);
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    last_probe.ok_or_else(|| ProviderError::new("Teams MSAL-Hydration Timeout"))
}

/// Reads a running Teams **Session**'s page. Production reads it over DevTools; a test installs
/// a reader that answers or holds. Token values stay in memory (ADR-0004).
pub trait TeamsSessionPageReader: Send + Sync {
    fn graph_token(&self, debug_port: u16) -> Result<Option<String>, ProviderError>;
    fn probe(&self, debug_port: u16) -> Result<TeamsSessionProbe, ProviderError>;
}

/// The page reader of a real Chromium: `Runtime.evaluate` over the DevTools port.
pub struct DevToolsPageReader;

impl TeamsSessionPageReader for DevToolsPageReader {
    fn graph_token(&self, debug_port: u16) -> Result<Option<String>, ProviderError> {
        read_graph_access_token(debug_port)
    }

    fn probe(&self, debug_port: u16) -> Result<TeamsSessionProbe, ProviderError> {
        probe_teams_session(debug_port)
    }
}

type GraphTokenRead = JoinHandle<Result<Option<String>, ProviderError>>;
type SessionProbeRead = JoinHandle<Result<TeamsSessionProbe, ProviderError>>;

struct RunningTeamsSession {
    partition: String,
    mode: TeamsLaunchMode,
    debug_port: u16,
    child: Box<dyn ManagedProcess>,
}

/// Manages concurrent Teams Org and Teams Personal isolated Chromium sessions.
pub struct TeamsSessionManager {
    profiles_root: PathBuf,
    sessions: HashMap<AccountId, RunningTeamsSession>,
    spawner: Arc<Mutex<Box<dyn ProcessSpawner>>>,
    profile_lock: Arc<Mutex<ChromiumProfileLock>>,
    startup_timeout: Duration,
    page_reader: Arc<dyn TeamsSessionPageReader>,
    readiness: Arc<dyn TeamsSessionReadiness>,
    pending_starts: HashMap<AccountId, start::PendingStart>,
    graph_token_reads: HashMap<AccountId, GraphTokenRead>,
    session_probes: HashMap<AccountId, SessionProbeRead>,
}

impl TeamsSessionManager {
    pub fn new(profiles_root: PathBuf) -> Self {
        Self::with_runtime(
            profiles_root,
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(OsProcessSpawner),
            Duration::from_secs(5),
        )
    }

    pub fn with_runtime(
        profiles_root: PathBuf,
        profile_lock: Arc<Mutex<ChromiumProfileLock>>,
        spawner: Box<dyn ProcessSpawner>,
        startup_timeout: Duration,
    ) -> Self {
        Self {
            profiles_root,
            sessions: HashMap::new(),
            spawner: Arc::new(Mutex::new(spawner)),
            profile_lock,
            startup_timeout,
            page_reader: Arc::new(DevToolsPageReader),
            readiness: Arc::new(DevToolsReadiness),
            pending_starts: HashMap::new(),
            graph_token_reads: HashMap::new(),
            session_probes: HashMap::new(),
        }
    }

    /// Replaces the DevTools page reader (tests).
    pub fn set_page_reader(&mut self, reader: Arc<dyn TeamsSessionPageReader>) {
        self.page_reader = reader;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ChromiumProfileLock> {
        self.profile_lock
            .lock()
            .unwrap_or_else(|err| err.into_inner())
    }

    fn spawner(&self) -> MutexGuard<'_, Box<dyn ProcessSpawner>> {
        self.spawner.lock().unwrap_or_else(|err| err.into_inner())
    }

    /// Chromium binary, profile directory, DevTools port and argv of a start. The caller holds
    /// the profile lock and releases it on `Err`.
    fn prepare_chromium(
        &self,
        spec: &TeamsSessionSpec,
        mode: TeamsLaunchMode,
        entry_url: &str,
        partition: &str,
    ) -> Result<(PathBuf, u16, ProcessCommand), ProviderError> {
        let binary = self.spawner().chromium_binary().ok_or_else(|| {
            ProviderError::new("Kein Chromium/Chrome-Binary für Teams-Session gefunden")
        })?;
        let profile_dir = teams_session_profile_dir(&self.profiles_root, spec);
        fs::create_dir_all(&profile_dir).map_err(|err| {
            ProviderError::new(format!(
                "Teams-Profilverzeichnis '{}' erstellen fehlgeschlagen: {err}",
                profile_dir.display()
            ))
        })?;
        let port = pick_free_port()?;
        let command =
            teams_chromium_command(&binary, &profile_dir, port, partition, mode, entry_url);
        Ok((profile_dir, port, command))
    }

    pub fn start_session(
        &mut self,
        spec: &TeamsSessionSpec,
        mode: TeamsLaunchMode,
    ) -> Result<u16, ProviderError> {
        self.start_session_at(spec, mode, spec.entry_url())
    }

    /// Restarts this Account's one Chromium on `entry_url`. A meeting borrow uses the meeting URL.
    pub fn start_session_at(
        &mut self,
        spec: &TeamsSessionSpec,
        mode: TeamsLaunchMode,
        entry_url: &str,
    ) -> Result<u16, ProviderError> {
        self.stop_session(&spec.account_id);
        let partition = spec.partition_name.clone();
        self.lock().try_acquire(&partition)?;
        let (profile_dir, port, command) =
            match self.prepare_chromium(spec, mode, entry_url, &partition) {
                Ok(prepared) => prepared,
                Err(err) => {
                    self.lock().release(&partition);
                    return Err(err);
                }
            };
        stop_orphaned_chromium(&profile_dir);
        ensure_third_party_cookies_allowed(&profile_dir);

        let spawned = self.spawner().spawn(&command);
        let mut child = match spawned {
            Ok(child) => child,
            Err(err) => {
                self.lock().release(&partition);
                return Err(err);
            }
        };
        if let Err(err) = self.readiness.wait_for_page(port, self.startup_timeout)
            && child.try_exited()
        {
            child.stop();
            self.lock().release(&partition);
            return Err(err);
        }

        self.sessions.insert(
            spec.account_id.clone(),
            RunningTeamsSession {
                partition,
                mode,
                debug_port: port,
                child,
            },
        );
        Ok(port)
    }

    pub fn read_graph_token(
        &mut self,
        account_id: &AccountId,
    ) -> Result<Option<String>, ProviderError> {
        let port = self
            .sessions
            .get(account_id)
            .map(|session| session.debug_port)
            .ok_or_else(|| {
                ProviderError::new(format!("Keine laufende Teams-Session für {}", account_id.0))
            })?;
        self.page_reader.graph_token(port)
    }

    /// Starts a background Graph access token read for this running **Session**, unless one is
    /// still running. The caller never waits for the page.
    pub fn begin_graph_token_read(&mut self, account_id: &AccountId) {
        if self.graph_token_reads.contains_key(account_id) {
            return;
        }
        let Some(port) = self.sessions.get(account_id).map(|s| s.debug_port) else {
            return;
        };
        let reader = Arc::clone(&self.page_reader);
        let read = thread::spawn(move || reader.graph_token(port));
        self.graph_token_reads.insert(account_id.clone(), read);
    }

    /// A background Graph access token read for this **Account** has not finished yet.
    pub fn graph_token_read_pending(&self, account_id: &AccountId) -> bool {
        self.graph_token_reads
            .get(account_id)
            .is_some_and(|read| !read.is_finished())
    }

    /// The Graph access token reads that finished since the last take. Never waits.
    pub fn take_graph_token_reads(
        &mut self,
    ) -> Vec<(AccountId, Result<Option<String>, ProviderError>)> {
        let finished: Vec<AccountId> = self
            .graph_token_reads
            .iter()
            .filter(|(_, read)| read.is_finished())
            .map(|(account_id, _)| account_id.clone())
            .collect();
        finished
            .into_iter()
            .filter_map(|account_id| {
                let read = self.graph_token_reads.remove(&account_id)?;
                let result = read
                    .join()
                    .unwrap_or_else(|_| Err(ProviderError::new("Graph-Token-Lesen abgebrochen")));
                Some((account_id, result))
            })
            .collect()
    }

    /// Starts a background health probe for this running **Session**, unless one is still
    /// running or waits to be taken. The caller never waits for the page.
    pub fn begin_session_probe(&mut self, account_id: &AccountId) {
        if self.session_probes.contains_key(account_id) {
            return;
        }
        let Some(port) = self.sessions.get(account_id).map(|s| s.debug_port) else {
            return;
        };
        let reader = Arc::clone(&self.page_reader);
        let probe = thread::spawn(move || reader.probe(port));
        self.session_probes.insert(account_id.clone(), probe);
    }

    /// A background health probe for this **Account** has not finished yet.
    pub fn session_probe_pending(&self, account_id: &AccountId) -> bool {
        self.session_probes
            .get(account_id)
            .is_some_and(|probe| !probe.is_finished())
    }

    /// The health probes that finished since the last take. Never waits.
    pub fn take_session_probes(
        &mut self,
    ) -> Vec<(AccountId, Result<TeamsSessionProbe, ProviderError>)> {
        let finished: Vec<AccountId> = self
            .session_probes
            .iter()
            .filter(|(_, probe)| probe.is_finished())
            .map(|(account_id, _)| account_id.clone())
            .collect();
        finished
            .into_iter()
            .filter_map(|account_id| {
                let probe = self.session_probes.remove(&account_id)?;
                let result = probe
                    .join()
                    .unwrap_or_else(|_| Err(ProviderError::new("Teams-Probe abgebrochen")));
                Some((account_id, result))
            })
            .collect()
    }

    pub fn probe(&mut self, account_id: &AccountId) -> Result<TeamsSessionProbe, ProviderError> {
        let port = self
            .sessions
            .get(account_id)
            .map(|s| s.debug_port)
            .ok_or_else(|| {
                ProviderError::new(format!("Keine laufende Teams-Session für {}", account_id.0))
            })?;
        self.page_reader.probe(port)
    }

    pub fn launch_mode(&self, account_id: &AccountId) -> Option<TeamsLaunchMode> {
        self.sessions.get(account_id).map(|s| s.mode)
    }

    /// Isolated Chromium profile for this Teams **Account**.
    pub fn profile_dir(&self, spec: &TeamsSessionSpec) -> PathBuf {
        teams_session_profile_dir(&self.profiles_root, spec)
    }

    /// Stops this **Account**'s Chromium, also a start not taken yet. A page read still running
    /// for it is dropped, so its answer never reaches the **Hub**.
    pub fn stop_session(&mut self, account_id: &AccountId) {
        self.graph_token_reads.remove(account_id);
        self.session_probes.remove(account_id);
        if let Some(pending) = self.pending_starts.remove(account_id) {
            let partition = pending.cancel();
            self.lock().release(&partition);
        }
        if let Some(mut session) = self.sessions.remove(account_id) {
            session.child.stop();
            self.lock().release(&session.partition);
        }
    }

    /// Accounts whose Chromium process has already exited.
    pub fn take_exited(&mut self) -> Vec<AccountId> {
        let exited: Vec<AccountId> = self
            .sessions
            .iter_mut()
            .filter_map(|(account_id, session)| {
                if session.child.try_exited() {
                    Some(account_id.clone())
                } else {
                    None
                }
            })
            .collect();
        for account_id in &exited {
            self.stop_session(account_id);
        }
        exited
    }
}

impl Drop for TeamsSessionManager {
    fn drop(&mut self) {
        let mut partitions: Vec<String> = self
            .sessions
            .values()
            .map(|session| session.partition.clone())
            .collect();
        for (_, pending) in self.pending_starts.drain() {
            partitions.push(pending.cancel());
        }
        for (_, mut session) in self.sessions.drain() {
            session.child.stop();
        }
        for partition in partitions {
            self.lock().release(&partition);
        }
    }
}

fn stop_orphaned_chromium(profile_dir: &Path) {
    let needles = profile_needles(profile_dir);
    if needles.is_empty() {
        return;
    }
    for pid in chromium_pids_for_profile(&needles) {
        let _ = Command::new("kill")
            .arg("-TERM")
            .arg(pid.to_string())
            .status();
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline && !chromium_pids_for_profile(&needles).is_empty() {
        thread::sleep(Duration::from_millis(50));
    }
    for pid in chromium_pids_for_profile(&needles) {
        let _ = Command::new("kill")
            .arg("-KILL")
            .arg(pid.to_string())
            .status();
    }
}

/// Earlier Chromium processes still run on this profile. Reads `/proc` once, never waits.
fn has_orphaned_chromium(profile_dir: &Path) -> bool {
    let needles = profile_needles(profile_dir);
    !needles.is_empty() && !chromium_pids_for_profile(&needles).is_empty()
}

fn profile_needles(profile_dir: &Path) -> Vec<String> {
    let mut needles = Vec::new();
    let raw = profile_dir.to_string_lossy().into_owned();
    if raw.len() >= 12 {
        needles.push(raw);
    }
    if let Ok(canonical) = profile_dir.canonicalize() {
        let text = canonical.to_string_lossy().into_owned();
        if text.len() >= 12 && !needles.iter().any(|needle| needle == &text) {
            needles.push(text);
        }
    }
    needles
}

fn chromium_pids_for_profile(needles: &[String]) -> Vec<i32> {
    let mut pids = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    let self_pid = std::process::id();
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == self_pid {
            continue;
        }
        let Ok(bytes) = fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        if text.contains("chrom")
            && needles
                .iter()
                .any(|needle| cmdline_has_profile(&text, needle))
        {
            pids.push(pid as i32);
        }
    }
    pids
}

fn cmdline_has_profile(cmdline: &str, profile: &str) -> bool {
    let bytes = cmdline.as_bytes();
    let mut start = 0;
    while let Some(rel) = cmdline[start..].find(profile) {
        let end = start + rel + profile.len();
        let next = bytes.get(end).copied().unwrap_or(0);
        if !next.is_ascii_alphanumeric() && next != b'_' && next != b'-' {
            return true;
        }
        start = end;
    }
    false
}

/// Ungoogled/hardened Chromium defaults block third-party cookies, which stops
/// MSAL5 from silently renewing expired 24h Entra SPA refresh tokens via
/// hidden `login.microsoftonline.com` iframes (`AADSTS700084`). Only updates
/// Chromium's cookie preference flags in `Default/Preferences`; never touches
/// cookies or tokens (ADR-0004).
fn ensure_third_party_cookies_allowed(profile_dir: &Path) {
    let default_dir = profile_dir.join("Default");
    if fs::create_dir_all(&default_dir).is_err() {
        return;
    }
    let prefs_path = default_dir.join("Preferences");
    let mut root: serde_json::Value = match fs::read_to_string(&prefs_path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|_| json!({})),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => json!({}),
        Err(_) => return,
    };
    let Some(root_obj) = root.as_object_mut() else {
        return;
    };
    let profile = root_obj.entry("profile").or_insert_with(|| json!({}));
    let Some(profile_obj) = profile.as_object_mut() else {
        return;
    };
    let already_ok = profile_obj
        .get("cookie_controls_mode")
        .and_then(serde_json::Value::as_i64)
        == Some(0)
        && profile_obj
            .get("block_third_party_cookies")
            .and_then(serde_json::Value::as_bool)
            == Some(false);
    if already_ok {
        return;
    }
    profile_obj.insert("cookie_controls_mode".into(), json!(0));
    profile_obj.insert("block_third_party_cookies".into(), json!(false));
    let Ok(serialized) = serde_json::to_string(&root) else {
        return;
    };
    let tmp_path = default_dir.join("Preferences.xbabel.tmp");
    if fs::write(&tmp_path, serialized).is_ok() {
        let _ = fs::rename(&tmp_path, &prefs_path);
    }
}
