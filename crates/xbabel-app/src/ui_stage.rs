use super::*;

/// Polls the native Jitsi **Call**, retries a join that waits for its host, and returns the
/// stage status the shell shows next: the notice the **Hub** returned after a fallback, then a
/// **StartNotice**, then a failed write, otherwise the line already shown.
pub(crate) fn poll_meeting_notice(
    hub: &mut HubController,
    shown: Option<String>,
    now_epoch_secs: i64,
) -> Option<String> {
    hub.poll_jitsi_call_events();
    hub.retry_jitsi_waiting(now_epoch_secs);
    hub.take_meeting_notice()
        .or_else(|| hub.take_start_notice())
        .or_else(|| hub.take_store_failure_notice())
        .or(shown)
}

impl XbabelHubView {
    /// Shows a failed write in the status line (hub-store-resilience). A success changes nothing.
    pub(crate) fn show_write<T, E: std::fmt::Display>(&mut self, written: Result<T, E>) {
        if let Err(err) = written {
            self.stage_status = Some(self.hub.settings_write_failed(&err));
        }
    }

    /// Every tick: apply the Jitsi **Call**'s events, retry a join waiting for its host, show
    /// a fallback notice, a **StartNotice** or a failed write, and clear reactions shown long enough. `true` repaints.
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
    /// The onboarding and Settings launch: begins the start through the **Hub** and returns at
    /// once; the «gestartet» notice follows on the tick that takes it.
    pub(crate) fn launch_teams_session(&mut self, spec: &TeamsSessionSpec, mode: TeamsLaunchMode) {
        if let Err(err) = self.hub.launch_teams_session(&spec.account_id, mode) {
            self.onboarding_status = Some(onboarding_notice(
                self.hub.teams_start_failure_notice(&err.message),
                false,
            ));
        }
    }
    pub(crate) fn probe_teams_account_session(&mut self, account_id: &xbabel_core::AccountId) {
        match self.hub.teams_runtime_mut().probe(account_id) {
            Ok(probe) => {
                self.hub.refresh_teams_graph_tokens();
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
    pub(crate) fn join_meeting(&mut self, event_id: &str, cx: &mut Context<Self>) {
        self.join_meeting_with(event_id, controller::MeetingSound::Computer, cx);
    }

    /// Join with the microphone and speaker of this computer or of the room.
    pub(crate) fn join_meeting_with(
        &mut self,
        event_id: &str,
        sound: controller::MeetingSound,
        cx: &mut Context<Self>,
    ) {
        self.hub.select_event(event_id);
        let now_secs = Utc::now().timestamp();
        let joined = self.hub.join_event_meeting_with(event_id, sound, now_secs);
        match joined {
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
            crate::hub_tick::desktop_notices::show_desktop_reminder_notice(
                &format!("xbabel: {}", rem.title),
                &body,
                rem.event_id.clone(),
            );
        }
        let local_hour = Local::now().hour() as u8;
        self.hub.poll_teams_sessions();
        self.hub.refresh_live_inbox_at(local_hour);
        let banner_before = self
            .hub
            .call_banner()
            .map(|banner| (banner.account_id.clone(), banner.state));
        self.hub.follow_call_state();
        for alert in self.hub.take_message_alerts() {
            if alert.desktop {
                crate::hub_tick::desktop_notices::show_desktop_chat_notice(
                    self.hub.desktop_message_summary(),
                    self.hub.desktop_message_body(),
                    alert.sound,
                    alert.account_id.clone(),
                    alert.conversation_id.clone(),
                );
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
