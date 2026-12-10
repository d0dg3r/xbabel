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

    /// Begins the restart of this **Account**'s one Chromium in `mode` and returns at once; the
    /// tick takes it like any start. A later begin for the same **Account** stops this one, so
    /// only the latest begin can be taken. `entry_url` is the meeting URL while a
    /// **MeetingStage** borrows the **Session**.
    pub(super) fn begin_teams_restart(
        &mut self,
        account_id: &AccountId,
        mode: TeamsLaunchMode,
        entry_url: Option<&str>,
    ) -> Result<(), ProviderError> {
        let spec = self
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
            .ok_or_else(|| ProviderError::new(self.settings_teams_account_missing()))?;
        let missing_session = self.settings_teams_session_missing();
        let teams = self
            .teams_runtime
            .as_mut()
            .ok_or_else(|| ProviderError::new(missing_session))?;
        let entry_url = entry_url.unwrap_or(spec.entry_url());
        teams.begin_session_start(&spec, mode, entry_url)?;
        Ok(())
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

    /// The **Session** state the Settings **Account** list shows for this Teams **Account**:
    /// with or without a window, «Teams startet…» while its start is pending, the notice of a
    /// failed start, or inactive.
    pub(crate) fn teams_session_state(&self, account_id: &AccountId) -> String {
        let runtime = self.teams_runtime();
        match runtime.launch_mode(account_id) {
            Some(TeamsLaunchMode::Visible) => self.settings_teams_active_with_window().into(),
            Some(TeamsLaunchMode::Headless) => self.settings_teams_active_without_window().into(),
            None if runtime.session_start_pending(account_id) => {
                self.settings_teams_starting().into()
            }
            None => self
                .teams_start_status(account_id)
                .unwrap_or_else(|| self.settings_teams_inactive().into()),
        }
    }
}
