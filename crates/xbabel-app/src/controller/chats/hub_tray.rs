use super::*;

/// One-second ticks a quit waits after hanging up a **Call**.
const QUIT_AFTER_HANGUP_TICKS: u8 = 3;

impl HubController {
    pub fn attach_tray(&mut self, tray: Box<dyn xbabel_core::Tray>) {
        self.tray = Some(tray);
    }

    /// Sentence for a missing tray service, in the active **InterfaceLanguage**.
    ///
    /// `None` when a tray is attached.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tray_service_missing(&self) -> Option<&'static str> {
        self.tray
            .is_none()
            .then(|| self.settings_tray_service_missing())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_hotkeys(&mut self, hotkeys: Box<dyn xbabel_core::Hotkeys>) {
        self.hotkeys = Some(hotkeys);
    }

    /// A denied portal grant leaves no shortcut surface bound.
    pub fn detach_hotkeys(&mut self) {
        self.hotkeys = None;
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn install_default_call_hotkeys(&mut self) -> Result<(), ProviderError> {
        let defaults = [
            (xbabel_core::HotkeyId::Mute, "AudioMute"),
            (xbabel_core::HotkeyId::Answer, "Super+Shift+A"),
            (xbabel_core::HotkeyId::Hangup, "Super+Shift+H"),
        ];
        let Some(hotkeys) = self.hotkeys.as_mut() else {
            return Err(ProviderError::new(self.settings_hotkey_surface_missing()));
        };
        for (id, chord) in defaults {
            if let Err(_rejected) = hotkeys.bind(xbabel_core::HotkeyBinding {
                id,
                chord: chord.into(),
            }) {
                // This chord stays unbound. The remaining defaults still bind.
            }
        }
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dispatch_hotkey(&mut self, id: xbabel_core::HotkeyId) -> Result<(), ProviderError> {
        if let Some(hotkeys) = self.hotkeys.as_mut() {
            hotkeys.note_fired(id);
        }
        let action = match id {
            xbabel_core::HotkeyId::Mute => xbabel_core::TrayAction::Mute,
            xbabel_core::HotkeyId::Answer => xbabel_core::TrayAction::Answer,
            xbabel_core::HotkeyId::Hangup => xbabel_core::TrayAction::Hangup,
        };
        self.dispatch_tray_action(action)
    }

    /// Choosing the UnifiedEvent row opens Today, selects that event, and asks the shell to show.
    /// It does not join.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn choose_tray_row(
        &mut self,
        row: &xbabel_core::TrayMenuRow,
    ) -> Result<Option<xbabel_core::TrayShellRequest>, ProviderError> {
        match row {
            xbabel_core::TrayMenuRow::Event { id, .. } => {
                let TodaySlot::Event { event_id, .. } = self.today_slot(Local::now()) else {
                    return Ok(None);
                };
                if event_id != *id {
                    return Ok(None);
                }
                self.set_section(HubSection::Today);
                self.select_event(&event_id);
                Ok(Some(xbabel_core::TrayShellRequest::Show))
            }
            xbabel_core::TrayMenuRow::Answer { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Answer)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Reject { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Reject)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Mute { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Mute)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Hangup { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Hangup)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Separator | xbabel_core::TrayMenuRow::Presence { .. } => {
                Ok(None)
            }
            xbabel_core::TrayMenuRow::PresenceChoice { status } => {
                if !self.call_locks_presence() {
                    self.publish_presence_choice(*status)?;
                }
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Settings { .. } => {
                self.set_section(HubSection::Settings);
                Ok(Some(xbabel_core::TrayShellRequest::Show))
            }
            xbabel_core::TrayMenuRow::Quit { .. } => Ok(self
                .request_quit()
                .then_some(xbabel_core::TrayShellRequest::EndProcess)),
        }
    }

    /// «Beenden» from the tray or a SIGTERM. `true` when the process may end now.
    pub fn request_quit(&mut self) -> bool {
        // Without a hangup the other side's Call stays open, and a new Call to them
        // reads as busy. A failed hangup does not keep the Hub from quitting.
        let Some(account_id) = self.active_call_account().cloned() else {
            return true;
        };
        let _ = self.hangup_call(&account_id);
        // The call engine sends the hangup in the background: quit a few ticks later.
        self.quit_after_hangup_ticks = Some(QUIT_AFTER_HANGUP_TICKS);
        false
    }

    /// Every tick: `true` once a quit that hung up a **Call** has given the hangup its ticks.
    pub fn take_due_quit(&mut self) -> bool {
        match self.quit_after_hangup_ticks {
            Some(left) if left > 1 => {
                self.quit_after_hangup_ticks = Some(left - 1);
                false
            }
            Some(_) => {
                self.quit_after_hangup_ticks = None;
                true
            }
            None => false,
        }
    }

    /// Tray icon for the whole run: shown, on the one xbabel glyph.
    /// Ringing asks for attention and carries no call emblem.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tray_snapshot(&self) -> xbabel_core::TraySnapshot {
        let state = self.call.call_banner.as_ref().map(|banner| banner.state);
        let attention = state == Some(CallState::RingingIncoming);
        let call_emblem = matches!(state, Some(CallState::Dialing | CallState::Connected));
        let unread_rows = self
            .stream
            .tray_unread_rows(&self.cached_conversations, &self.cached_channels);
        let mut menu = Vec::new();
        if let TodaySlot::Event {
            event_id, title, ..
        } = self.today_slot(Local::now())
        {
            menu.push(xbabel_core::TrayMenuRow::Event {
                id: event_id,
                label: title,
            });
        }
        if let Some(presence) = self.tray_presence_menu_row() {
            menu.push(presence);
        }
        let actions = self.call_actions();
        if actions.answer {
            menu.push(xbabel_core::TrayMenuRow::Answer {
                label: self.calls_answer_label().to_string(),
            });
        }
        if actions.reject {
            menu.push(xbabel_core::TrayMenuRow::Reject {
                label: self.calls_reject_label().to_string(),
            });
        }
        if actions.mute {
            menu.push(xbabel_core::TrayMenuRow::Mute {
                label: self.call_mute_toggle_label().to_string(),
            });
        }
        if actions.hangup {
            menu.push(xbabel_core::TrayMenuRow::Hangup {
                label: self.calls_hangup_label().to_string(),
            });
        }
        if !menu.is_empty() {
            menu.push(xbabel_core::TrayMenuRow::Separator);
        }
        let settings_label = self
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Settings)
            .map(|entry| entry.hover_name)
            .unwrap_or_default();
        menu.push(xbabel_core::TrayMenuRow::Settings {
            label: settings_label,
        });
        menu.push(xbabel_core::TrayMenuRow::Quit {
            label: self.tray_quit_label().to_string(),
        });
        xbabel_core::TraySnapshot {
            shown: true,
            glyph: "xbabel",
            attention,
            call_emblem,
            unread_text: match unread_rows {
                0 => None,
                100.. => Some("99+".to_string()),
                count => Some(count.to_string()),
            },
            tooltip: "xbabel",
            menu,
        }
    }

