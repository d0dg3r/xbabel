use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager, install_runtime_graph_token};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubOpenMode {
    Interactive,
    Check,
    Mcp,
}

pub(crate) trait TeamsGraphProbe: Send {
    fn graph_token(&mut self, account_id: &AccountId, port: u16) -> Option<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum TeamsProbeStatus {
    Loading,
    NeedsSignIn,
    Connected,
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) trait TeamsSessionStatusProbe: Send {
    fn status(&mut self, account_id: &AccountId, port: u16) -> TeamsProbeStatus;
}

pub struct CdpGraphProbe;

impl TeamsGraphProbe for CdpGraphProbe {
    fn graph_token(&mut self, _account_id: &AccountId, port: u16) -> Option<String> {
        xbabel_teams::session::read_graph_access_token(port)
            .ok()
            .flatten()
    }
}

impl HubController {
    pub(crate) fn attach_teams_runtime(&mut self, runtime: TeamsSessionManager) {
        self.teams_runtime = Some(runtime);
    }

    pub(crate) fn teams_runtime(&self) -> &TeamsSessionManager {
        self.teams_runtime
            .as_ref()
            .expect("Teams runtime is attached for an interactive Hub")
    }

    pub(crate) fn teams_runtime_mut(&mut self) -> &mut TeamsSessionManager {
        self.teams_runtime
            .as_mut()
            .expect("Teams runtime is attached for an interactive Hub")
    }

    pub(crate) fn teams_start_status(&self, account_id: &AccountId) -> Option<String> {
        self.teams_start_errors.get(account_id).cloned()
    }

    pub(crate) fn set_teams_graph_probe(&mut self, probe: Box<dyn TeamsGraphProbe>) {
        self.teams_graph_probe = Some(probe);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn set_teams_session_probe(&mut self, probe: Box<dyn TeamsSessionStatusProbe>) {
        self.teams_session_probe = Some(probe);
    }

    /// Applies one probe reading for a running Session.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn apply_teams_session_probe(&mut self, account_id: &AccountId) {
        let Some(port) = self.live_ports.get(account_id).copied() else {
            return;
        };
        let Some(probe) = self.teams_session_probe.as_mut() else {
            return;
        };
        let status = probe.status(account_id, port);
        self.teams_probe_status.insert(account_id.clone(), status);
        match status {
            TeamsProbeStatus::NeedsSignIn => self.open_sign_in_window(account_id),
            TeamsProbeStatus::Connected if self.automatic_sign_in_window.contains(account_id) => {
                self.restart_windowless_after_sign_in(account_id);
            }
            TeamsProbeStatus::Loading | TeamsProbeStatus::Connected => {}
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn open_sign_in_window(&mut self, account_id: &AccountId) {
        if self.settings_window.contains(account_id)
            || self.automatic_sign_in_window.contains(account_id)
        {
            return;
        }
        let Some(spec) = self
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
        else {
            return;
        };
        let Some(teams) = self.teams_runtime.as_mut() else {
            return;
        };
        if let Ok(port) = teams.start_session(&spec, TeamsLaunchMode::Visible) {
            self.automatic_sign_in_window.insert(account_id.clone());
            self.note_live_session(account_id.clone(), port);
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn restart_windowless_after_sign_in(&mut self, account_id: &AccountId) {
        self.automatic_sign_in_window.remove(account_id);
        let Some(spec) = self
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
        else {
            return;
        };
        let Some(teams) = self.teams_runtime.as_mut() else {
            return;
        };
        if let Ok(port) = teams.start_session(&spec, TeamsLaunchMode::Headless) {
            self.note_live_session(account_id.clone(), port);
        }
    }

    /// Stop leaves this Account down for the rest of the run.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn stop_teams_account(&mut self, account_id: &AccountId) {
        if let Some(teams) = self.teams_runtime.as_mut() {
            teams.stop_session(account_id);
        }
        self.mark_account_down(account_id);
    }

    /// A closed window or a process that exits on its own leaves that Account down.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn reconcile_teams_processes(&mut self) {
        let Some(teams) = self.teams_runtime.as_mut() else {
            return;
        };
        let exited = teams.take_exited();
        for account_id in exited {
            self.mark_account_down(&account_id);
        }
    }

    fn start_visible_teams_window(&mut self, account_id: &AccountId) {
        let Some(spec) = self
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
        else {
            return;
        };
        let Some(teams) = self.teams_runtime.as_mut() else {
            return;
        };
        if let Ok(port) = teams.start_session(&spec, TeamsLaunchMode::Visible) {
            self.note_live_session(account_id.clone(), port);
        }
    }

    fn mark_account_down(&mut self, account_id: &AccountId) {
        self.live_ports.remove(account_id);
        self.settings_window.remove(account_id);
        self.session_use
            .insert(account_id.clone(), SessionUse::Down);
    }

    /// Settings opens the window on a connected Session and keeps it across a connected probe.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn open_teams_window_from_settings(&mut self, account_id: &AccountId) {
        self.settings_window.insert(account_id.clone());
        self.start_visible_teams_window(account_id);
    }

    /// Chats and Calls open the window only when that start control is shown.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn open_teams_window_from_chats_or_calls(&mut self, account_id: &AccountId) {
        if !self.chats_and_calls_offer_start_control(account_id) {
            return;
        }
        self.start_visible_teams_window(account_id);
    }

