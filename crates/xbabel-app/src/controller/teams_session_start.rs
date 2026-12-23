//! A Teams **Session** start off the UI side: the **Hub** begins it and returns, the tick
//! takes the finished start. Only a taken start is a live **Session**.

use xbabel_teams::session::TeamsLaunchMode;

use super::session_lifecycle::{SteadyTeamsWindow, TeamsWindow};
use super::*;

impl HubController {
    /// The interactive **Hub** open: begins every Teams **Account**'s windowless **Session** in
    /// this call. Never waits for Chromium.
    pub(super) fn begin_windowless_teams_sessions(&mut self) {
        let specs = self.teams_session_specs();
        for spec in &specs {
            self.teams_launches.remove(&spec.account_id);
        }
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
    /// only the latest begin can be taken, and a shell launch it replaces shows no notice.
    /// `entry_url` is the meeting URL while a **MeetingStage** borrows the **Session**.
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
        self.teams_launches.remove(account_id);
        let teams = self
            .teams_runtime
            .as_mut()
            .ok_or_else(|| ProviderError::new(missing_session))?;
        let entry_url = entry_url.unwrap_or(spec.entry_url());
        teams.begin_session_start(&spec, mode, entry_url)?;
        Ok(())
    }

    /// This **Account** already has its window: a sign-in may be half done in it, so the
    /// controls that open the window leave that Chromium alone.
    pub(super) fn keeps_teams_window(&self, account_id: &AccountId) -> bool {
        self.teams_runtime
            .as_ref()
            .is_some_and(|runtime| runtime.has_window(account_id))
    }

    /// The user asked for the window. `true` when it is already there: it comes to the front.
    pub(super) fn shows_kept_teams_window(&self, account_id: &AccountId) -> bool {
        let kept = self.keeps_teams_window(account_id);
        if kept && let Some(runtime) = self.teams_runtime.as_ref() {
            runtime.bring_to_front(account_id);
        }
        kept
    }

    /// Settings opens the window on a connected Session and keeps it across a connected probe.
    pub(crate) fn open_teams_window_from_settings(&mut self, account_id: &AccountId) {
        // A window the user closed since the last round is gone: this click opens a new one.
        self.reconcile_teams_processes();
        if self.shows_kept_teams_window(account_id) {
            let settings = SteadyTeamsWindow::Settings;
            let kept = match self.teams_window_mode(account_id) {
                TeamsWindow::Call(_) => TeamsWindow::Call(settings),
                TeamsWindow::Meeting(_) => TeamsWindow::Meeting(settings),
                TeamsWindow::Steady(_) => TeamsWindow::Steady(settings),
            };
            self.remember_window(account_id, kept);
            return;
        }
        if self
            .begin_teams_restart(account_id, TeamsLaunchMode::Visible, None)
            .is_ok()
        {
            self.remember_window(account_id, TeamsWindow::Steady(SteadyTeamsWindow::Settings));
        }
    }

    /// Chats and Calls open the window only when that start control is shown.
    pub(crate) fn open_teams_window_from_chats_or_calls(&mut self, account_id: &AccountId) {
        self.reconcile_teams_processes();
        if !self.chats_and_calls_offer_start_control(account_id)
            || self.shows_kept_teams_window(account_id)
        {
            return;
        }
        let _ = self.begin_teams_restart(account_id, TeamsLaunchMode::Visible, None);
    }

    /// Stops this **Account**'s Chromium, also a start not taken yet; a shell launch it stops
    /// shows no notice.
    pub(super) fn stop_teams_session(&mut self, account_id: &AccountId) {
        self.teams_launches.remove(account_id);
        if let Some(teams) = self.teams_runtime.as_mut() {
            teams.stop_session(account_id);
        }
    }

    /// The onboarding and Settings launch of the shell: begins this **Account**'s start in
    /// `mode` and returns at once. The «gestartet» notice follows on the tick that takes it
    /// ([`Self::take_teams_launch_notice`]).
    pub(crate) fn launch_teams_session(
        &mut self,
        account_id: &AccountId,
        mode: TeamsLaunchMode,
    ) -> Result<(), ProviderError> {
        self.begin_teams_restart(account_id, mode, None)?;
        self.teams_launches.insert(account_id.clone());
        Ok(())
    }

    /// The notice of the last taken shell launch, once.
    pub(crate) fn take_teams_launch_notice(&mut self) -> Option<String> {
        self.teams_launch_notice.take()
    }

    /// The notice of a Teams **Session** start that failed with `message`, for the shell and
    /// the tick alike.
    pub(crate) fn teams_start_failure_notice(&self, message: &str) -> String {
        format!(
            "{}: {}",
            self.teams_start_failed(),
            self.settings_shown_message(message)
        )
    }

    fn note_teams_launch_taken(&mut self, account_id: &AccountId, outcome: Result<(), &str>) {
        if !self.teams_launches.remove(account_id) {
            return;
        }
        self.teams_launch_notice = Some(match outcome {
            Ok(()) => {
                let partition = self
                    .teams_session_specs()
                    .into_iter()
                    .find(|spec| &spec.account_id == account_id)
                    .map(|spec| spec.partition_name)
                    .unwrap_or_else(|| account_id.0.clone());
                let with_window =
                    self.teams_runtime().launch_mode(account_id) == Some(TeamsLaunchMode::Visible);
                self.settings_teams_started(&partition, with_window)
            }
            Err(message) => self.teams_start_failure_notice(message),
        });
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
                    self.note_teams_launch_taken(&account_id, Ok(()));
                }
                Err(err) => {
                    self.note_teams_launch_taken(&account_id, Err(&err.message));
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
                .settings_teams_session_status(account_id)
                .unwrap_or_else(|| self.settings_teams_inactive().into()),
        }
    }
}
