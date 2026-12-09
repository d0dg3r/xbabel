//! The 15-second Teams **Session** round. The page probe and the Graph access token read run
//! in the background of the Teams **Session** manager; the round never waits for a page.

use super::session_lifecycle::TeamsProbeStatus;
use super::*;

impl HubController {
    /// The 15-second round: a closed window or an exit stays down, the health of each probe
    /// that finished since the last round applies, then each running Teams **Session** starts
    /// a background health probe and a background Graph access token read.
    pub(crate) fn poll_teams_sessions(&mut self) {
        self.reconcile_teams_processes();
        self.apply_finished_session_probes();
        self.begin_session_probes();
        self.refresh_teams_graph_tokens();
    }

    fn begin_session_probes(&mut self) {
        let accounts: Vec<AccountId> = self
            .teams_session_specs()
            .into_iter()
            .map(|spec| spec.account_id)
            .collect();
        let Some(runtime) = self.teams_runtime.as_mut() else {
            return;
        };
        for account_id in &accounts {
            if runtime.launch_mode(account_id).is_some() {
                runtime.begin_session_probe(account_id);
            }
        }
    }

    /// A finished probe sets the health badge and the window rules (a sign-in window opens,
    /// a connected sign-in window closes). A probe that cannot reach the page leaves the
    /// **Session** offline and its window as it is. A probe of a **Session** that stopped since is dropped.
    fn apply_finished_session_probes(&mut self) {
        let Some(runtime) = self.teams_runtime.as_mut() else {
            return;
        };
        let finished: Vec<(AccountId, SessionHealth)> = runtime
            .take_session_probes()
            .into_iter()
            .filter(|(account_id, _)| runtime.launch_mode(account_id).is_some())
            .map(|(account_id, probe)| {
                let health = probe
                    .map(|probe| probe.session_health())
                    .unwrap_or(SessionHealth::Offline);
                (account_id, health)
            })
            .collect();
        for (account_id, health) in finished {
            self.observe_session_health(&account_id, health);
            let status = match health {
                SessionHealth::Connected => TeamsProbeStatus::Connected,
                SessionHealth::NeedsSignIn => TeamsProbeStatus::NeedsSignIn,
                SessionHealth::Offline => TeamsProbeStatus::Loading,
            };
            self.apply_teams_probe_status(&account_id, status);
        }
    }
}