    pub(crate) fn chats_and_calls_offer_start_control(&self, account_id: &AccountId) -> bool {
        self.session_use(account_id) == SessionUse::Down
            || matches!(
                self.teams_probe_status.get(account_id),
                Some(TeamsProbeStatus::NeedsSignIn)
            )
    }

    /// Interactive open starts one windowless Teams Session per configured Account.
    pub(crate) fn open_hub(&mut self, mode: HubOpenMode) {
        match mode {
            HubOpenMode::Interactive => {
                self.settings_window.clear();
                self.start_windowless_teams_sessions();
            }
            HubOpenMode::Check | HubOpenMode::Mcp => {}
        }
    }

    fn start_windowless_teams_sessions(&mut self) {
        if self.teams_runtime.is_none() {
            return;
        }
        let specs = self.teams_session_specs();
        let mut started = Vec::new();
        let mut failed = Vec::new();
        let teams = self.teams_runtime.as_mut().expect("runtime checked above");
        for spec in specs {
            let account_id = spec.account_id.clone();
            match teams.start_session(&spec, TeamsLaunchMode::Headless) {
                Ok(port) => started.push((account_id, port)),
                Err(err) => failed.push((account_id, err.message)),
            }
        }
        let mut tokens = Vec::new();
        if let Some(probe) = self.teams_graph_probe.as_mut() {
            for (account_id, port) in &started {
                if let Some(token) = probe.graph_token(account_id, *port) {
                    tokens.push((account_id.clone(), token));
                }
            }
        }
        for (account_id, port) in started {
            self.teams_start_errors.remove(&account_id);
            self.note_live_session(account_id, port);
        }
        for (account_id, message) in failed {
            self.teams_start_errors.insert(account_id, message);
        }
        for (account_id, token) in tokens {
            let _ = install_runtime_graph_token(&mut *self.secrets, &account_id, &token);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_store::SqliteHubStore;
    use xbabel_teams::session::TeamsSessionManager;

    use super::*;

    fn hub_with_org_and_personal() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        hub.add_teams_account("Privat", TeamsAccountKind::Personal, ContextKind::Personal)
            .expect("personal");
        hub
    }

    fn attach_recording_runtime(
        hub: &mut HubController,
        spawn: RecordingProcessSpawner,
    ) -> tempfile::TempDir {
        let profiles = tempfile::tempdir().expect("profiles");
        let manager = TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawn),
            Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);
        profiles
    }

    #[test]
    fn interactive_open_starts_one_windowless_session_per_teams_account() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

