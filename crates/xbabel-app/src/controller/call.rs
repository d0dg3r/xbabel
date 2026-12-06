use super::*;

impl HubController {
    /// Hangup and `CallEvent::State(Ended)` leave the **Call** the same way.
    ///
    /// The banner move saves and returns **Presence**. **Session** use and the
    /// window after the **Call** stay on this sequence. A borrowed **MeetingStage**
    /// keeps the **Session**. History records one finished row and does not clear
    /// these fields.
    pub(crate) fn end_call(&mut self, account_id: &AccountId) {
        self.finish_call_history(account_id);
        self.outgoing_call_progress = None;
        self.set_call_banner(None);
        self.call_started_epoch_secs = None;
        self.call_video_account = None;
        self.active_call_conversation_id = None;
        self.call_chat_unread_count = 0;
        self.cockpit_selected_participant_id = None;
        self.cockpit_opened_mail_id = None;
        self.active_call_camera = false;
        self.active_call_local_share = None;
        self.active_call_remote_share = None;
        self.call_share_sources.clear();
        self.call_muted = false;
        self.active_call_health = None;
        self.active_video_keys.clear();
        self.pending_video_frames.clear();
        self.pending_stopped_video_keys.clear();
        self.pending_clear_video_pictures = true;
        self.call_media_override = None;
        self.incoming_on_stage = false;
        self.hub_call_devices_applied = false;
        if self.session_use(account_id) == SessionUse::BorrowedByMeeting {
            return;
        }
        self.session_use
            .insert(account_id.clone(), SessionUse::TeamsClient);
        self.restore_window_after_call(account_id);
    }
}

#[cfg(test)]
mod tests {
    use xbabel_store::SqliteHubStore;

    use super::*;

    #[test]
    fn ending_a_call_returns_the_session_to_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.apply_reported_call(account_id.clone(), Some(CallState::Connected));
        assert_eq!(hub.session_use(&account_id), SessionUse::InCall);

        hub.end_call(&account_id);

        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn ending_a_call_returns_the_presence_from_before_the_call() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        let presence = std::rc::Rc::new(std::cell::RefCell::new(PresenceStatus::Away));
        hub.attach_presence_provider(Box::new(RememberedPresence {
            account_id: account_id.clone(),
            status: std::rc::Rc::clone(&presence),
        }));
        hub.observe_session_health(&account_id, SessionHealth::Connected);
        hub.apply_reported_call(account_id.clone(), Some(CallState::Connected));
        *presence.borrow_mut() = PresenceStatus::InCall;

        hub.end_call(&account_id);

        assert_eq!(*presence.borrow(), PresenceStatus::Away);
    }

    #[test]
    fn ending_a_call_keeps_a_session_the_meeting_stage_borrowed() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_borrowed(&account_id);

        hub.end_call(&account_id);

        assert_eq!(hub.session_use(&account_id), SessionUse::BorrowedByMeeting);
    }

    fn boot_work_hub(account_id: AccountId) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id,
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        HubController::boot(config, Box::new(store)).expect("boot")
    }

    struct RememberedPresence {
        account_id: AccountId,
        status: std::rc::Rc<std::cell::RefCell<PresenceStatus>>,
    }

    impl PresenceProvider for RememberedPresence {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
            Ok(*self.status.borrow())
        }

        fn accepts_presence_choice(&self) -> bool {
            true
        }

        fn accept_presence_choice(&mut self, choice: PresenceStatus) -> Result<(), ProviderError> {
            *self.status.borrow_mut() = choice;
            Ok(())
        }
    }
}