    fn account_publishes_presence(&self, provider: &dyn PresenceProvider) -> bool {
        provider.accepts_presence_choice() && self.account_is_connected(provider.account_id())
    }

    fn presence_choices() -> [PresenceStatus; 4] {
        [
            PresenceStatus::Available,
            PresenceStatus::Busy,
            PresenceStatus::Away,
            PresenceStatus::Offline,
        ]
    }

    /// Presence submenu for connected Accounts that can accept a choice.
    /// QuietHours stay off this menu.
    fn tray_presence_menu_row(&self) -> Option<xbabel_core::TrayMenuRow> {
        let publishing = self
            .presence_providers
            .iter()
            .any(|provider| self.account_publishes_presence(provider.as_ref()));
        if !publishing {
            return None;
        }
        let title = match self.interface_language {
            InterfaceLanguage::German => "Erreichbarkeit",
            InterfaceLanguage::English => "Presence",
        };
        let locked = self.call_locks_presence();
        let agreed = if locked {
            None
        } else {
            self.presence_choice
                .or_else(|| self.agreed_publishing_presence())
        };
        let mut choices = Vec::new();
        if locked {
            choices.push(xbabel_core::TrayPresenceChoice {
                status: PresenceStatus::InCall,
                label: self.presence_label(PresenceStatus::InCall).to_string(),
                marked: true,
                locked: true,
            });
        }
        choices.extend(Self::presence_choices().into_iter().map(|status| {
            xbabel_core::TrayPresenceChoice {
                status,
                label: self.presence_label(status).to_string(),
                marked: agreed == Some(status),
                locked,
            }
        }));
        Some(xbabel_core::TrayMenuRow::Presence {
            title: title.to_string(),
            choices,
        })
    }

