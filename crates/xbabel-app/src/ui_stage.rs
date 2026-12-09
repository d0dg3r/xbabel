use super::*;

/// Polls the native Jitsi **Call**, retries a join that waits for its host, and returns the
/// stage status the shell shows next: the notice the **Hub** returned after a fallback,
/// otherwise the line already shown.
pub(crate) fn poll_meeting_notice(
    hub: &mut HubController,
    shown: Option<String>,
    now_epoch_secs: i64,
) -> Option<String> {
    hub.poll_jitsi_call_events();
    hub.retry_jitsi_waiting(now_epoch_secs);
    hub.take_meeting_notice().or(shown)
}

impl XbabelHubView {
    /// Every tick: apply the Jitsi **Call**'s events, retry a join waiting for its host, show
    /// a fallback notice, and clear reactions shown long enough. `true` repaints.
    pub(crate) fn poll_jitsi_call(&mut self) -> bool {
        let before = (self.stage_status.clone(), self.hub.jitsi_join_wait());
        let now = Utc::now().timestamp();
        let reaction_cleared = self.hub.expire_call_reactions(now);
        self.stage_status = poll_meeting_notice(&mut self.hub, self.stage_status.take(), now);
        reaction_cleared || before != (self.stage_status.clone(), self.hub.jitsi_join_wait())
    }
    /// «Beitreten» on the topbar pill.
    pub(crate) fn join_topbar_meeting(&mut self, event_id: &str, cx: &mut Context<Self>) {
        match self
            .hub
            .join_event_meeting(event_id, Utc::now().timestamp())
        {
            Ok(()) => self.stage_status = None,
            Err(err) => self.stage_status = Some(self.hub.settings_shown_message(&err.to_string())),
        }
        cx.notify();
    }
    pub(crate) fn launch_teams_session(&mut self, spec: &TeamsSessionSpec, mode: TeamsLaunchMode) {
        match self.hub.teams_runtime_mut().start_session(spec, mode) {
            Ok(port) => {
                // Library Provider owns Chat / Presence / Call; page bridge is not attached.
                self.hub.note_live_session(spec.account_id.clone(), port);
                self.hub.refresh_live_inbox();
                self.refresh_teams_graph_tokens();
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_teams_started(
                        &spec.partition_name,
                        mode == TeamsLaunchMode::Visible,
                    ),
                    false,
                ));
            }
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    format!(
                        "{}: {}",
                        self.hub.teams_start_failed(),
                        self.hub.settings_shown_message(&err.to_string())
                    ),
                    false,
                ));
            }
        }
    }
    pub(crate) fn probe_teams_account_session(&mut self, account_id: &xbabel_core::AccountId) {
        match self.hub.teams_runtime_mut().probe(account_id) {
            Ok(probe) => {
                if let Ok(Some(token)) = self.hub.teams_runtime_mut().read_graph_token(account_id) {
                    let _ = install_runtime_graph_token(self.hub.secrets_mut(), account_id, &token);
                }
                let health = probe.session_health();
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_teams_check_result(
                        health == xbabel_core::SessionHealth::Connected,
                        health == xbabel_core::SessionHealth::NeedsSignIn,
                    ),
                    false,
                ));
            }
            Err(err) => {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.visible_failure(&err.to_string()),
                    true,
                ))
            }
        }
    }
    pub(crate) fn refresh_teams_graph_tokens(&mut self) {
        let account_ids: Vec<_> = self
            .hub
            .teams_session_specs()
            .iter()
            .map(|spec| spec.account_id.clone())
            .collect();
        for account_id in account_ids {
            if self.hub.teams_runtime().launch_mode(&account_id).is_none() {
                continue;
            }
            match self.hub.teams_runtime_mut().read_graph_token(&account_id) {
                Ok(Some(token)) => {
                    let _ =
                        install_runtime_graph_token(self.hub.secrets_mut(), &account_id, &token);
                }
                Ok(None) => {
                    let _ = self
                        .hub
                        .secrets_mut()
                        .delete_secret(&xbabel_core::outlook_graph_secret_key(&account_id));
                }
                Err(_) => {}
            }
        }
    }
    pub(crate) fn join_meeting(&mut self, event_id: &str, cx: &mut Context<Self>) {
        self.hub.select_event(event_id);
        let now_secs = Utc::now().timestamp();
        match self.hub.join_event_meeting(event_id, now_secs) {
            Ok(_) => self.stage_status = None,
            Err(err) => self.stage_status = Some(self.hub.settings_shown_message(&err.to_string())),
        }
        cx.notify();
    }
    pub(crate) fn toggle_stage_mute(&mut self, cx: &mut Context<Self>) {
        match self.hub.toggle_stage_mute() {
            Ok(status) => {
                self.stage_status = Some(format!(
                    "{}: {status}",
                    self.hub.meeting_stage_microphone_label()
                ))
            }
            Err(err) => self.stage_status = Some(self.hub.settings_shown_message(&err.to_string())),
        }
        cx.notify();
    }
    pub(crate) fn leave_stage(&mut self, cx: &mut Context<Self>) {
        match self.hub.leave_stage() {
            Ok(()) => self.stage_status = None,
            Err(err) => self.stage_status = Some(self.hub.settings_shown_message(&err.to_string())),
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
                self.hub
                    .desktop_reminder(mins, Some(platform_label(link.platform)))
            } else {
                self.hub.desktop_reminder(mins, None)
            };
            let _ = notify_rust::Notification::new()
                .summary(&format!("xbabel: {}", rem.title))
                .body(&body)
                .show();
        }
        let local_hour = Local::now().hour() as u8;
        self.hub.poll_teams_sessions();
        for spec in self.hub.teams_session_specs() {
            if self
                .hub
                .teams_runtime()
                .launch_mode(&spec.account_id)
                .is_some()
            {
                let health = self
                    .hub
                    .teams_runtime_mut()
                    .session_health(&spec.account_id);
                self.hub.observe_session_health(&spec.account_id, health);
            }
        }
        self.refresh_teams_graph_tokens();
        self.hub.refresh_live_inbox_at(local_hour);
        let banner_before = self
            .hub
            .call_banner()
            .map(|banner| (banner.account_id.clone(), banner.state));
        self.hub.follow_call_state();
        for alert in self.hub.take_message_alerts() {
            if alert.desktop {
                let mut note = notify_rust::Notification::new();
                note.summary(self.hub.desktop_message_summary())
                    .body(self.hub.desktop_message_body());
                if alert.sound {
                    note.sound_name("message-new-instant");
                }
                let _ = note.show();
            }
        }
        if let Some(alert) = self.hub.poll_calls(local_hour) {
            if alert.desktop {
                let mut note = notify_rust::Notification::new();
                note.summary(self.hub.desktop_call_summary())
                    .body(self.hub.desktop_call_body());
                if alert.sound {
                    note.sound_name("phone-incoming-call");
                }
                let _ = note.show();
            }
            if self.hub.hub_window_visible() {
                cx.notify();
            }
        }
        let banner_after = self
            .hub
            .call_banner()
            .map(|banner| (banner.account_id.clone(), banner.state));
        if banner_before != banner_after && self.hub.hub_window_visible() {
            cx.notify();
        }
        if self.hub.hub_window_visible()
            && (!due.is_empty() || self.hub.active_reminder().is_some())
        {
            cx.notify();
        }
    }
}
