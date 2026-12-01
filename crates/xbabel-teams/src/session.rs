//! Concurrent Teams Org & Personal session launcher, MSAL hydration probes,
//! and cookie presence verification with zero tokens written to disk (ADR-0004).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::json;
use xbabel_core::{AccountId, ProviderError, SessionHealth};
use xbabel_stage::cdp::{
    detect_chromium_binary, pick_free_port, query_page_targets, send_cdp_command,
    wait_for_page_target,
};
use xbabel_stage::chromium::stage_profile_dir;

use crate::TeamsSessionSpec;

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

    let cookie_resp =
        send_cdp_command(&target.web_socket_debugger_url, 11, "Network.getCookies", json!({}))?;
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

struct RunningTeamsSession {
    mode: TeamsLaunchMode,
    debug_port: u16,
    child: Child,
}

/// Manages concurrent Teams Org and Teams Personal isolated Chromium sessions.
pub struct TeamsSessionManager {
    profiles_root: PathBuf,
    sessions: HashMap<AccountId, RunningTeamsSession>,
}

impl TeamsSessionManager {
    pub fn new(profiles_root: PathBuf) -> Self {
        Self {
            profiles_root,
            sessions: HashMap::new(),
        }
    }

    pub fn start_session(
        &mut self,
        spec: &TeamsSessionSpec,
        mode: TeamsLaunchMode,
    ) -> Result<u16, ProviderError> {
        self.stop_session(&spec.account_id);

        let binary = detect_chromium_binary().ok_or_else(|| {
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
        let mut cmd = Command::new(binary);
        cmd.arg(format!("--user-data-dir={}", profile_dir.display()))
            .arg(format!("--remote-debugging-port={port}"))
            .arg(format!("--class=xbabel-teams-{}", spec.partition_name))
            .arg("--ozone-platform-hint=auto")
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        match mode {
            TeamsLaunchMode::Visible => {
                cmd.arg(format!("--app={}", spec.entry_url()));
            }
            TeamsLaunchMode::Headless => {
                cmd.arg("--headless=new").arg(spec.entry_url());
            }
        }

        let child = cmd
            .spawn()
            .map_err(|err| ProviderError::new(format!("Teams Chromium starten fehlgeschlagen: {err}")))?;
        let _ = wait_for_page_target(port, Duration::from_secs(5));

        self.sessions.insert(
            spec.account_id.clone(),
            RunningTeamsSession {
                mode,
                debug_port: port,
                child,
            },
        );
        Ok(port)
    }

    pub fn probe(&mut self, account_id: &AccountId) -> Result<TeamsSessionProbe, ProviderError> {
        let port = self
            .sessions
            .get(account_id)
            .map(|s| s.debug_port)
            .ok_or_else(|| {
                ProviderError::new(format!("Keine laufende Teams-Session für {}", account_id.0))
            })?;
        probe_teams_session(port)
    }

    pub fn launch_mode(&self, account_id: &AccountId) -> Option<TeamsLaunchMode> {
        self.sessions.get(account_id).map(|s| s.mode)
    }

    pub fn session_health(&mut self, account_id: &AccountId) -> SessionHealth {
        self.probe(account_id)
            .map(|p| p.session_health())
            .unwrap_or(SessionHealth::Offline)
    }

    pub fn stop_session(&mut self, account_id: &AccountId) {
        if let Some(mut session) = self.sessions.remove(account_id) {
            let _ = session.child.kill();
            let _ = session.child.wait();
        }
    }
}

impl Drop for TeamsSessionManager {
    fn drop(&mut self) {
        for (_, mut session) in self.sessions.drain() {
            let _ = session.child.kill();
            let _ = session.child.wait();
        }
    }
}