    pub(in super::super) fn set_call_banner(&mut self, banner: Option<CallBanner>) {
        let was_locked = self.call_locks_presence();
        self.call.call_banner = banner;
        self.settle_call_banner(was_locked);
    }

    /// After the **Call** banner changed: presence follows the lock, and the call sound follows the **Call**.
    pub(in super::super) fn settle_call_banner(&mut self, was_locked: bool) {
        self.release_presence_if_unlocked(was_locked);
        self.sync_call_sound();
    }

    pub(in super::super) fn release_presence_if_unlocked(&mut self, was_locked: bool) {
        let now_locked = self.call_locks_presence();
        if !was_locked && now_locked {
            self.presence_before_call = match self.agreed_publishing_presence() {
                Some(choice) => PresenceBeforeCall::Agreed(choice),
                None => PresenceBeforeCall::NoAgreement,
            };
            self.presence_choice = None;
        } else if was_locked && !now_locked {
            let remembered =
                std::mem::replace(&mut self.presence_before_call, PresenceBeforeCall::NoCall);
            if let PresenceBeforeCall::Agreed(choice) = remembered {
                let _ = self.publish_presence_choice(choice);
            }
        }
    }

    pub(in super::super) fn call_locks_presence(&self) -> bool {
        self.call.call_banner.as_ref().is_some_and(|banner| {
            matches!(
                banner.state,
                CallState::RingingIncoming | CallState::Dialing | CallState::Connected
            )
        })
    }

    fn agreed_publishing_presence(&self) -> Option<PresenceStatus> {
        let mut agreed = None;
        for provider in &self.presence_providers {
            if !self.account_publishes_presence(provider.as_ref()) {
                continue;
            }
            let Ok(status) = provider.current_presence() else {
                return None;
            };
            if !Self::presence_choices().contains(&status) {
                return None;
            }
            match agreed {
                None => agreed = Some(status),
                Some(current) if current == status => {}
                Some(_) => return None,
            }
        }
        agreed
    }

    /// Shows `choice` at once and starts one background publish per publishing Account.
    /// The answers land on a later tick in `take_presence_choice_answers`.
    fn publish_presence_choice(&mut self, choice: PresenceStatus) -> Result<(), ProviderError> {
        let targets: Vec<AccountId> = self
            .presence_providers
            .iter()
            .filter(|provider| self.account_publishes_presence(provider.as_ref()))
            .map(|provider| provider.account_id().clone())
            .collect();
        if targets.is_empty() {
            self.chat_error = None;
            return Ok(());
        }
        let sequence = self.presence_choice_round.begin(targets);
        self.presence_choice = Some(choice);
        for provider in &mut self.presence_providers {
            if self.presence_choice_round.awaits(provider.account_id()) {
                provider.begin_presence_choice(choice, sequence);
            }
        }
        self.take_presence_choice_answers();
        Ok(())
    }

