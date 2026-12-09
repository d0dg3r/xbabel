//! The health of each running Teams **Session** reaches the **Hub** off the tick. The page
//! probe runs in the background of the Teams **Session** manager.

use super::*;

impl HubController {
    /// The 15-second round: applies the health of each probe that finished since the last
    /// round, then starts a background health probe per running Teams **Session**. It never
    /// waits for a page.
    pub(crate) fn refresh_teams_session_health(&mut self) {
        self.apply_finished_session_probes();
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

    /// A probe that cannot reach the page leaves the **Session** offline. A probe of a
    /// **Session** that stopped since is dropped.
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
        }
    }
}
