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
}