    /// Every tick: the answers to the tray choice that finished in the background. Never waits.
    /// Once every publishing Account answered or detached, at least one accept keeps the
    /// choice; no accept clears it, and rejecting Accounts are named. Answers of an older
    /// choice are dropped.
    /// `true` when the choice settled.
    pub(crate) fn take_presence_choice_answers(&mut self) -> bool {
        let answers: Vec<(AccountId, u64, Result<(), ProviderError>)> = self
            .presence_providers
            .iter_mut()
            .filter_map(|provider| {
                let (sequence, answer) = provider.take_presence_choice()?;
                Some((provider.account_id().clone(), sequence, answer))
            })
            .collect();
        if !self.presence_choice_round.is_open() {
            return false;
        }
        for (account_id, sequence, answer) in answers {
            self.presence_choice_round
                .note_answer(&account_id, sequence, answer);
        }
        let providers = &self.presence_providers;
        self.presence_choice_round.drop_detached(|awaiting| {
            providers
                .iter()
                .any(|provider| provider.account_id() == awaiting)
        });
        let Some(settled) = self.presence_choice_round.settle() else {
            return false;
        };
        let mut rejecting = settled.rejected;
        let accounts = &self.config.accounts;
        rejecting.sort_by_key(|id| accounts.iter().position(|account| &account.id == id));
        let rejected: Vec<String> = rejecting
            .iter()
            .map(|id| self.account_display_name(id))
            .collect();
        if !settled.any_accepted {
            self.presence_choice = None;
        }
        self.chat_error = if rejected.is_empty() {
            None
        } else {
            Some(self.presence_choice_rejected_source(&rejected))
        };
        true
    }

    fn presence_choice_rejected_source(&self, labels: &[String]) -> String {
        let named = labels
            .iter()
            .map(|label| format!("«{label}»"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("presence choice rejected:\n{named}")
    }

    fn account_is_connected(&self, account_id: &AccountId) -> bool {
        match self.observed_health.get(account_id) {
            Some(SessionHealth::Connected) => true,
            Some(_) => false,
            None => self.chat_providers.iter().any(|provider| {
                provider.account_id() == account_id
                    && provider.session_health() == SessionHealth::Connected
            }),
        }
    }

    /// The Hub window starts visible. Attaching the tray does not hide it.
    pub fn hub_window_visible(&self) -> bool {
        self.hub_window_visible
    }

    /// Show and hide change only whether the Hub window is visible.
    pub fn apply_window_visibility(&mut self, decision: xbabel_core::TrayPointerDecision) {
        match decision {
            xbabel_core::TrayPointerDecision::Show => self.hub_window_visible = true,
            xbabel_core::TrayPointerDecision::Hide => self.hub_window_visible = false,
            xbabel_core::TrayPointerDecision::Menu | xbabel_core::TrayPointerDecision::None => {}
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sync_tray(&mut self) {
        let snapshot = self.tray_snapshot();
        if let Some(tray) = self.tray.as_mut() {
            tray.set_state(snapshot);
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dispatch_tray_action(
        &mut self,
        action: xbabel_core::TrayAction,
    ) -> Result<(), ProviderError> {
        if let Some(tray) = self.tray.as_mut() {
            tray.note_action(action);
        }
        let account_id = self
            .call
            .call_banner
            .as_ref()
            .map(|b| b.account_id.clone())
            .or_else(|| {
                self.call
                    .session_use
                    .iter()
                    .find(|(_, use_state)| **use_state == SessionUse::InCall)
                    .map(|(id, _)| id.clone())
            });
        match action {
            xbabel_core::TrayAction::Answer => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_answer()))?;
                self.answer_call(&id)
            }
            xbabel_core::TrayAction::Reject => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_decline()))?;
                self.reject_call(&id)
            }
            xbabel_core::TrayAction::Mute => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_mute()))?;
                self.toggle_mute(&id).map(|_| ())
            }
            xbabel_core::TrayAction::Hangup => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_hang_up()))?;
                self.hangup_call(&id)
            }
        }
    }
}
