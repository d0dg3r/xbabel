use super::*;

impl HubController {
    pub fn active_stage(&self) -> Option<&ActiveStageInfo> {
        self.active_stage.as_ref()
    }
    pub fn join_event_meeting(
        &mut self,
        event_id: &str,
        now_epoch_secs: i64,
    ) -> Result<&ActiveStageInfo, ProviderError> {
        let event = self
            .cached_events
            .iter()
            .find(|ev| ev.id == event_id)
            .cloned()
            .ok_or_else(|| ProviderError::new(format!("Termin '{event_id}' nicht gefunden")))?;
        let link =
            event.meeting_links.first().cloned().ok_or_else(|| {
                ProviderError::new("Termin enthält keinen erkannten Meeting-Link")
            })?;
        let context = self.resolve_event_context(&event);
        let account_id = self.resolve_stage_account(&event, link.platform, context);

        self.stage
            .open_stage_in_context(&account_id, context, &link)?;
        self.reminders.dismiss(&event.id);
        self.pending_reminders
            .retain(|rem| rem.event_id != event.id);

        self.active_stage = Some(ActiveStageInfo {
            event_id: event.id,
            title: event.title,
            account_id,
            context,
            link,
            started_epoch_secs: now_epoch_secs,
            muted: false,
        });
        Ok(self.active_stage.as_ref().expect("just set"))
    }
    pub fn toggle_stage_mute(&mut self) -> Result<String, ProviderError> {
        let status = self.stage.toggle_mute()?;
        if let Some(stage) = self.active_stage.as_mut() {
            stage.muted = !stage.muted;
        }
        Ok(status)
    }
    pub fn leave_stage(&mut self) -> Result<(), ProviderError> {
        self.stage.close_stage()?;
        self.active_stage = None;
        Ok(())
    }
    pub fn poll_reminders(&mut self, now_epoch_secs: i64, local_hour: u8) -> Vec<DueReminder> {
        let with_context: Vec<(UnifiedEvent, ContextKind)> = self
            .cached_events
            .iter()
            .map(|ev| (ev.clone(), self.resolve_event_context(ev)))
            .collect();
        let work_quiet = QuietHoursWindow {
            enabled: self.config.work_quiet_hours.enabled,
            active_start_hour: self.config.work_quiet_hours.active_start_hour,
            active_end_hour: self.config.work_quiet_hours.active_end_hour,
        };
        let personal_quiet = QuietHoursWindow {
            enabled: self.config.personal_quiet_hours.enabled,
            active_start_hour: self.config.personal_quiet_hours.active_start_hour,
            active_end_hour: self.config.personal_quiet_hours.active_end_hour,
        };
        let due = self.reminders.poll_with_quiet_hours(
            &with_context,
            now_epoch_secs,
            local_hour,
            work_quiet,
            personal_quiet,
        );
        self.pending_reminders.retain(|rem| {
            let until = rem.start_epoch_secs - now_epoch_secs;
            until >= -60
        });
        for item in &due {
            if !self
                .pending_reminders
                .iter()
                .any(|existing| existing.event_id == item.event_id)
            {
                self.pending_reminders.push(item.clone());
            }
        }
        due
    }
    pub fn active_reminder(&self) -> Option<&DueReminder> {
        self.pending_reminders.first()
    }
    pub fn dismiss_reminder(&mut self, event_id: &str) {
        self.reminders.dismiss(event_id);
        self.pending_reminders
            .retain(|rem| rem.event_id != event_id);
    }
    fn resolve_event_context(&self, event: &UnifiedEvent) -> ContextKind {
        for acc_id in &event.source_accounts {
            if let Some(acc) = self.config.accounts.iter().find(|a| &a.id == acc_id) {
                return acc.context;
            }
        }
        for src_id in &event.source_ids {
            if let Some(src) = self
                .config
                .calendar_sources
                .iter()
                .find(|s| &s.id == src_id)
            {
                return src.context;
            }
        }
        ContextKind::Personal
    }
    fn resolve_stage_account(
        &self,
        event: &UnifiedEvent,
        platform: MeetingPlatform,
        context: ContextKind,
    ) -> AccountId {
        if platform == MeetingPlatform::Teams {
            let preferred_provider = match context {
                ContextKind::Work => ProviderKind::TeamsOrg,
                ContextKind::Personal => ProviderKind::TeamsPersonal,
            };
            if let Some(acc) = self
                .config
                .accounts
                .iter()
                .find(|a| a.provider == preferred_provider)
            {
                return acc.id.clone();
            }
        }
        event.source_accounts.first().cloned().unwrap_or_else(|| {
            AccountId(match context {
                ContextKind::Work => String::from("stage:work"),
                ContextKind::Personal => String::from("stage:personal"),
            })
        })
    }
}
