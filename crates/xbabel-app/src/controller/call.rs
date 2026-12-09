use super::*;

/// Live **Call**. History, **MeetingStage**, and saved **HubCallDevices** stay outside.
pub(crate) struct Call {
    pub(crate) outgoing_call_progress: Option<xbabel_core::CallProgress>,
    pub(crate) call_banner: Option<CallBanner>,
    pub(crate) call_started_epoch_secs: Option<i64>,
    pub(crate) call_video_account: Option<AccountId>,
    pub(crate) active_call_conversation_id: Option<String>,
    pub(crate) call_chat_unread_count: u32,
    pub(crate) cockpit_selected_participant_id: Option<String>,
    pub(crate) cockpit_opened_mail_id: Option<String>,
    pub(crate) active_call_camera: bool,
    pub(crate) active_call_local_share: Option<String>,
    pub(crate) active_call_remote_share: Option<String>,
    pub(crate) call_share_sources: Vec<xbabel_core::ShareSource>,
    pub(crate) call_muted: bool,
    pub(crate) active_call_health: Option<xbabel_core::CallHealth>,
    pub(crate) active_video_keys: HashSet<xbabel_core::VideoKey>,
    pub(crate) pending_video_frames: HashMap<xbabel_core::VideoKey, xbabel_core::VideoPicture>,
    pub(crate) pending_stopped_video_keys: Vec<xbabel_core::VideoKey>,
    pub(crate) pending_clear_video_pictures: bool,
    pub(crate) call_media_override: Option<xbabel_core::CallMediaSurface>,
    pub(crate) incoming_on_stage: bool,
    pub(crate) hub_call_devices_applied: bool,
    pub(crate) session_use: HashMap<AccountId, SessionUse>,
}

impl Call {
    pub(crate) fn new() -> Self {
        Self {
            outgoing_call_progress: None,
            call_banner: None,
            call_started_epoch_secs: None,
            call_video_account: None,
            active_call_conversation_id: None,
            call_chat_unread_count: 0,
            cockpit_selected_participant_id: None,
            cockpit_opened_mail_id: None,
            active_call_camera: false,
            active_call_local_share: None,
            active_call_remote_share: None,
            call_share_sources: Vec::new(),
            call_muted: false,
            active_call_health: None,
            active_video_keys: HashSet::new(),
            pending_video_frames: HashMap::new(),
            pending_stopped_video_keys: Vec::new(),
            pending_clear_video_pictures: false,
            call_media_override: None,
            incoming_on_stage: false,
            hub_call_devices_applied: false,
            session_use: HashMap::new(),
        }
    }

    /// Hangup and `CallEvent::State(Ended)` clear the same fields.
    /// A borrowed **MeetingStage** keeps the **Session**. Returns whether the window comes back.
    pub(crate) fn end(&mut self, account_id: &AccountId) -> bool {
        self.outgoing_call_progress = None;
        self.call_banner = None;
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
        if self.session_use.get(account_id).copied() == Some(SessionUse::BorrowedByMeeting) {
            return false;
        }
        self.session_use
            .insert(account_id.clone(), SessionUse::TeamsClient);
        true
    }
}

impl HubController {
    /// Hangup and `CallEvent::State(Ended)` leave the **Call** the same way.
    /// The banner move saves and returns **Presence**. **Session** use and the
    /// window after the **Call** stay on this sequence. A borrowed **MeetingStage**
    /// keeps the **Session**. History records one finished row and does not clear
    /// these fields.
    pub(crate) fn end_call(&mut self, account_id: &AccountId) {
        self.finish_call_history(account_id);
        self.finish_call_transcript();
        let was_locked = self.call_locks_presence();
        let restore_window = self.call.end(account_id);
        self.settle_call_banner(was_locked);
        if restore_window {
            self.restore_window_after_call(account_id);
        }
    }

