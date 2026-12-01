use super::*;

impl XbabelHubView {
    pub(crate) fn launch_teams_session(&mut self, spec: &TeamsSessionSpec, mode: TeamsLaunchMode) {
        match self.teams_sessions.start_session(spec, mode) {
            Ok(port) => {
                let mode_label = match mode {
                    TeamsLaunchMode::Visible => "Visible-Login",
                    TeamsLaunchMode::Headless => "Headless",
                };
                self.onboarding_status = Some(format!(
                    "Teams Session '{}' ({mode_label}, CDP :{port}) gestartet — zero tokens auf Disk.",
                    spec.partition_name
                ));
            }
            Err(err) => self.onboarding_status = Some(format!("Teams Start fehlgeschlagen: {err}")),
        }
    }
    pub(crate) fn probe_teams_account_session(&mut self, account_id: &xbabel_core::AccountId) {
        match self.teams_sessions.probe(account_id) {
            Ok(probe) => {
                if let Ok(Some(token)) = self.teams_sessions.read_graph_token(account_id) {
                    let _ = install_runtime_graph_token(self.hub.secrets_mut(), account_id, &token);
                }
                let health = match probe.session_health() {
                    xbabel_core::SessionHealth::Connected => "Connected",
                    xbabel_core::SessionHealth::NeedsSignIn => "NeedsSignIn",
                    xbabel_core::SessionHealth::Offline => "Offline",
                };
                self.onboarding_status = Some(format!(
                    "Teams Probe ({}): {health} | MSAL Keys={} | Cookie msal.cache.encryption={}",
                    account_id.0, probe.storage.msal_keys, probe.has_msal_encryption_cookie
                ));
            }
            Err(err) => self.onboarding_status = Some(format!("Teams Probe: {err}")),
        }
    }
    pub(crate) fn join_meeting(&mut self, event_id: &str, cx: &mut Context<Self>) {
        self.hub.select_event(event_id);
        let now_secs = Utc::now().timestamp();
        match self.hub.join_event_meeting(event_id, now_secs) {
            Ok(_) => self.stage_status = None,
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }
    pub(crate) fn toggle_stage_mute(&mut self, cx: &mut Context<Self>) {
        match self.hub.toggle_stage_mute() {
            Ok(status) => self.stage_status = Some(format!("Mikrofon: {status}")),
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }
    pub(crate) fn leave_stage(&mut self, cx: &mut Context<Self>) {
        match self.hub.leave_stage() {
            Ok(()) => self.stage_status = None,
            Err(err) => self.stage_status = Some(err.to_string()),
        }
        cx.notify();
    }
    pub(crate) fn poll_and_notify_reminders(&mut self, cx: &mut Context<Self>) {
        let now_secs = Utc::now().timestamp();
        let local_hour = Local::now().hour() as u8;
        let due = self.hub.poll_reminders(now_secs, local_hour);
        for rem in &due {
            let mins = (rem.seconds_until_start + 59) / 60;
            let body = if let Some(link) = &rem.primary_link {
                format!("Beginnt in ~{mins} Min ({})", platform_label(link.platform))
            } else {
                format!("Beginnt in ~{mins} Min")
            };
            let _ = notify_rust::Notification::new()
                .summary(&format!("xbabel: {}", rem.title))
                .body(&body)
                .show();
        }
        if !due.is_empty() || self.hub.active_reminder().is_some() {
            cx.notify();
        }
    }
}
