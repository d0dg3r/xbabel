//! The Hub's one-second tick: background refreshes, tray and hotkey input, and the repaint decision.

use super::*;

#[path = "desktop_notices.rs"]
pub(crate) mod desktop_notices;

/// SIGTERM to the tray quit path.
pub(crate) mod termination;

impl XbabelHubView {
    /// One pass of the one-second tick. `ticks` counts passes since the Hub started.
    pub(crate) fn hub_tick(&mut self, ticks: u64, cx: &mut Context<Self>) {
        let now = Local::now();
        let day_changed = local_day_changed(self.noted_local_day, now);
        if day_changed {
            self.noted_local_day = now.date_naive();
        }
        let mut repaint_hub_window = false;
        if self.hub.ask_conversation_list() {
            repaint_hub_window = true;
        }
        // Applies a finished background inbox refresh and, for an open Slack Conversation,
        // a finished latest-page load. Does not call Slack history on the caller.
        let inbox_changed = self.hub.refresh_stream(now.hour() as u8);
        let directory_changed = self.hub.refresh_search();
        if HubController::personal_listing_poll_due(ticks) {
            self.hub.refresh_personal_conversations();
        }
        self.hub.set_presence_clock(now.timestamp());
        self.hub.request_missing_direct_presence();
        let presence_changed = self.hub.apply_background_direct_presence();
        self.hub.request_open_thread_media();
        self.poll_manual_news_feed_refresh(cx);
        self.poll_chat_media(cx);
        self.report_drawn_call_tiles();
        repaint_hub_window |= self.hub.poll_voice_messages();
        repaint_hub_window |= self.poll_jitsi_call();
        repaint_hub_window |= self.poll_call_rings(now.hour() as u8);
        repaint_hub_window |= self.hub.check_alone_in_meeting(std::time::Instant::now());
        repaint_hub_window |= self.hub.poll_call_chat_history();
        repaint_hub_window |= self.hub.poll_open_read_receipts();
        repaint_hub_window |= self.hub.poll_chat_actions();
        repaint_hub_window |= self.hub.poll_message_reminders(now.timestamp());
        repaint_hub_window |= self.hub.poll_open_history();
        self.clear_saved_edit(cx);
        repaint_hub_window |= self.hub.poll_call_transcripts();
        let _ = self.hub.apply_transcript_retention(now.timestamp());
        if let Some(notice) = self.hub.take_transcript_ready_notice(now.hour() as u8) {
            let _ = notify_rust::Notification::new()
                .summary(&notice.summary)
                .body(&notice.body)
                .show();
        }
        repaint_hub_window |= self.hub.poll_transcript_models();
        if let Some(outcome) = self.hub.poll_babelfish() {
            self.apply_babelfish_outcome(outcome);
            repaint_hub_window = true;
        }
        self.poll_background_avatars(cx);
        if inbox_changed || directory_changed || presence_changed {
            cx.notify();
        }
        if self.hub.active_stage().is_some()
            || self.hub.call_video_account().is_some()
            || self.hub.call_banner().is_some()
            || ticks.is_multiple_of(30)
            || day_changed
        {
            repaint_hub_window = true;
        }
        repaint_hub_window |= self.hub.take_teams_session_starts();
        if let Some(notice) = self.hub.take_teams_launch_notice() {
            self.onboarding_status = Some(onboarding_notice(notice, false));
            repaint_hub_window = true;
        }
        self.hub.take_teams_graph_tokens();
        if self.hub.take_slack_boot_probes() {
            repaint_hub_window = true;
        }
        if let Some(result) = self.hub.take_slack_reauthentication() {
            if let Err(err) = result {
                self.onboarding_status = Some(onboarding_notice(
                    self.hub.settings_reauthentication_failure(&err.to_string()),
                    true,
                ));
            }
            repaint_hub_window = true;
        }
        if let Some(result) = self.hub.take_slack_user_token_paste() {
            let open = self.hub.release_slack_paste_attempt();
            match result {
                Ok(slack_id) => {
                    let label = self
                        .hub
                        .config()
                        .slack_accounts
                        .iter()
                        .find(|account| account.id == slack_id)
                        .map_or_else(|| slack_id.clone(), |account| account.name.clone());
                    if open {
                        self.show_connected_slack_account(&slack_id, &label);
                    }
                    self.trigger_sync(cx);
                }
                Err(err) if open => self.show_slack_failure(&err.to_string(), &[]),
                Err(err) => {
                    let _ = self.hub.settings_connect_failure(
                        OnboardingProviderKind::Slack,
                        &err.to_string(),
                        &[],
                    );
                }
            }
            repaint_hub_window = true;
        }
        self.start_google_grant_read(cx);
        self.start_calendar_refetch(cx);
        repaint_hub_window |= self.hub.take_own_presence_reads();
        repaint_hub_window |= self.hub.take_presence_choice_answers();
        if ticks.is_multiple_of(15) {
            self.poll_and_notify_reminders(cx);
        }
        let notice_show = self.apply_desktop_notice_clicks() | self.apply_external_link(now, cx);
        let shell_decisions = apply_status_notifier_clicks(self);
        let mut menu_show = false;
        let mut end_process = false;
        for row in linux_tray::take_status_notifier_rows() {
            if matches!(row, xbabel_core::TrayMenuRow::PresenceChoice { .. }) {
                repaint_hub_window = true;
            }
            match self.hub.choose_tray_row(&row) {
                Ok(Some(xbabel_core::TrayShellRequest::Show)) => menu_show = true,
                Ok(Some(xbabel_core::TrayShellRequest::EndProcess)) => {
                    end_process = true;
                }
                Ok(None) | Err(_) => {}
            }
        }
        // A quit during a Call hung it up and waits until the hangup had time to leave.
        end_process |= self.hub.take_due_quit();
        end_process |= termination::poll_termination(&mut self.hub);
        if menu_show {
            self.hub
                .apply_window_visibility(xbabel_core::TrayPointerDecision::Show);
            self.window_focused = true;
        }
        for id in linux_hotkeys::take_portal_shortcut_presses() {
            let _ = self.hub.dispatch_hotkey(id);
        }
        linux_hotkeys::apply_portal_grant(&mut self.hub);
        self.hub.sync_tray();
        let showed_hub_window = menu_show
            || notice_show
            || shell_decisions
                .iter()
                .any(|decision| matches!(decision, xbabel_core::TrayPointerDecision::Show));
        let entity_id = cx.entity_id();
        let _ = cx.with_window(entity_id, |window, cx| {
            if menu_show || notice_show {
                apply_hub_window_on_shell(window, cx, xbabel_core::TrayPointerDecision::Show);
            }
            for decision in shell_decisions {
                apply_hub_window_on_shell(window, cx, decision);
            }
        });
        if end_process {
            cx.quit();
        }
        if self.hub.hub_window_visible() && (repaint_hub_window || showed_hub_window) {
            cx.notify();
        }
    }

