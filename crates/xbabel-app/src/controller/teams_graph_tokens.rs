//! The Graph access token of each running Teams **Session** reaches the keyring off the tick.
//! The page read runs in the background of the Teams **Session** manager (ADR-0004 / ADR-0018).

use super::*;

impl HubController {
    /// The 15-second round: starts a background Graph access token read per running Teams
    /// **Session**. It never waits for a page.
    pub(crate) fn refresh_teams_graph_tokens(&mut self) {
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
                runtime.begin_graph_token_read(account_id);
            }
        }
    }
}
