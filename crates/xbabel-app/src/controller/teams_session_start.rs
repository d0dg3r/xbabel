//! A Teams **Session** start off the UI side: the **Hub** begins it and returns, the tick
//! takes the finished start. Only a taken start is a live **Session**.

use xbabel_teams::session::TeamsLaunchMode;

use super::*;

impl HubController {
    /// The interactive **Hub** open: begins every Teams **Account**'s windowless **Session** in
    /// this call. Never waits for Chromium.
    pub(super) fn begin_windowless_teams_sessions(&mut self) {
        let specs = self.teams_session_specs();
        let Some(runtime) = self.teams_runtime.as_mut() else {
            return;
        };
        for spec in specs {
            if let Err(err) =
                runtime.begin_session_start(&spec, TeamsLaunchMode::Headless, spec.entry_url())
            {
                self.teams_start_errors.insert(spec.account_id, err.message);
            }
        }
    }

    /// Every tick: the Teams **Session** starts that finished since the last tick. A started
    /// one is live from now on: the live Teams bridge connects to it and its Graph access
    /// token read begins. A failed one shows its notice. Never waits. `true` when one changed.
    pub(crate) fn take_teams_session_starts(&mut self) -> bool {
        let Some(runtime) = self.teams_runtime.as_mut() else {
            return false;
        };
        let taken = runtime.take_session_starts();
        let changed = !taken.is_empty();
        for (account_id, outcome) in taken {
            match outcome {
                Ok(port) => {
                    self.teams_start_errors.remove(&account_id);
                    self.note_live_session(account_id.clone(), port);
                    if let Some(runtime) = self.teams_runtime.as_mut() {
                        runtime.begin_graph_token_read(&account_id);
                    }
                }
                Err(err) => {
                    self.teams_start_errors.insert(account_id, err.message);
                }
            }
        }
        changed
    }
}