    /// Applies the saved **HubCallDevices** once for this **Call**.
    /// A saved device absent from the refreshed list is the system default for that role only.
    /// A failed refresh leaves the Call unapplied so a later Connected event can try again.
    /// A SIP **Call** reads the saved speaker and microphone and does not open the camera.
    pub(crate) fn apply_saved_hub_call_devices_once(&mut self, account_id: &AccountId) {
        if self.call.hub_call_devices_applied {
            return;
        }
        if self.account_is_sip(account_id) {
            self.call.hub_call_devices_applied = true;
            let saved = self.hub_call_devices();
            let catalog_loaded = self.hub_listed_devices_refreshed;
            self.selected_audio_input = Self::sip_device_or_system(
                saved.microphone,
                &self.hub_listed_inputs,
                catalog_loaded,
            );
            self.selected_audio_output =
                Self::sip_device_or_system(saved.speaker, &self.hub_listed_outputs, catalog_loaded);
            return;
        }
        // Held for the attempt so a Connected event drained mid-refresh cannot start a second apply.
        // Cleared again when refresh or select fails, so a later Connected event can retry.
        self.call.hub_call_devices_applied = true;
        if !self.apply_saved_hub_call_devices(account_id) {
            self.call.hub_call_devices_applied = false;
        }
    }

    fn apply_saved_hub_call_devices(&mut self, account_id: &AccountId) -> bool {
        let (input_keys, output_keys, camera_keys): (Vec<String>, Vec<String>, Vec<String>) =
            if self.computer_call_devices.is_some() {
                (
                    self.hub_listed_inputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    self.hub_listed_outputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    self.hub_listed_cameras
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                )
            } else {
                let Ok(lists) = self.refresh_call_audio_devices(account_id) else {
                    return false;
                };
                let Ok(cameras) = self.refresh_call_cameras(account_id) else {
                    return false;
                };
                (
                    lists
                        .inputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    lists
                        .outputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    cameras.iter().map(|device| device.key.clone()).collect(),
                )
            };
        let saved = self.hub_call_devices();
        let mic = xbabel_core::MicSettings {
            noise_suppression: self.hub_noise_suppression(),
            music_mode: self.hub_music_mode(),
        };
        let mirror = self.hub_mirror_self_view();
        let applied = self
            .select_call_audio_input(
                account_id,
                Self::listed_device_or_default(saved.microphone.clone(), &input_keys),
            )
            .is_ok()
            && self
                .send_call_audio_output(
                    account_id,
                    Self::listed_device_or_default(saved.speaker.clone(), &output_keys),
                )
                .is_ok()
            && self
                .select_call_camera(
                    account_id,
                    Self::listed_device_or_default(saved.camera, &camera_keys),
                )
                .is_ok()
            && self.set_call_mic_settings(account_id, mic).is_ok();
        if applied {
            self.call_self_view_mirrored = mirror;
        }
        applied
    }

    /// A saved device missing from a loaded catalog is the system device.
    /// An empty loaded catalog has no known choice, so the saved key is the system device.
    /// A choice that is in the catalog stays that choice. A catalog that was not loaded leaves the saved key.
    fn sip_device_or_system(
        saved: xbabel_core::DeviceChoice,
        known: &[xbabel_core::AudioDevice],
        catalog_loaded: bool,
    ) -> xbabel_core::DeviceChoice {
        match saved {
            xbabel_core::DeviceChoice::Device(key)
                if catalog_loaded && !known.iter().any(|device| device.key == key) =>
            {
                xbabel_core::DeviceChoice::SystemDefault
            }
            other => other,
        }
    }

    fn listed_device_or_default(
        saved: xbabel_core::DeviceChoice,
        keys: &[String],
    ) -> xbabel_core::DeviceChoice {
        match saved {
            xbabel_core::DeviceChoice::Device(key) if keys.iter().any(|found| found == &key) => {
                xbabel_core::DeviceChoice::Device(key)
            }
            xbabel_core::DeviceChoice::Device(_) => xbabel_core::DeviceChoice::SystemDefault,
            system => system,
        }
    }

    /// Microphone, speaker, and camera this **Call** is using.
    /// The saved **HubCallDevices** stay outside this choice.
    pub fn in_call_devices(&self) -> super::hub_call_devices::HubCallDeviceChoices {
        super::hub_call_devices::HubCallDeviceChoices {
            microphone: self.selected_audio_input.clone(),
            speaker: self.selected_audio_output.clone(),
            camera: self.selected_camera.clone(),
        }
    }