    /// Every tick: the **Call** rings and **Call** ends the background page reads finished,
    /// with the desktop note for a ring. `true` when the **Call** banner changed.
    pub(crate) fn poll_call_rings(&mut self, local_hour: u8) -> bool {
        let banner_before = self
            .hub
            .call_banner()
            .map(|banner| (banner.account_id.clone(), banner.state));
        if let Some(alert) = self.hub.poll_calls(local_hour)
            && alert.desktop
        {
            desktop_notices::show_desktop_call_notice(
                self.hub.desktop_call_summary(),
                self.hub.desktop_call_body(),
                alert.sound,
            );
        }
        let banner_after = self
            .hub
            .call_banner()
            .map(|banner| (banner.account_id.clone(), banner.state));
        banner_before != banner_after
    }

    /// Opens a link another application handed over (hub-upstream-ui-ports 40). `true` when that
    /// shows the window.
    fn apply_external_link(&mut self, now: DateTime<Local>, cx: &mut Context<Self>) -> bool {
        let step = match process_cmd::link_handover::take_link() {
            Some(link) => self.hub.receive_external_link(&link, now.timestamp()),
            None => self.hub.poll_external_link(now.timestamp()),
        };
        match step {
            None => return false,
            Some(controller::ExternalLinkStep::NotOpened { summary, body }) => {
                let _ = notify_rust::Notification::new()
                    .summary(summary)
                    .body(body)
                    .show();
                return false;
            }
            Some(controller::ExternalLinkStep::MeetingShown { url }) => {
                let input = self.meeting_link_input.clone();
                let entity_id = cx.entity_id();
                let _ = cx.with_window(entity_id, |window, cx| {
                    input.update(cx, |input, cx| input.set_value(url, window, cx));
                });
            }
            Some(controller::ExternalLinkStep::StreamOpened) => {}
        }
        self.hub
            .apply_window_visibility(xbabel_core::TrayPointerDecision::Show);
        self.window_focused = true;
        true
    }

    /// Takes finished desktop notice clicks and asks the **Hub** where each one opens.
    /// `true` when a click showed the window.
    fn apply_desktop_notice_clicks(&mut self) -> bool {
        let clicks = desktop_notices::take_desktop_notice_clicks();
        if clicks.is_empty() {
            return false;
        }
        for click in clicks {
            match click {
                desktop_notices::DesktopNoticeClick::Chat {
                    account_id,
                    conversation_id,
                } => {
                    let _ = self
                        .hub
                        .open_desktop_chat_notice(&account_id, &conversation_id);
                }
                desktop_notices::DesktopNoticeClick::Reminder { event_id } => {
                    self.hub.open_desktop_reminder_notice(&event_id);
                }
                desktop_notices::DesktopNoticeClick::Call => {
                    self.hub.open_desktop_call_notice();
                }
            }
        }
        self.hub
            .apply_window_visibility(xbabel_core::TrayPointerDecision::Show);
        self.window_focused = true;
        true
    }
}
