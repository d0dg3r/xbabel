//! The health of each running Teams **Session** reaches the **Hub** off the tick. The page
//! probe runs in the background of the Teams **Session** manager.

use super::*;

impl HubController {
    /// The 15-second round: starts a background health probe per running Teams **Session**.
    /// It never waits for a page.
    pub(crate) fn refresh_teams_session_health(&mut self) {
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
}