    /// **Conversation** place check. A Teams Personal **Conversation** places only as a Direct whose audio path is ready.
    pub(crate) fn conversation_place_ready(&self, conversation_id: &str) -> bool {
        let account = self.selected_conversation_account.as_ref();
        let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|chat| {
                chat.id == conversation_id && account.is_none_or(|id| &chat.account_id == id)
            })
            .or_else(|| {
                self.cached_conversations
                    .iter()
                    .find(|chat| chat.id == conversation_id)
            })
        else {
            return false;
        };
        if self.account_call_busy(&chat.account_id) {
            return false;
        }
        if self.session_use(&chat.account_id) != SessionUse::TeamsClient {
            return false;
        }
        match self.account_kind(&chat.account_id) {
            Some(ProviderKind::TeamsOrg) => matches!(
                chat.kind,
                ConversationKind::Direct | ConversationKind::Group
            ),
            Some(ProviderKind::TeamsPersonal) => {
                chat.kind == ConversationKind::Direct
                    && self.account_audio_call_ready(&chat.account_id)
            }
            _ => false,
        }
    }

    /// **Person**-path place check for audio. Teams Org and Teams Personal offer audio without a live audio path.
    pub(crate) fn person_path_offers_audio(&self, account_id: &AccountId) -> bool {
        matches!(
            self.account_kind(account_id),
            Some(ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal)
        )
    }

    /// **Person**-path place check for video. Teams Org always offers it. Teams Personal offers it when the audio path is ready.
    pub(crate) fn person_path_offers_video(&self, account_id: &AccountId) -> bool {
        match self.account_kind(account_id) {
            Some(ProviderKind::TeamsOrg) => true,
            Some(ProviderKind::TeamsPersonal) => self.account_audio_call_ready(account_id),
            _ => false,
        }
    }

    /// Dial-field place check. A live call provider and the Teams client **Session** are required. Teams Org can place. Teams Personal places only when the audio path is ready.
    pub(crate) fn dial_field_may_place(&self, account_id: &AccountId) -> bool {
        let Some(provider) = self
            .call_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
        else {
            return false;
        };
        if self.session_use(account_id) != SessionUse::TeamsClient {
            return false;
        }
        match self.account_kind(account_id) {
            Some(ProviderKind::TeamsOrg) => true,
            Some(ProviderKind::TeamsPersonal) => provider.audio_call_ready(),
            _ => false,
        }
    }

    pub fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.place_call_with_media(conversation_id, xbabel_core::CallStartMedia::Audio)
    }

    /// Dial a 1:1 or group **Conversation** with Audio (camera off) or Video (camera on).
    pub fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        if let Some(message) = self.personal_wave2_block(conversation_id) {
            self.chat_error = Some(message.clone());
            return Err(ProviderError::new(message));
        }
        if !self.conversation_place_ready(conversation_id) {
            return Err(ProviderError::new(
                self.settings_call_only_teams_org_direct(),
            ));
        }
        let account_id = self
            .conversation_for(conversation_id)
            .map(|chat| chat.account_id.clone())
            .ok_or_else(|| ProviderError::new(self.settings_conversation_missing()))?;
        let mut participants = self
            .conversation_participants
            .get(conversation_id)
            .cloned()
            .unwrap_or_default();
        if participants.is_empty()
            && let Some(chat) = self.conversation_for(conversation_id)
            && chat.kind == ConversationKind::Direct
            && let Some(participant_id) = chat
                .direct_participant_id
                .clone()
                .filter(|id| !id.is_empty())
        {
            participants.push(xbabel_core::Participant {
                id: participant_id,
                display_name: chat.title.clone(),
                email: chat.direct_participant_email.clone(),
            });
            self.conversation_participants
                .insert(conversation_id.to_owned(), participants.clone());
        }
        let result = if !participants.is_empty() {
            let command = xbabel_core::CallCommand::Dial {
                target: xbabel_core::CallTarget::People {
                    conversation_id: conversation_id.to_owned(),
                    callees: participants,
                },
                media,
            };
            let provider = self.call_provider_mut(&account_id)?;
            match provider.dispatch_call_command(command) {
                Err(err) if err.kind == xbabel_core::ProviderErrorKind::Unsupported => {
                    provider.place_call_with_media(conversation_id, media)
                }
                other => other,
            }
        } else {
            self.call_provider_mut(&account_id)?
                .place_call_with_media(conversation_id, media)
        };
        if let Err(err) = result {
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        let state = self
            .call_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
            .and_then(|provider| provider.call_state());
        self.call.active_call_conversation_id = Some(conversation_id.to_owned());
        self.call.call_chat_unread_count = 0;
        self.call.cockpit_selected_participant_id = None;
        self.call.cockpit_opened_mail_id = None;
        self.call.active_call_camera = matches!(media, xbabel_core::CallStartMedia::Video);
        self.call.call_muted = false;
        self.call.active_call_health = None;
        self.apply_reported_call(account_id.clone(), state);
        let counterpart = self
            .conversation_for(conversation_id)
            .map(|chat| chat.title.clone())
            .unwrap_or_else(|| conversation_id.to_owned());
        self.note_outgoing_call_history(
            &account_id,
            &counterpart,
            matches!(state, Some(CallState::Connected)),
        );
        self.chat_error = None;
        Ok(())
    }

    pub fn answer_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        self.answer_call_with_media(account_id, xbabel_core::CallStartMedia::Audio)
    }

    pub fn answer_call_with_media(
        &mut self,
        account_id: &AccountId,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        let mut hung_up_active = false;
        if self.session_use(account_id) == SessionUse::InCall {
            self.call_provider_mut(account_id)?.hangup()?;
            self.finish_call_history(account_id);
            hung_up_active = true;
        }
        if let Err(err) = self
            .call_provider_mut(account_id)
            .and_then(|provider| provider.answer_with_media(media))
        {
            if hung_up_active {
                // The active Call is gone; keep the offer answerable and show why accept failed.
                self.call
                    .session_use
                    .insert(account_id.clone(), SessionUse::TeamsClient);
                self.call.active_call_conversation_id = None;
                self.call.call_chat_unread_count = 0;
                self.call.active_call_camera = false;
                self.call.call_muted = false;
                self.call.active_call_health = None;
                self.call.call_video_account = None;
            }
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        let accepted_conversation_id = self
            .incoming_offer
            .take()
            .and_then(|(id, offer)| (&id == account_id).then_some(offer.conversation_id))
            .flatten();
        self.call.active_call_conversation_id = accepted_conversation_id;
        self.call.call_chat_unread_count = 0;
        self.call.cockpit_selected_participant_id = None;
        self.call.cockpit_opened_mail_id = None;
        self.call.active_call_camera = matches!(media, xbabel_core::CallStartMedia::Video);
        self.call.call_muted = false;
        self.call.active_call_health = None;
        self.call.incoming_on_stage = false;
        self.mark_call_history_answered(account_id);
        self.finish_connected_call(account_id.clone());
        Ok(())
    }

    pub fn reject_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        self.call_provider_mut(account_id)?.reject()?;
        self.finish_unanswered_incoming(account_id);
        self.incoming_offer = None;
        self.call.incoming_on_stage = false;
        if self.session_use(account_id) == SessionUse::InCall {
            self.set_call_banner(Some(CallBanner {
                account_id: account_id.clone(),
                state: CallState::Connected,
            }));
            return Ok(());
        }
        self.set_call_banner(None);
        Ok(())
    }

    pub fn hangup_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        self.call_provider_mut(account_id)?.hangup()?;
        self.end_call(account_id);
        Ok(())
    }

    fn account_kind(&self, account_id: &AccountId) -> Option<&ProviderKind> {
        self.config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| &account.provider)
    }

    fn account_audio_call_ready(&self, account_id: &AccountId) -> bool {
        self.call_providers
            .iter()
            .any(|provider| provider.account_id() == account_id && provider.audio_call_ready())
    }
}