        hub.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "one Chromium launch per Teams Account");
        assert!(
            commands.iter().all(|command| {
                command.args.iter().any(|arg| arg == "--headless=new")
                    && command.args.iter().all(|arg| !arg.starts_with("--app="))
            }),
            "each Teams Session starts windowless"
        );
        assert!(commands.iter().any(|command| {
            command
                .args
                .iter()
                .any(|arg| arg == "https://teams.cloud.microsoft/")
        }));
        assert!(commands.iter().any(|command| {
            command
                .args
                .iter()
                .any(|arg| arg == "https://teams.live.com/v2/")
        }));
        for spec in hub.teams_session_specs() {
            assert_eq!(
                hub.session_use(&spec.account_id),
                SessionUse::TeamsClient,
                "Account {} is a running Teams Session",
                spec.account_id.0
            );
        }
    }

    #[test]
    fn check_open_issues_no_teams_launch() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

        hub.open_hub(HubOpenMode::Check);

        assert!(
            spawn.commands().is_empty(),
            "--check issues no Teams launch"
        );
        for spec in hub.teams_session_specs() {
            assert_eq!(hub.session_use(&spec.account_id), SessionUse::Down);
        }
    }

    #[test]
    fn mcp_open_issues_no_teams_launch() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut hub = hub_with_org_and_personal();
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

        hub.open_hub(HubOpenMode::Mcp);

        assert!(spawn.commands().is_empty(), "--mcp issues no Teams launch");
        for spec in hub.teams_session_specs() {
            assert_eq!(hub.session_use(&spec.account_id), SessionUse::Down);
        }
    }

    #[test]
    fn one_account_start_failure_is_status_and_the_other_still_starts() {
        use xbabel_core::{ManagedProcess, ProcessCommand, ProcessSpawner, ProviderError};

        struct FailOrgSpawn {
            inner: RecordingProcessSpawner,
        }

        impl ProcessSpawner for FailOrgSpawn {
            fn chromium_binary(&self) -> Option<String> {
                self.inner.chromium_binary()
            }

            fn spawn(
                &self,
                command: &ProcessCommand,
            ) -> Result<Box<dyn ManagedProcess>, ProviderError> {
                if command.args.iter().any(|arg| arg.contains("teams-org-")) {
                    return Err(ProviderError::new("Profil gesperrt"));
                }
                self.inner.spawn(command)
            }
        }

        let recorded = RecordingProcessSpawner::with_binary("chromium-test");
        let spawn = FailOrgSpawn {
            inner: recorded.clone(),
        };
        let mut hub = hub_with_org_and_personal();
        let profiles = tempfile::tempdir().expect("profiles");
        let manager = TeamsSessionManager::with_runtime(
            profiles.path().to_path_buf(),
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(spawn),
            Duration::ZERO,
        );
        hub.attach_teams_runtime(manager);

        hub.open_hub(HubOpenMode::Interactive);

        let org = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Org)
            .expect("org account");
        let personal = hub
            .teams_session_specs()
            .into_iter()
            .find(|spec| spec.kind == TeamsAccountKind::Personal)
            .expect("personal account");

        assert_eq!(hub.section(), HubSection::Today);
        assert_eq!(
            hub.teams_start_status(&org.account_id).as_deref(),
            Some("Profil gesperrt")
        );
        assert_eq!(hub.session_use(&org.account_id), SessionUse::Down);
        assert!(hub.teams_start_status(&personal.account_id).is_none());
        assert_eq!(
            hub.session_use(&personal.account_id),
            SessionUse::TeamsClient
        );
        let commands = recorded.commands();
        assert_eq!(commands.len(), 1);
        assert!(
            commands[0]
                .args
                .iter()
                .any(|arg| arg == "https://teams.live.com/v2/")
        );
        assert!(commands[0].args.iter().any(|arg| arg == "--headless=new"));
    }

    #[test]
    fn slack_matrix_and_talk_attach_without_chromium() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_slack_account(
            "Slack",
            "T01234567",
            "example-org",
            "U0ABCDEF",
            "xoxp-slack-token",
            ContextKind::Work,
        )
        .expect("slack");
        hub.add_matrix_account(
            "Matrix",
            "https://matrix.example.test",
            "@joe:example.test",
            "XBABELDEV1",
            "syt_matrix_access_token",
            ContextKind::Personal,
        )
        .expect("matrix");
        hub.add_talk_account(
            "Talk",
            "https://cloud.example.test",
            "joe",
            "talk-app-password",
            ContextKind::Personal,
        )
        .expect("talk");

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);

        assert!(
            spawn.commands().is_empty(),
            "Slack, Matrix, and Talk do not launch Chromium"
        );
        let slack = hub.config().slack_accounts[0].account_id.clone();
        let matrix = hub.config().matrix_accounts[0].account_id.clone();
        let talk = hub.config().talk_accounts[0].account_id.clone();
        assert!(hub.has_chat_provider(&slack));
        assert!(hub.has_chat_provider(&matrix));
        assert!(hub.has_chat_provider(&talk));
    }

    #[test]
    fn running_session_stores_graph_token_only_in_the_secret_store() {
        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let db_path = dir.path().join("hub.sqlite");
        let store = SqliteHubStore::open(&db_path).expect("db");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("teams");
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        struct FixedGraphProbe;
        impl TeamsGraphProbe for FixedGraphProbe {
            fn graph_token(&mut self, _account_id: &AccountId, _port: u16) -> Option<String> {
                Some("graph-live-token".into())
            }
        }
        hub.set_teams_graph_probe(Box::new(FixedGraphProbe));

        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);

        let stored = hub
            .secrets()
            .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
            .expect("secret read");
        assert_eq!(stored.as_deref(), Some("graph-live-token"));

        let config = std::fs::read_to_string(&cfg_path).expect("config");
        assert!(
            !config.contains("graph-live-token"),
            "Graph token must stay out of config.toml"
        );
        let database = std::fs::read(&db_path).expect("sqlite");
        assert!(
            !database
                .windows(b"graph-live-token".len())
                .any(|window| window == b"graph-live-token"),
            "Graph token must stay out of SQLite"
        );
    }

    struct ScriptedSessionProbe {
        status: TeamsProbeStatus,
    }

    impl TeamsSessionStatusProbe for ScriptedSessionProbe {
        fn status(&mut self, _account_id: &AccountId, _port: u16) -> TeamsProbeStatus {
            self.status
        }
    }

    #[test]
    fn loading_probe_keeps_the_window_closed_and_hides_the_start_control() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Loading,
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            1,
            "a loading probe does not open a sign-in window"
        );
        assert!(
            commands[0].args.iter().any(|arg| arg == "--headless=new")
                && commands[0]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "the running Session stays windowless while the probe is loading"
        );
        assert!(
            !hub.chats_and_calls_offer_start_control(&account_id),
            "Chats and Calls offer no start control while the probe is loading"
        );
    }

    #[test]
    fn needs_sign_in_on_a_running_session_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "NeedsSignIn opens the sign-in window on the running Session"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
            "the sign-in window is the visible Teams launch"
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    struct SettableSessionProbe {
        status: Arc<Mutex<TeamsProbeStatus>>,
    }

    impl TeamsSessionStatusProbe for SettableSessionProbe {
        fn status(&mut self, _account_id: &AccountId, _port: u16) -> TeamsProbeStatus {
            *self.status.lock().expect("probe status")
        }
    }

    #[test]
    fn needs_sign_in_after_the_session_was_connected_opens_the_sign_in_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        assert_eq!(
            spawn.commands().len(),
            1,
            "a connected Session keeps the window closed"
        );

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "NeedsSignIn opens the sign-in window after the Session was connected"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
    }

    #[test]
    fn connected_sign_in_window_restarts_the_account_once_without_a_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            3,
            "the connected sign-in window restarts the Account once"
        );
        assert!(
            commands[2].args.iter().any(|arg| arg == "--headless=new")
                && commands[2]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "that restart is without a window"
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn the_same_sign_in_does_not_cycle_the_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));

        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            3,
            "the same sign-in opens the window once and restarts once"
        );
        assert!(commands[0].args.iter().any(|arg| arg == "--headless=new"));
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
        assert!(
            commands[2].args.iter().any(|arg| arg == "--headless=new")
                && commands[2]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app="))
        );
    }

    #[test]
    fn stop_leaves_the_account_down_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        hub.stop_teams_account(&account_id);
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::Down,
            "Stop leaves the Account down"
        );
        assert!(
            hub.teams_runtime().launch_mode(&account_id).is_none(),
            "Stop closes the Chromium process"
        );
        assert_eq!(
            spawn.commands().len(),
            1,
            "Stop does not start that Account again in this run"
        );
    }

    #[test]
    fn a_process_that_exits_on_its_own_leaves_the_account_down_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();

        spawn.mark_latest_exited();
        hub.reconcile_teams_processes();
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::Down,
            "an exited process leaves the Account down"
        );
        assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
        assert_eq!(
            spawn.commands().len(),
            1,
            "an exit does not start that Account again in this run"
        );
    }

    #[test]
    fn a_closed_window_leaves_the_account_down_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        assert!(
            spawn.commands()[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=")),
            "the sign-in window is open before it is closed"
        );

        spawn.mark_latest_exited();
        hub.reconcile_teams_processes();
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.session_use(&account_id),
            SessionUse::Down,
            "closing the window leaves the Account down"
        );
        assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
        assert_eq!(
            spawn.commands().len(),
            2,
            "closing the window does not open another one in this run"
        );
    }

    #[test]
    fn the_next_interactive_open_starts_the_account_without_a_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.stop_teams_account(&account_id);

        hub.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "the next Hub open starts the Account");
        assert!(
            commands[1].args.iter().any(|arg| arg == "--headless=new")
                && commands[1]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "that start is without a window"
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn the_hub_does_not_remember_a_switched_off_teams_account() {
        let dir = tempfile::tempdir().expect("dir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let before_stop = std::fs::read_to_string(&cfg_path).expect("config");
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.stop_teams_account(&account_id);

        let after_stop = std::fs::read_to_string(&cfg_path).expect("config");
        assert_eq!(
            after_stop, before_stop,
            "Stop does not write a switched-off Teams Account into config"
        );

        let config = xbabel_store::load_config(&cfg_path).expect("reload");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut again = HubController::boot_with_secrets(
            config,
            Some(cfg_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot again");
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let _profiles = attach_recording_runtime(&mut again, spawn.clone());
        again.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 1, "the Account is still configured");
        assert!(
            commands[0].args.iter().any(|arg| arg == "--headless=new")
                && commands[0]
                    .args
                    .iter()
                    .all(|arg| !arg.starts_with("--app=")),
            "the next Hub start tries a windowless Session"
        );
        assert_eq!(again.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn chats_and_calls_hide_the_start_control_while_the_session_is_connected() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        assert!(
            !hub.chats_and_calls_offer_start_control(&account_id),
            "a connected Session has no Chats or Calls start control"
        );
    }

    #[test]
    fn chats_and_calls_show_the_start_control_when_the_session_is_down() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.stop_teams_account(&account_id);

        assert!(
            hub.chats_and_calls_offer_start_control(&account_id),
            "Chats and Calls offer a start control when the Session is down"
        );
    }

    #[test]
    fn chats_and_calls_show_the_start_control_when_the_session_needs_sign_in() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn);
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::NeedsSignIn,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        assert!(
            hub.chats_and_calls_offer_start_control(&account_id),
            "Chats and Calls offer a start control when the Session needs sign-in"
        );
    }

    #[test]
    fn the_chats_and_calls_start_control_opens_the_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.stop_teams_account(&account_id);
        assert!(hub.chats_and_calls_offer_start_control(&account_id));

        hub.open_teams_window_from_chats_or_calls(&account_id);

        let commands = spawn.commands();
        assert_eq!(commands.len(), 2, "the start control opens the window");
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
        assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn a_settings_window_stays_open_when_the_connected_probe_runs_again() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);

        hub.open_teams_window_from_settings(&account_id);
        hub.apply_teams_session_probe(&account_id);

        let commands = spawn.commands();
        assert_eq!(
            commands.len(),
            2,
            "a connected probe does not retract the Settings window"
        );
        assert!(
            commands[1]
                .args
                .iter()
                .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
        );
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Visible)
        );
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn a_connected_probe_does_not_retract_a_settings_window_after_sign_in() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Visible),
            "a connected probe leaves the Settings window open"
        );
        assert!(
            spawn
                .commands()
                .iter()
                .skip(1)
                .all(|command| command.args.iter().all(|arg| arg != "--headless=new")),
            "the Settings window is not replaced by a windowless Session"
        );
    }

    #[test]
    fn stop_closes_the_settings_window_for_the_rest_of_the_run() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
            status: TeamsProbeStatus::Connected,
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);
        let launches_while_open = spawn.commands().len();

        hub.stop_teams_account(&account_id);
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(hub.session_use(&account_id), SessionUse::Down);
        assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
        assert_eq!(
            spawn.commands().len(),
            launches_while_open,
            "Stop does not open the Settings window again in this run"
        );
    }

    #[test]
    fn the_next_hub_start_drops_the_settings_window() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);

        hub.open_hub(HubOpenMode::Interactive);

        let commands = spawn.commands();
        assert!(
            commands.last().is_some_and(|command| {
                command.args.iter().any(|arg| arg == "--headless=new")
                    && command.args.iter().all(|arg| !arg.starts_with("--app="))
            }),
            "the next Hub start tries a windowless Session"
        );
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Headless)
        );

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);
        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Visible),
            "the next Hub start no longer keeps the Settings window"
        );
    }

    #[test]
    fn stop_ends_the_settings_choice_so_sign_in_can_return_windowless() {
        let spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
            .expect("org");
        let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
        hub.open_hub(HubOpenMode::Interactive);
        let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
        hub.set_teams_session_probe(Box::new(SettableSessionProbe {
            status: Arc::clone(&status),
        }));
        let account_id = hub.teams_session_specs()[0].account_id.clone();
        hub.apply_teams_session_probe(&account_id);
        hub.open_teams_window_from_settings(&account_id);
        hub.stop_teams_account(&account_id);
        hub.open_teams_window_from_chats_or_calls(&account_id);

        *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
        hub.apply_teams_session_probe(&account_id);
        *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
        hub.apply_teams_session_probe(&account_id);

        assert_eq!(
            hub.teams_runtime().launch_mode(&account_id),
            Some(TeamsLaunchMode::Headless),
            "Stop ends the Settings window, so sign-in returns to windowless"
        );
    }
}
