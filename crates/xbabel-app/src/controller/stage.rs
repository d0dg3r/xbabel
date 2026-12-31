use super::*;

impl HubController {
    pub fn active_stage(&self) -> Option<&ActiveStageInfo> {
        self.active_stage.as_ref()
    }
    pub fn join_event_meeting(
        &mut self,
        event_id: &str,
        now_epoch_secs: i64,
    ) -> Result<(), ProviderError> {
        self.join_event_meeting_with(event_id, MeetingSound::Computer, now_epoch_secs)
    }

    /// Join with the microphone and speaker of this computer or of the room.
    pub fn join_event_meeting_with(
        &mut self,
        event_id: &str,
        sound: MeetingSound,
        now_epoch_secs: i64,
    ) -> Result<(), ProviderError> {
        let event = self
            .cached_events
            .iter()
            .find(|ev| ev.id == event_id)
            .cloned()
            .ok_or_else(|| {
                ProviderError::new(match self.interface_language {
                    InterfaceLanguage::German => format!("Termin '{event_id}' nicht gefunden"),
                    InterfaceLanguage::English => format!("Event '{event_id}' was not found"),
                })
            })?;
        let link = event.meeting_links.first().cloned().ok_or_else(|| {
            ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Termin enthält keinen erkannten Meeting-Link",
                InterfaceLanguage::English => "Event has no recognized meeting link",
            })
        })?;
        self.join_event_link(event, link, sound, now_epoch_secs)
    }

    /// [`Self::join_meeting_link_with`] on this computer.
    #[cfg(test)]
    pub fn join_meeting_link(
        &mut self,
        url: &str,
        now_epoch_secs: i64,
    ) -> Result<(), ProviderError> {
        self.join_meeting_link_with(url, MeetingSound::Computer, now_epoch_secs)
    }

    /// A meeting link pasted in Calls, with the microphone and speaker of this computer or of
    /// the room. A Teams Org link routes as Smart-Join does; any other `http(s)` link Smart-Join
    /// does not know tries Jitsi natively, which also finds self-hosted servers; known non-Jitsi
    /// platforms open the **MeetingStage**.
    pub fn join_meeting_link_with(
        &mut self,
        url: &str,
        sound: MeetingSound,
        now_epoch_secs: i64,
    ) -> Result<(), ProviderError> {
        let url = url.trim();
        let Some(host) = xbabel_core::host_from_http_url(url) else {
            return Err(ProviderError::new(self.meeting_link_not_http_message()));
        };
        let platform = detect_meeting_platform(url).unwrap_or(MeetingPlatform::Jitsi);
        // A Teams link is Org unless it is on the consumer host; its Teams **Account** sets
        // the context, as the event's source account does for Smart-Join.
        let teams_kind = match host.as_str() {
            _ if platform != MeetingPlatform::Teams => None,
            "teams.live.com" => Some(ProviderKind::TeamsPersonal),
            _ => Some(ProviderKind::TeamsOrg),
        };
        let source_accounts = self
            .config
            .accounts
            .iter()
            .filter(|account| teams_kind.as_ref() == Some(&account.provider))
            .map(|account| account.id.clone())
            .take(1)
            .collect();
        let event = UnifiedEvent {
            id: format!("link:{url}"),
            title: url.to_string(),
            source_accounts,
            ..UnifiedEvent::default()
        };
        let link = MeetingLink {
            platform,
            url: url.to_string(),
        };
        self.join_event_link(event, link, sound, now_epoch_secs)
    }

    /// Join `link` of `event`: a native **Call** where one is ready, else the **MeetingStage**.
    /// «Jitsi immer im Meeting-Fenster öffnen» sends every Jitsi link to the **MeetingStage**.
    fn join_event_link(
        &mut self,
        event: UnifiedEvent,
        link: MeetingLink,
        sound: MeetingSound,
        now_epoch_secs: i64,
    ) -> Result<(), ProviderError> {
        let context = self.resolve_event_context(&event);
        let account_id = self.resolve_stage_account(&event, link.platform, context);
        let org_call_ready = self.joins_teams_org_as_call(link.platform, &account_id);
        if sound == MeetingSound::Room && !org_call_ready {
            // Anywhere else this computer would be heard in the room.
            return Err(ProviderError::new(self.call_room_sound_needs_teams()));
        }
        if link.platform == MeetingPlatform::Jitsi
            && self.jitsi_call_ready()
            && !self.hub_jitsi_always_meeting_stage()
        {
            self.join_jitsi_meeting_as_call(&link.url)?;
            self.dismiss_reminder(&event.id);
            self.jitsi_fallback = Some(ActiveStageInfo {
                event_id: event.id,
                title: event.title,
                account_id,
                context,
                link,
                started_epoch_secs: now_epoch_secs,
                muted: false,
            });
            return Ok(());
        }
        let talk_base_url = (link.platform == MeetingPlatform::NextcloudTalk)
            .then(|| {
                self.config
                    .talk_accounts
                    .iter()
                    .find(|t| t.enabled && t.account_id == account_id)
                    .map(|t| t.base_url.clone())
            })
            .flatten();
        let teams_meeting = link.platform == MeetingPlatform::Teams;
        if org_call_ready {
            match self.join_org_teams_meeting_as_call(&account_id, &link.url, sound) {
                Ok(()) => {
                    self.dismiss_reminder(&event.id);
                    return Ok(());
                }
                Err(err)
                    if err.kind == xbabel_core::ProviderErrorKind::Unsupported
                        && sound == MeetingSound::Computer => {}
                Err(err) => return Err(err),
            }
        }
        let previous_use = self.session_use(&account_id);
        if self.active_call_media() || (teams_meeting && self.blocks_teams_join(&account_id)) {
            return Err(ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Ein aktiver Call blockiert den Meeting-Beitritt",
                InterfaceLanguage::English => "An active call blocks joining the meeting",
            }));
        }
        if teams_meeting {
            self.mark_session_borrowed(&account_id);
        }

        let opened = if teams_meeting
            && self.teams_runtime.is_some()
            && self.live_ports.contains_key(&account_id)
        {
            self.show_borrowed_teams_meeting(&account_id, &link.url)
        } else if let Some(port) = teams_meeting
            .then(|| self.live_ports.get(&account_id).copied())
            .flatten()
        {
            self.stage
                .show_borrowed_session(&account_id, context, &link, port)
        } else {
            self.stage
                .open_stage_in_context(&account_id, context, &link, talk_base_url.as_deref())
        };
        if let Err(err) = opened {
            if teams_meeting {
                self.restore_session_use(&account_id, previous_use);
            }
            return Err(err);
        }
        self.dismiss_reminder(&event.id);

        self.active_stage = Some(ActiveStageInfo {
            event_id: event.id,
            title: event.title,
            account_id,
            context,
            link,
            started_epoch_secs: now_epoch_secs,
            muted: false,
        });
        Ok(())
    }

    /// Whether `account_id` joins a meeting on `platform` as a Teams Org **Call**.
    pub(crate) fn joins_teams_org_as_call(
        &self,
        platform: MeetingPlatform,
        account_id: &AccountId,
    ) -> bool {
        platform == MeetingPlatform::Teams
            && self.config.accounts.iter().any(|account| {
                &account.id == account_id && account.provider == ProviderKind::TeamsOrg
            })
            && self
                .call_providers
                .iter()
                .any(|provider| provider.account_id() == account_id)
    }

    /// Org Teams scheduled meeting → native **Call** via `CallProvider::join_meeting`.
    fn join_org_teams_meeting_as_call(
        &mut self,
        account_id: &AccountId,
        meeting_url: &str,
        sound: MeetingSound,
    ) -> Result<(), ProviderError> {
        if self.active_call_media() || self.blocks_teams_join(account_id) {
            return Err(ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Ein aktiver Call blockiert den Meeting-Beitritt",
                InterfaceLanguage::English => "An active call blocks joining the meeting",
            }));
        }
        if sound == MeetingSound::Computer {
            return self.join_meeting_as_call(account_id, meeting_url);
        }
        self.join_meeting_as_call_with(account_id, |provider| {
            provider.join_meeting_with_room_sound(meeting_url)
        })?;
        self.note_room_sound(account_id);
        Ok(())
    }

    /// Joins `meeting_url` on this account's `CallProvider` and shows the **Call**.
    pub(crate) fn join_meeting_as_call(
        &mut self,
        account_id: &AccountId,
        meeting_url: &str,
    ) -> Result<(), ProviderError> {
        self.join_meeting_as_call_with(account_id, |provider| provider.join_meeting(meeting_url))
    }
    /// Join through the provider `join` names, then report the **Call** it started.
    pub(crate) fn join_meeting_as_call_with(
        &mut self,
        account_id: &AccountId,
        join: impl FnOnce(&mut dyn CallProvider) -> Result<(), ProviderError>,
    ) -> Result<(), ProviderError> {
        if let Err(err) = join(self.call_provider_mut(account_id)?.as_mut()) {
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        let state = self
            .call_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .and_then(|provider| provider.call_state());
        self.call.active_call_health = None;
        self.apply_reported_call(account_id.clone(), state);
        self.chat_error = None;
        Ok(())
    }
    pub fn meeting_stage_leave_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verlassen",
            InterfaceLanguage::English => "Leave",
        }
    }
    pub fn meeting_stage_running_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "läuft",
            InterfaceLanguage::English => "running",
        }
    }
    pub fn meeting_stage_microphone_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Mikrofon",
            InterfaceLanguage::English => "Microphone",
        }
    }
    pub fn teams_start_failed(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams Start fehlgeschlagen",
            InterfaceLanguage::English => "Teams failed to start",
        }
    }
    pub fn meeting_stage_live_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "LIVE",
        }
    }
    pub fn meeting_stage_incoming_call_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Eingehender Call",
            InterfaceLanguage::English => "Incoming Call",
        }
    }
    pub fn meeting_stage_mute_label(&self) -> &'static str {
        let muted = self.active_stage.as_ref().is_some_and(|stage| stage.muted);
        match (self.interface_language, muted) {
            (InterfaceLanguage::English, true) => "Unmute",
            (InterfaceLanguage::English, false) => "Mute",
            (InterfaceLanguage::German, true) => "Ton an",
            (InterfaceLanguage::German, false) => "Stumm",
        }
    }
    pub fn toggle_stage_mute(&mut self) -> Result<String, ProviderError> {
        let status = self.stage.toggle_mute()?;
        if let Some(stage) = self.active_stage.as_mut() {
            stage.muted = !stage.muted;
        }
        Ok(status)
    }
    pub fn leave_stage(&mut self) -> Result<(), ProviderError> {
        let teams_account = self.active_stage.as_ref().and_then(|stage| {
            (stage.link.platform == MeetingPlatform::Teams).then(|| stage.account_id.clone())
        });
        if let Some(account_id) = teams_account
            .as_ref()
            .filter(|id| self.live_ports.contains_key(id))
        {
            if self.teams_meeting_window(account_id) {
                self.restore_windowless_after_borrow(account_id)?;
            } else {
                let return_url = self.teams_client_url(account_id);
                self.stage.return_borrowed_session(&return_url)?;
            }
        } else {
            self.stage.close_stage()?;
        }
        if let Some(account_id) = teams_account {
            self.mark_session_teams_client(&account_id);
        }
        self.active_stage = None;
        self.call.incoming_on_stage = false;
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
        self.pending_reminders.retain_mut(|rem| {
            let until = rem.start_epoch_secs - now_epoch_secs;
            until >= -60 && rem.follow(&self.cached_events)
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
        if let Some(event) = self.cached_events.iter().find(|event| event.id == event_id) {
            self.reminders.dismiss(event);
        }
        self.pending_reminders
            .retain(|rem| rem.event_id != event_id);
    }
    pub(crate) fn resolve_event_context(&self, event: &UnifiedEvent) -> ContextKind {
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
    pub(super) fn resolve_stage_account(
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
        if platform == MeetingPlatform::NextcloudTalk {
            for acc_id in &event.source_accounts {
                if self
                    .config
                    .accounts
                    .iter()
                    .any(|a| &a.id == acc_id && a.provider == ProviderKind::NextcloudTalk)
                {
                    return acc_id.clone();
                }
            }
            if let Some(talk) = self
                .config
                .talk_accounts
                .iter()
                .find(|t| t.enabled && t.context == context)
            {
                return talk.account_id.clone();
            }
        }
        event.source_accounts.first().cloned().unwrap_or_else(|| {
            AccountId(match context {
                ContextKind::Work => String::from("stage:work"),
                ContextKind::Personal => String::from("stage:personal"),
            })
        })
    }

    /// Desktop chat-message summary. The product name stays **xbabel**.
    pub fn desktop_message_summary(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "xbabel: Nachricht",
            InterfaceLanguage::English => "xbabel: Message",
        }
    }

    /// Desktop chat-message body in the active **InterfaceLanguage**.
    pub fn desktop_message_body(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Neue Chat-Nachricht",
            InterfaceLanguage::English => "New chat message",
        }
    }

    /// Desktop incoming-call summary. The product name stays **xbabel**.
    pub fn desktop_call_summary(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "xbabel: Anruf",
            InterfaceLanguage::English => "xbabel: Call",
        }
    }

    /// Desktop incoming-call body in the active **InterfaceLanguage**.
    pub fn desktop_call_body(&self) -> &'static str {
        self.meeting_stage_incoming_call_label()
    }

    /// Desktop reminder body in the active **InterfaceLanguage**.
    pub fn desktop_reminder(&self, minutes: i64, platform: Option<&str>) -> String {
        match (self.interface_language, platform) {
            (InterfaceLanguage::German, Some(platform)) => {
                format!("Beginnt in ~{minutes} Min ({platform})")
            }
            (InterfaceLanguage::German, None) => format!("Beginnt in ~{minutes} Min"),
            (InterfaceLanguage::English, Some(platform)) => {
                format!("Starts in ~{minutes} min ({platform})")
            }
            (InterfaceLanguage::English, None) => format!("Starts in ~{minutes} min"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn a_meeting_stage_stays_a_stage_when_the_incoming_call_ends() {
        let account_id = AccountId("work".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_events.push(UnifiedEvent {
            id: "meet".into(),
            title: "Teams".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![account_id.clone()],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/abc".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting("meet", 11).expect("stage");
        hub.receive_incoming_call(&account_id, 12);
        assert!(hub.incoming_call_on_meeting_stage());

        hub.apply_call_event(account_id, xbabel_core::CallEvent::State(CallState::Ended));

        assert_eq!(
            hub.active_stage().map(|stage| stage.event_id.as_str()),
            Some("meet")
        );
    }

    #[test]
    fn english_desktop_message_summary_keeps_xbabel() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.desktop_message_summary(), "xbabel: Message");
    }

    #[test]
    fn english_desktop_message_body_is_a_new_chat_message() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.desktop_message_body(), "New chat message");
    }

    #[test]
    fn english_desktop_call_summary_keeps_xbabel() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.desktop_call_summary(), "xbabel: Call");
    }

    #[test]
    fn english_desktop_call_body_is_incoming_call() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.desktop_call_body(), "Incoming Call");
    }

    #[test]
    fn english_desktop_reminder_names_the_platform() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.desktop_reminder(5, Some("Teams")),
            "Starts in ~5 min (Teams)"
        );
    }
}