#[cfg(test)]
mod tests {
    use xbabel_store::SqliteHubStore;

    use super::*;

    #[test]
    fn ending_the_call_clears_the_live_fields_without_booting_the_hub() {
        let account_id = AccountId("work".into());
        let mut call = Call::new();
        call.incoming_on_stage = true;
        call.hub_call_devices_applied = true;
        call.call_muted = true;
        call.active_call_camera = true;
        call.pending_clear_video_pictures = false;
        call.call_chat_unread_count = 4;
        call.call_started_epoch_secs = Some(1_700_000_000);
        call.call_video_account = Some(account_id.clone());
        call.active_call_conversation_id = Some("ada".into());
        call.outgoing_call_progress = Some(xbabel_core::CallProgress::Ringing);
        call.call_banner = Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::Connected,
        });
        call.cockpit_selected_participant_id = Some("ada".into());
        call.cockpit_opened_mail_id = Some("mail-1".into());
        call.active_call_local_share = Some("screen".into());
        call.active_call_remote_share = Some("remote".into());
        call.call_share_sources.push(xbabel_core::ShareSource {
            id: 1,
            kind: xbabel_core::ShareKind::Screen,
            title: "Screen".into(),
        });
        call.active_call_health = Some(xbabel_core::CallHealth::default());
        call.call_media_override = Some(xbabel_core::CallMediaSurface {
            tiles: Vec::new(),
            shared_screen: None,
        });
        call.session_use
            .insert(account_id.clone(), SessionUse::InCall);

        assert!(call.end(&account_id));

        assert!(!call.incoming_on_stage);
        assert!(!call.hub_call_devices_applied);
        assert!(!call.call_muted);
        assert!(!call.active_call_camera);
        assert!(call.pending_clear_video_pictures);
        assert_eq!(call.call_chat_unread_count, 0);
        assert!(call.call_started_epoch_secs.is_none());
        assert!(call.call_video_account.is_none());
        assert!(call.active_call_conversation_id.is_none());
        assert!(call.outgoing_call_progress.is_none());
        assert!(call.call_banner.is_none());
        assert!(call.cockpit_selected_participant_id.is_none());
        assert!(call.cockpit_opened_mail_id.is_none());
        assert!(call.active_call_local_share.is_none());
        assert!(call.active_call_remote_share.is_none());
        assert!(call.call_share_sources.is_empty());
        assert!(call.active_call_health.is_none());
        assert!(call.call_media_override.is_none());
        assert!(call.active_video_keys.is_empty());
        assert!(call.pending_video_frames.is_empty());
        assert!(call.pending_stopped_video_keys.is_empty());
        assert_eq!(
            call.session_use.get(&account_id).copied(),
            Some(SessionUse::TeamsClient)
        );
    }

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

    #[test]
    fn a_personal_account_whose_audio_path_is_down_still_offers_a_person_path_when_the_conversation_and_the_dial_field_refuse()
     {
        let account_id = AccountId("home".into());
        let mut hub = boot_personal_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.cached_conversations
            .push(direct_conversation("ada", &account_id));

        assert!(hub.person_path_offers_audio(&account_id));
        assert!(!hub.conversation_place_ready("ada"));
        assert!(!hub.dial_field_may_place(&account_id));
    }

    #[test]
    fn an_org_direct_conversation_can_be_placed_when_the_session_is_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));

        assert!(hub.conversation_place_ready("ada"));
    }

    #[test]
    fn an_org_group_conversation_can_be_placed_when_the_session_is_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.cached_conversations.push(work_conversation(
            "fam",
            &account_id,
            ConversationKind::Group,
        ));

        assert!(hub.conversation_place_ready("fam"));
    }

    #[test]
    fn an_org_meeting_conversation_cannot_be_placed() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.cached_conversations.push(work_conversation(
            "meet",
            &account_id,
            ConversationKind::MeetingChat,
        ));

        assert!(!hub.conversation_place_ready("meet"));
    }

    #[test]
    fn a_busy_account_cannot_place_from_the_open_conversation() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.set_call_banner(Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::Dialing,
        }));
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));

        assert!(!hub.conversation_place_ready("ada"));
    }

    #[test]
    fn a_conversation_cannot_be_placed_when_the_session_is_not_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));

        assert_eq!(hub.session_use(&account_id), SessionUse::Down);
        assert!(!hub.conversation_place_ready("ada"));
    }

    #[test]
    fn the_conversation_check_follows_the_selected_account_when_the_same_id_is_cached_twice() {
        let work = AccountId("work".into());
        let other = AccountId("other".into());
        let mut hub = boot_work_hub(work.clone());
        hub.config.accounts.push(AccountConfig {
            id: other.clone(),
            display_name: "Other".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        hub.mark_session_teams_client(&work);
        hub.mark_session_teams_client(&other);
        hub.cached_conversations
            .push(work_conversation("ada", &work, ConversationKind::Direct));
        hub.cached_conversations.push(work_conversation(
            "ada",
            &other,
            ConversationKind::MeetingChat,
        ));
        hub.selected_conversation_account = Some(other);

        assert!(!hub.conversation_place_ready("ada"));
    }

    #[test]
    fn an_org_account_still_offers_person_path_audio_when_the_session_is_down() {
        let account_id = AccountId("work".into());
        let hub = boot_work_hub(account_id.clone());

        assert_eq!(hub.session_use(&account_id), SessionUse::Down);
        assert!(hub.person_path_offers_audio(&account_id));
    }

    #[test]
    fn an_org_account_offers_person_path_video_without_a_live_audio_path() {
        let account_id = AccountId("work".into());
        let hub = boot_work_hub(account_id.clone());

        assert!(hub.person_path_offers_video(&account_id));
    }

    #[test]
    fn a_personal_account_offers_person_path_video_when_the_audio_path_is_ready() {
        let account_id = AccountId("home".into());
        let mut hub = boot_personal_hub(account_id.clone());
        hub.attach_call_provider(Box::new(OpenAudioCall {
            account_id: account_id.clone(),
        }));

        assert!(hub.person_path_offers_video(&account_id));
    }

    #[test]
    fn the_dial_field_places_an_org_account_with_a_live_call_provider_on_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));

        assert!(hub.dial_field_may_place(&account_id));
    }

    #[test]
    fn the_dial_field_refuses_an_org_account_without_a_live_call_provider() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);

        assert!(!hub.dial_field_may_place(&account_id));
    }

    #[test]
    fn the_dial_field_refuses_when_the_session_is_not_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));

        assert!(!hub.dial_field_may_place(&account_id));
    }

    #[test]
    fn the_dial_field_does_not_place_when_the_session_is_not_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));

        hub.place_from_dial_field("Ada").expect("dial");

        assert!(hub.active_call_account().is_none());
    }

    #[test]
    fn the_cockpit_hangs_up_a_connected_call() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.apply_reported_call(account_id.clone(), Some(CallState::Connected));

        hub.hangup_call(&account_id).expect("hangup");

        assert!(hub.call_banner().is_none());
        assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    }

    #[test]
    fn the_cockpit_rejects_a_ringing_call() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.receive_incoming_call_offer(
            &account_id,
            xbabel_core::IncomingCallOffer {
                ring_id: 1,
                caller: xbabel_core::Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: Some("ada@example.com".into()),
                },
                conversation_id: Some("ada".into()),
                video: false,
                is_group: false,
                subject: None,
            },
            10,
        );

        hub.reject_call(&account_id).expect("reject");

        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn the_cockpit_answers_a_ringing_call() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.receive_incoming_call_offer(
            &account_id,
            xbabel_core::IncomingCallOffer {
                ring_id: 1,
                caller: xbabel_core::Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: Some("ada@example.com".into()),
                },
                conversation_id: Some("ada".into()),
                video: false,
                is_group: false,
                subject: None,
            },
            10,
        );

        hub.answer_call(&account_id).expect("answer");

        assert_eq!(hub.session_use(&account_id), SessionUse::InCall);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn the_person_card_offers_audio_when_the_session_is_down() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));
        hub.open_person_sheet_from_conversation("ada", 1_700_000_200);

        assert!(hub.person_path_buttons().iter().any(|button| {
            matches!(
                &button.path,
                super::people::PersonPath::Audio { account_id: id } if id == &account_id
            )
        }));
    }

    #[test]
    fn the_people_search_offers_audio_when_the_session_is_down() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));
        hub.open_person_sheet_from_conversation("ada", 1_700_000_200);
        hub.close_person_sheet();
        hub.set_calls_people_search_text("Ada");

        assert!(hub.calls_people_rows().iter().any(|row| match row {
            super::people::CallsPeopleRow::Person { paths, .. } => paths.iter().any(|action| {
                matches!(
                    &action.path,
                    super::people::CallsPeoplePath::Audio { account_id: id } if id == &account_id
                )
            }),
            super::people::CallsPeopleRow::Directory { .. } => false,
        }));
    }

    #[test]
    fn the_person_card_places_a_direct_when_the_session_is_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));
        hub.open_person_sheet_from_conversation("ada", 1_700_000_200);

        hub.place_person_call_path(&account_id, xbabel_core::CallStartMedia::Audio)
            .expect("place");

        assert_eq!(hub.active_call_conversation_id(), Some("ada"));
    }

    #[test]
    fn the_people_search_places_audio_when_the_session_is_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));
        hub.open_person_sheet_from_conversation("ada", 1_700_000_200);
        hub.close_person_sheet();
        hub.set_calls_people_search_text("Ada");

        hub.choose_calls_people_path(0, 1).expect("place");

        assert_eq!(hub.active_call_conversation_id(), Some("ada"));
    }

    #[test]
    fn the_dial_field_places_when_the_session_is_the_teams_client() {
        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.attach_call_provider(Box::new(ClosedAudioCall {
            account_id: account_id.clone(),
        }));
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));

        hub.place_from_dial_field("Ada").expect("dial");

        assert_eq!(hub.active_call_conversation_id(), Some("ada"));
    }

    fn boot_personal_hub(account_id: AccountId) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id,
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            }],
            ..HubConfig::default()
        };
        HubController::boot(config, Box::new(store)).expect("boot")
    }

    fn work_conversation(
        id: &str,
        account_id: &AccountId,
        kind: ConversationKind,
    ) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            kind,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: Some("ada-id".into()),
        }
    }

    fn direct_conversation(id: &str, account_id: &AccountId) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: account_id.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: Some("ada-id".into()),
        }
    }

    struct OpenAudioCall {
        account_id: AccountId,
    }

    impl CallProvider for OpenAudioCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn call_state(&self) -> Option<CallState> {
            None
        }

        fn audio_call_ready(&self) -> bool {
            true
        }

        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    struct ClosedAudioCall {
        account_id: AccountId,
    }

    impl CallProvider for ClosedAudioCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn call_state(&self) -> Option<CallState> {
            None
        }

        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn a_call_starts_on_the_saved_hub_call_devices() {
        use xbabel_core::{AudioDevice, CameraDevice, DeviceChoice, DeviceLists};

        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));
        hub.attach_call_provider(Box::new(RecordingDevices {
            account_id: account_id.clone(),
            state: None,
            events: Vec::new(),
            lists: DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Speaker".into(),
                }],
            },
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "USB Camera".into(),
            }],
        }));
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");

        hub.place_call("ada").expect("call");

        let choice = hub.in_call_devices();
        assert_eq!(choice.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(choice.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(choice.camera, DeviceChoice::Device("cam-usb".into()));
    }

    #[test]
    fn a_microphone_choice_during_the_call_leaves_the_saved_hub_call_devices() {
        use xbabel_core::{AudioDevice, CameraDevice, DeviceChoice, DeviceLists};

        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));
        hub.attach_call_provider(Box::new(RecordingDevices {
            account_id: account_id.clone(),
            state: None,
            events: Vec::new(),
            lists: DeviceLists {
                inputs: vec![
                    AudioDevice {
                        index: 1,
                        key: "mic-usb".into(),
                        name: "Shure MV7".into(),
                    },
                    AudioDevice {
                        index: 2,
                        key: "mic-headset".into(),
                        name: "Headset".into(),
                    },
                ],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Speaker".into(),
                }],
            },
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "USB Camera".into(),
            }],
        }));
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.place_call("ada").expect("call");

        hub.select_call_audio_input(&account_id, DeviceChoice::Device("mic-headset".into()))
            .expect("microphone for this call");

        assert_eq!(
            hub.in_call_devices().microphone,
            DeviceChoice::Device("mic-headset".into())
        );
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        let saved = hub
            .hub_call_devices_card()
            .rows
            .into_iter()
            .find(|row| row.role == super::super::hub_call_devices::HubCallDeviceRole::Microphone)
            .expect("microphone row");
        let selected = saved
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone");
        assert_eq!(selected.choice, DeviceChoice::Device("mic-usb".into()));
    }

    #[test]
    fn a_later_moment_in_the_call_does_not_apply_the_saved_devices_again() {
        use xbabel_core::{AudioDevice, CameraDevice, DeviceChoice, DeviceLists};

        let account_id = AccountId("work".into());
        let mut hub = boot_work_hub(account_id.clone());
        hub.mark_session_teams_client(&account_id);
        hub.cached_conversations.push(work_conversation(
            "ada",
            &account_id,
            ConversationKind::Direct,
        ));
        hub.attach_call_provider(Box::new(RecordingDevices {
            account_id: account_id.clone(),
            state: None,
            events: Vec::new(),
            lists: DeviceLists {
                inputs: vec![
                    AudioDevice {
                        index: 1,
                        key: "mic-usb".into(),
                        name: "Shure MV7".into(),
                    },
                    AudioDevice {
                        index: 2,
                        key: "mic-headset".into(),
                        name: "Headset".into(),
                    },
                    AudioDevice {
                        index: 3,
                        key: "mic-other".into(),
                        name: "Other".into(),
                    },
                ],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Speaker".into(),
                }],
            },
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "USB Camera".into(),
            }],
        }));
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.place_call("ada").expect("call");
        hub.select_call_audio_input(&account_id, DeviceChoice::Device("mic-headset".into()))
            .expect("microphone for this call");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-other".into()))
            .expect("save another microphone");

        hub.apply_call_event(
            account_id,
            xbabel_core::CallEvent::State(CallState::Connected),
        );

        assert_eq!(
            hub.in_call_devices().microphone,
            DeviceChoice::Device("mic-headset".into())
        );
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-other".into())
        );
    }

    #[test]
    fn a_meeting_stage_does_not_take_the_saved_hub_call_devices() {
        use xbabel_core::{DeviceChoice, MeetingLink, MeetingPlatform, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });

        hub.join_event_meeting("standup", 1_700_000_000)
            .expect("MeetingStage");

        assert!(hub.active_stage().is_some());
        assert!(hub.call_banner().is_none());
        let choice = hub.in_call_devices();
        assert_eq!(choice.microphone, DeviceChoice::SystemDefault);
        assert_eq!(choice.speaker, DeviceChoice::SystemDefault);
        assert_eq!(choice.camera, DeviceChoice::SystemDefault);
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
    }

    struct RecordingDevices {
        account_id: AccountId,
        state: Option<CallState>,
        events: Vec<xbabel_core::CallEvent>,
        lists: xbabel_core::DeviceLists,
        cameras: Vec<xbabel_core::CameraDevice>,
    }

    impl CallProvider for RecordingDevices {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn call_state(&self) -> Option<CallState> {
            self.state
        }

        fn audio_call_ready(&self) -> bool {
            true
        }

        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            self.state = Some(CallState::Connected);
            Ok(())
        }

        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }

        fn dispatch_call_command(
            &mut self,
            command: xbabel_core::CallCommand,
        ) -> Result<(), ProviderError> {
            use xbabel_core::CallCommand;
            match command {
                CallCommand::RefreshDevices => {
                    self.events
                        .push(xbabel_core::CallEvent::Devices(self.lists.clone()));
                    Ok(())
                }
                CallCommand::ListCameras => {
                    self.events
                        .push(xbabel_core::CallEvent::Cameras(self.cameras.clone()));
                    Ok(())
                }
                CallCommand::SelectInput(_)
                | CallCommand::SelectOutput(_)
                | CallCommand::SelectCamera(_)
                | CallCommand::SetMicSettings(_) => Ok(()),
                _ => Err(ProviderError::unsupported("dispatch_call_command")),
            }
        }

        fn drain_call_events(&mut self) -> Vec<xbabel_core::CallEvent> {
            std::mem::take(&mut self.events)
        }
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
