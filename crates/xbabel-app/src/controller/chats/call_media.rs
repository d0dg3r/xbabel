use super::*;

impl HubController {
    pub fn mute_call(&mut self, account_id: &AccountId, muted: bool) -> Result<(), ProviderError> {
        if !muted && self.microphone_is_turned_off(account_id) {
            return Ok(());
        }
        // The line on the stage says why, and has the button that changes it.
        if !muted && self.has_room_sound(account_id) {
            return Ok(());
        }
        if !muted && self.recording_consent_blocks_media() {
            self.note_recording_consent_notice("calls.notice.consent_first");
            return Ok(());
        }
        // A mute that did not reach the microphone keeps the old state and says why.
        if let Err(err) = self.call_provider_mut(account_id)?.set_muted(muted) {
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        self.call.call_muted = muted;
        if !muted {
            self.forget_call_mute_notice();
        }
        Ok(())
    }

    pub fn is_call_muted(&self) -> bool {
        self.call.call_muted
    }

    /// Live self-view mirror for the **Call** that is up.
    pub fn call_self_view_mirrored(&self) -> bool {
        self.call_self_view_mirrored
    }

    /// Changes the live self-view mirror for this **Call** and leaves the saved mirror.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_call_self_view_mirrored(&mut self, mirrored: bool) {
        self.call_self_view_mirrored = mirrored;
    }

    /// Toggle microphone mute in both directions based on current local/server-synced state.
    pub fn toggle_mute(&mut self, account_id: &AccountId) -> Result<bool, ProviderError> {
        let next = !self.call.call_muted;
        self.mute_call(account_id, next)?;
        Ok(next)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_mic_settings(&self) -> xbabel_core::MicSettings {
        self.call_mic_settings
    }

    /// Apply explicit `MicSettings` to the active `CallProvider`.
    pub fn set_call_mic_settings(
        &mut self,
        account_id: &AccountId,
        settings: xbabel_core::MicSettings,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::SetMicSettings(settings))?;
            provider.drain_call_events()
        };
        self.call_mic_settings = settings;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Switch outgoing noise suppression between `Auto` (DeepFilterNet3), `Low` (WebRTC NS), and `Off` (music mode).
    pub fn set_call_noise_suppression(
        &mut self,
        account_id: &AccountId,
        mode: xbabel_core::NoiseSuppression,
    ) -> Result<(), ProviderError> {
        let settings = xbabel_core::MicSettings {
            noise_suppression: mode,
            music_mode: matches!(mode, xbabel_core::NoiseSuppression::Off),
        };
        self.set_call_mic_settings(account_id, settings)
    }

    /// Trigger `CallCommand::RefreshDevices` on the active `CallProvider` (Linux USB/Bluetooth hotplug).
    pub fn refresh_call_audio_devices(
        &mut self,
        account_id: &AccountId,
    ) -> Result<xbabel_core::DeviceLists, ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            if let Err(err) =
                provider.dispatch_call_command(xbabel_core::CallCommand::RefreshDevices)
            {
                self.call_audio_refreshed = false;
                return Err(err);
            }
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        self.call_audio_refreshed = true;
        Ok(self.call_audio_devices.clone())
    }

    /// Open the Call audio popover, triggering `RefreshDevices` for Linux hotplug first.
    pub fn open_call_audio_menu(
        &mut self,
        account_id: &AccountId,
    ) -> Result<CallAudioPopoverState, ProviderError> {
        self.refresh_call_audio_devices(account_id)?;
        Ok(self.call_audio_popover_state())
    }

    /// Select the active microphone device via `CallCommand::SelectInput`.
    /// On a SIP **Call** the choice lasts for that **Call** and is not saved.
    pub fn select_call_audio_input(
        &mut self,
        account_id: &AccountId,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), ProviderError> {
        if self.sip_call_is_up(account_id) {
            self.selected_audio_input = choice;
            return Ok(());
        }
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider
                .dispatch_call_command(xbabel_core::CallCommand::SelectInput(choice.clone()))?;
            provider.drain_call_events()
        };
        self.selected_audio_input = choice;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Select the active speaker device via `CallCommand::SelectOutput`.
    /// On a SIP **Call** the choice lasts for that **Call** and is not saved.
    pub fn select_call_audio_output(
        &mut self,
        account_id: &AccountId,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), ProviderError> {
        self.send_call_audio_output(account_id, choice.clone())?;
        self.note_call_speaker(choice);
        Ok(())
    }

    /// Sends the speaker choice to the **Provider** without counting it as the user's switch.
    /// Applying the saved **HubCallDevices** goes this way.
    pub(in super::super) fn send_call_audio_output(
        &mut self,
        account_id: &AccountId,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), ProviderError> {
        if self.sip_call_is_up(account_id) {
            self.selected_audio_output = choice;
            return Ok(());
        }
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider
                .dispatch_call_command(xbabel_core::CallCommand::SelectOutput(choice.clone()))?;
            provider.drain_call_events()
        };
        self.selected_audio_output = choice;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    fn audio_device_picker_options(
        &self,
        devices: &[xbabel_core::AudioDevice],
        selected: &xbabel_core::DeviceChoice,
    ) -> Vec<CallAudioDeviceOption> {
        const SYSTEM_ALIAS_PREFIXES: [&str; 3] = ["default", "communication", "sysdefault"];
        let mut options = vec![CallAudioDeviceOption {
            choice: xbabel_core::DeviceChoice::SystemDefault,
            label: self.calls_default_audio_device_label().to_owned(),
            selected: *selected == xbabel_core::DeviceChoice::SystemDefault,
        }];
        for device in devices {
            let trimmed = device.name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let lower_name = trimmed.to_lowercase();
            let lower_key = device.key.to_lowercase();
            if SYSTEM_ALIAS_PREFIXES
                .iter()
                .any(|prefix| lower_name.starts_with(prefix) || lower_key == *prefix)
            {
                continue;
            }
            let choice = xbabel_core::DeviceChoice::Device(device.key.clone());
            options.push(CallAudioDeviceOption {
                selected: *selected == choice,
                choice,
                label: device.name.clone(),
            });
        }
        options
    }

    /// State for the active **Call** audio popover (`Auto`/`Low`/`Off`, microphone & speaker pickers, refresh trigger).
    pub fn call_audio_popover_state(&self) -> CallAudioPopoverState {
        let active_mode = if self.call_mic_settings.music_mode {
            xbabel_core::NoiseSuppression::Off
        } else {
            self.call_mic_settings.noise_suppression
        };
        let noise_options = [
            xbabel_core::NoiseSuppression::Auto,
            xbabel_core::NoiseSuppression::Low,
            xbabel_core::NoiseSuppression::Off,
        ]
        .map(|mode| CallNoiseOption {
            mode,
            label: self.calls_noise_suppression_label(mode),
            selected: active_mode == mode,
        });
        let choice = self.in_call_devices();
        CallAudioPopoverState {
            button_label: self.calls_audio_button_label(),
            noise_heading: self.calls_noise_suppression_heading(),
            noise_options,
            microphone_heading: self.calls_microphone_heading(),
            inputs: self.audio_device_picker_options(self.call_picker_inputs(), &choice.microphone),
            speaker_heading: self.calls_speaker_heading(),
            outputs: self.audio_device_picker_options(self.call_picker_outputs(), &choice.speaker),
            refresh_label: self.calls_refresh_devices_label(),
        }
    }

    /// Live `CallHealth` badge for the Call bar (quality level, RTT ms, packet loss %).
    pub fn call_health_indicator(&self) -> Option<CallHealthIndicator> {
        let health = self.call.active_call_health.as_ref()?;
        Some(CallHealthIndicator {
            level: health.level,
            level_label: self.calls_health_level_label(health.level),
            round_trip_ms: health.round_trip_ms,
            packet_loss_tenths_percent: health.packet_loss_tenths_percent,
            cpu_limited: health.cpu_limited,
            limitation: health.limitation,
            summary: self.calls_health_summary(health),
        })
    }

    /// Enable or disable the local camera for an active Call via `CallCommand::SetCamera`.
    pub fn set_call_camera(
        &mut self,
        account_id: &AccountId,
        enabled: bool,
    ) -> Result<(), ProviderError> {
        if enabled && self.camera_is_turned_off(account_id) {
            return Ok(());
        }
        if enabled && self.recording_consent_blocks_media() {
            self.note_recording_consent_notice("calls.notice.consent_first");
            return Ok(());
        }
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::SetCamera(enabled))?;
            provider.drain_call_events()
        };
        self.call.active_call_camera = enabled;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Toggle the local camera on or off for the active Call.
    pub fn toggle_camera(&mut self, account_id: &AccountId) -> Result<bool, ProviderError> {
        let next = !self.call.active_call_camera;
        self.set_call_camera(account_id, next)?;
        Ok(next)
    }

    /// Enumerate available camera devices on the active CallProvider.
    pub fn refresh_call_cameras(
        &mut self,
        account_id: &AccountId,
    ) -> Result<Vec<xbabel_core::CameraDevice>, ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            if let Err(err) = provider.dispatch_call_command(xbabel_core::CallCommand::ListCameras)
            {
                self.call_cameras_refreshed = false;
                return Err(err);
            }
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        self.call_cameras_refreshed = true;
        Ok(self.call_cameras.clone())
    }

    /// Select a camera device (live-restarting capture if the camera is currently active).
    pub fn select_call_camera(
        &mut self,
        account_id: &AccountId,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider
                .dispatch_call_command(xbabel_core::CallCommand::SelectCamera(choice.clone()))?;
            provider.drain_call_events()
        };
        self.selected_camera = choice;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_cameras(&self) -> &[xbabel_core::CameraDevice] {
        &self.call_cameras
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn selected_camera(&self) -> &xbabel_core::DeviceChoice {
        &self.selected_camera
    }

    fn call_picker_inputs(&self) -> &[xbabel_core::AudioDevice] {
        if self.computer_call_devices.is_some() {
            &self.hub_listed_inputs
        } else {
            &self.call_audio_devices.inputs
        }
    }

    fn call_picker_outputs(&self) -> &[xbabel_core::AudioDevice] {
        if self.computer_call_devices.is_some() {
            &self.hub_listed_outputs
        } else {
            &self.call_audio_devices.outputs
        }
    }

    fn call_picker_cameras(&self) -> &[xbabel_core::CameraDevice] {
        if self.computer_call_devices.is_some() {
            &self.hub_listed_cameras
        } else {
            &self.call_cameras
        }
    }

    /// Camera picker entries for the Call controls (`SystemDefault` plus discovered cameras).
    pub fn call_camera_picker_options(&self) -> Vec<CallCameraOption> {
        let selected = self.in_call_devices().camera;
        let mut options = vec![CallCameraOption {
            choice: xbabel_core::DeviceChoice::SystemDefault,
            label: self.calls_default_camera_label().to_owned(),
            selected: selected == xbabel_core::DeviceChoice::SystemDefault,
        }];
        for camera in self.call_picker_cameras() {
            let choice = xbabel_core::DeviceChoice::Device(camera.key.clone());
            options.push(CallCameraOption {
                selected: selected == choice,
                choice,
                label: camera.name.clone(),
            });
        }
        options
    }

    /// Toolbar state for mid-call screen sharing (Wayland portal vs X11 list).
    pub fn call_share_toolbar_state(&self) -> CallShareToolbarState {
        let sharing = self.call.active_call_local_share.is_some()
            || self
                .call
                .active_video_keys
                .contains(&xbabel_core::VideoKey::LocalScreen);
        let toggle_label = if sharing {
            self.calls_stop_share_label()
        } else {
            self.calls_share_screen_label()
        };
        CallShareToolbarState {
            sharing,
            picker: self.call_share_picker,
            toggle_label,
            portal_screen_label: self.calls_share_entire_screen_label(),
            portal_window_label: self.calls_share_window_label(),
            sources: self.call.call_share_sources.clone(),
            local_share_label: self.call.active_call_local_share.clone(),
            computer_audio_disabled: cfg!(target_os = "linux"),
        }
    }

    /// Query `SharePicker` (`Portal` on Wayland, `List` on X11) and enumerate sources only for `List`.
    pub fn refresh_call_share_sources(
        &mut self,
        account_id: &AccountId,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::RefreshShareSources)?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Stop an active local screen share mid-call.
    pub fn stop_screen_share(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::StopShare)?;
            provider.drain_call_events()
        };
        self.call.active_call_local_share = None;
        self.call
            .active_video_keys
            .remove(&xbabel_core::VideoKey::LocalScreen);
        self.call
            .pending_video_frames
            .remove(&xbabel_core::VideoKey::LocalScreen);
        self.call
            .pending_stopped_video_keys
            .push(xbabel_core::VideoKey::LocalScreen);
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Enable or disable computer-audio sharing during screen share (disabled on Linux in V1).
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    pub fn set_call_share_sound(
        &mut self,
        account_id: &AccountId,
        enabled: bool,
    ) -> Result<(), ProviderError> {
        if cfg!(target_os = "linux") && enabled {
            return Err(ProviderError::new(
                "Computer-Audio-Freigabe ist unter Linux in V1 deaktiviert",
            ));
        }
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::SetShareSound(enabled))?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// View model for the active **Call** media stage (remote HD Participant tiles, shared screen, mirrored self-view PiP).
    pub fn call_stage_view_model(&self) -> Option<CallStageViewModel> {
        let account_id = self.call.call_video_account.clone().or_else(|| {
            self.call
                .call_banner
                .as_ref()
                .filter(|b| matches!(b.state, CallState::Connected | CallState::Dialing))
                .map(|b| b.account_id.clone())
        })?;
        let media = self.call_media_surface();
        let rows = self.active_call_participant_rows();
        let row = |id: &str| rows.iter().find(|r| r.participant.id == id);
        let muted = |id: &str| row(id).and_then(|r| r.muted);
        let dominant = |id: &str| row(id).is_some_and(|r| r.dominant_speaker);
        let mut remote_tiles = Vec::new();
        let mut seen_ids = HashSet::new();
        if let Some(surface) = &media {
            for tile in &surface.tiles {
                let key = xbabel_core::VideoKey::Participant(tile.participant.id.clone());
                let has_video = self.call.active_video_keys.contains(&key);
                seen_ids.insert(tile.participant.id.clone());
                remote_tiles.push(CallRemoteTile {
                    participant_id: tile.participant.id.clone(),
                    display_name: tile.participant.display_name.clone(),
                    origin_mark: self.participant_origin_mark(&tile.participant.id),
                    image: self.resolve_participant_avatar(
                        &tile.participant.id,
                        tile.participant.email.as_deref(),
                    ),
                    video_key: key,
                    has_video,
                    muted: muted(&tile.participant.id),
                    dominant_speaker: dominant(&tile.participant.id),
                    reaction: self.shown_call_reaction(&tile.participant.id),
                });
            }
        }
        for key in &self.call.active_video_keys {
            if let xbabel_core::VideoKey::Participant(id) = key
                && seen_ids.insert(id.clone())
            {
                remote_tiles.push(CallRemoteTile {
                    participant_id: id.clone(),
                    display_name: id.clone(),
                    origin_mark: self.participant_origin_mark(id),
                    image: self.resolve_participant_avatar(id, None),
                    video_key: key.clone(),
                    has_video: true,
                    muted: muted(id),
                    dominant_speaker: dominant(id),
                    reaction: self.shown_call_reaction(id),
                });
            }
        }
        let local_shared_screen = if self.call.active_call_local_share.is_some()
            || self
                .call
                .active_video_keys
                .contains(&xbabel_core::VideoKey::LocalScreen)
        {
            let sharer_name = match self.call.active_call_local_share.as_deref() {
                Some(label) if !label.trim().is_empty() => {
                    format!("{} ({})", self.calls_local_share_label(), label)
                }
                _ => self.calls_local_share_label().to_owned(),
            };
            Some(CallSharedScreenStage {
                video_key: xbabel_core::VideoKey::LocalScreen,
                sharer_name,
                is_local: true,
            })
        } else {
            None
        };
        let shared_screen = local_shared_screen
            .or_else(|| {
                media
                    .as_ref()
                    .and_then(|m| m.shared_screen.as_ref())
                    .map(|share| CallSharedScreenStage {
                        video_key: xbabel_core::VideoKey::Screen,
                        sharer_name: share.participant.display_name.clone(),
                        is_local: false,
                    })
            })
            .or_else(|| {
                self.call.active_call_remote_share.as_ref().map(|sharer| {
                    let display = remote_tiles
                        .iter()
                        .find(|tile| tile.participant_id == *sharer)
                        .map(|tile| tile.display_name.clone())
                        .unwrap_or_else(|| sharer.clone());
                    CallSharedScreenStage {
                        video_key: xbabel_core::VideoKey::Screen,
                        sharer_name: display,
                        is_local: false,
                    }
                })
            })
            .or_else(|| {
                self.call
                    .active_video_keys
                    .contains(&xbabel_core::VideoKey::Screen)
                    .then(|| CallSharedScreenStage {
                        video_key: xbabel_core::VideoKey::Screen,
                        sharer_name: self.calls_shared_screen_heading().to_owned(),
                        is_local: false,
                    })
            });
        let layout = if shared_screen.is_some() {
            CallStageLayout::CameraStripAboveShare
        } else {
            CallStageLayout::TileGrid
        };
        let self_view_pip = self.call.active_call_camera.then(|| CallSelfViewPip {
            video_key: xbabel_core::VideoKey::LocalCamera,
            label: self.calls_self_view_label().to_owned(),
            mirrored: self.call_self_view_mirrored(),
        });
        Some(CallStageViewModel {
            account_id,
            layout,
            remote_tiles,
            shared_screen,
            self_view_pip,
        })
    }

    /// The live **Call**'s **Participant**s with mute, camera and the dominant speaker marked.
    pub fn active_call_participant_rows(&self) -> Vec<CallParticipantRow> {
        let marks = self.active_call_participant_marks();
        self.active_call_participants()
            .into_iter()
            .map(|participant| {
                let state = marks
                    .and_then(|m| m.states.iter().find(|s| s.participant_id == participant.id));
                let dominant_speaker = marks
                    .and_then(|m| m.dominant_speaker.as_deref())
                    .is_some_and(|id| id == participant.id);
                CallParticipantRow {
                    muted: state.map(|s| s.muted),
                    camera: state.map(|s| s.camera),
                    dominant_speaker,
                    reaction: self.shown_call_reaction(&participant.id),
                    participant,
                }
            })
            .collect()
    }

    /// The markers the live **Call**'s **Provider** reported, if it reported any.
    fn active_call_participant_marks(&self) -> Option<&xbabel_core::CallParticipantMarks> {
        let (account_id, marks) = self.call_participant_marks.as_ref()?;
        (self.active_call_account() == Some(account_id)).then_some(marks)
    }

    /// Flush queued video frame uploads, stopped streams, and hangup clears into `CallPictures`.
    pub(crate) fn flush_call_pictures(
        &mut self,
        pictures: &mut crate::call_pictures::CallPictures,
        now: std::time::Instant,
        drop_hook: &mut impl crate::call_pictures::ImageDropHook,
    ) {
        if std::mem::take(&mut self.call.pending_clear_video_pictures) {
            pictures.clear(drop_hook);
        }
        for key in std::mem::take(&mut self.call.pending_stopped_video_keys) {
            pictures.forget(&key, drop_hook);
        }
        let frames = std::mem::take(&mut self.call.pending_video_frames);
        if !frames.is_empty() {
            pictures.apply_frames(frames, now, drop_hook);
        }
    }

    /// Apply a `CallEvent` from an async calling runtime or provider into Hub state.
    pub fn apply_call_event(&mut self, account_id: AccountId, event: xbabel_core::CallEvent) {
        self.note_call_timer(&account_id, &event);
        self.note_held_call(&account_id, &event);
        match event {
            xbabel_core::CallEvent::State(state) => match state {
                CallState::Ended => {
                    self.forget_live_call(&account_id);
                    if account_id == jitsi_hub_account_id() {
                        self.end_jitsi_meeting_chat();
                    }
                    let return_surface = self.call_banner_surface();
                    self.end_call(&account_id);
                    self.return_to_call_banner_surface(return_surface);
                    self.publish_call_report_after_hangup(&account_id);
                    self.take_back_held_call(&account_id);
                }
                CallState::Connected if account_id == jitsi_hub_account_id() => {
                    self.apply_reported_call(account_id, Some(CallState::Connected));
                    self.start_jitsi_meeting_chat();
                }
                other => self.apply_reported_call(account_id, Some(other)),
            },
            xbabel_core::CallEvent::Muted(muted) => {
                self.call.call_muted = muted;
                if !muted {
                    self.forget_call_mute_notice();
                }
            }
            xbabel_core::CallEvent::MicSettings(settings) => {
                self.call_mic_settings = settings;
            }
            xbabel_core::CallEvent::Devices(lists) => {
                self.call_audio_devices = lists;
            }
            xbabel_core::CallEvent::SelectedAudioDevices { input, output } => {
                self.selected_audio_input = input;
                self.selected_audio_output = output;
            }
            xbabel_core::CallEvent::Health(health) => {
                self.call.active_call_health = Some(health);
            }
            xbabel_core::CallEvent::Camera(camera) => {
                self.call.active_call_camera = camera;
                if !camera {
                    self.call
                        .active_video_keys
                        .remove(&xbabel_core::VideoKey::LocalCamera);
                    self.call
                        .pending_video_frames
                        .remove(&xbabel_core::VideoKey::LocalCamera);
                    self.call
                        .pending_stopped_video_keys
                        .push(xbabel_core::VideoKey::LocalCamera);
                }
            }
            xbabel_core::CallEvent::Cameras(cameras) => {
                self.call_cameras = cameras;
            }
            xbabel_core::CallEvent::SharePicker(picker) => {
                self.call_share_picker = picker;
            }
            xbabel_core::CallEvent::ShareSources(sources) => {
                self.call.call_share_sources = sources;
            }
            xbabel_core::CallEvent::LocalShare(label) => {
                let stopped = label.is_none();
                self.call.active_call_local_share = label;
                if stopped {
                    self.call
                        .active_video_keys
                        .remove(&xbabel_core::VideoKey::LocalScreen);
                    self.call
                        .pending_video_frames
                        .remove(&xbabel_core::VideoKey::LocalScreen);
                    self.call
                        .pending_stopped_video_keys
                        .push(xbabel_core::VideoKey::LocalScreen);
                }
            }
            xbabel_core::CallEvent::ScreenShare(sharer) => {
                let stopped = sharer.is_none();
                self.note_call_presenter(sharer);
                if stopped {
                    self.call
                        .active_video_keys
                        .remove(&xbabel_core::VideoKey::Screen);
                    self.call
                        .pending_video_frames
                        .remove(&xbabel_core::VideoKey::Screen);
                    self.call
                        .pending_stopped_video_keys
                        .push(xbabel_core::VideoKey::Screen);
                }
            }
            xbabel_core::CallEvent::VideoReady(frames) => {
                for (key, picture) in frames {
                    self.call.active_video_keys.insert(key.clone());
                    self.call.pending_video_frames.insert(key, picture);
                }
            }
            xbabel_core::CallEvent::VideoStopped(key) => {
                self.call.active_video_keys.remove(&key);
                self.call.pending_video_frames.remove(&key);
                self.call.pending_stopped_video_keys.push(key);
            }
            xbabel_core::CallEvent::Failed(message) => {
                self.chat_error = Some(message);
            }
            xbabel_core::CallEvent::Refused(refusal) => {
                self.on_meeting_refused(&account_id, &refusal);
            }
            xbabel_core::CallEvent::IncomingRing(offer) => {
                let alert =
                    self.receive_incoming_call_offer(&account_id, offer, Local::now().hour() as u8);
                self.message_alerts.push(alert);
            }
            xbabel_core::CallEvent::RingEnded { ring_id, .. } => {
                let matches = self
                    .incoming_offer
                    .as_ref()
                    .is_some_and(|(id, offer)| id == &account_id && offer.ring_id == ring_id);
                if matches {
                    self.finish_unanswered_incoming(&account_id);
                    self.incoming_offer = None;
                    self.call.incoming_on_stage = false;
                    if self.session_use(&account_id) == SessionUse::InCall {
                        self.set_call_banner(Some(CallBanner {
                            account_id,
                            state: CallState::Connected,
                        }));
                    } else if self.call.call_banner.as_ref().is_some_and(|b| {
                        b.account_id == account_id && b.state == CallState::RingingIncoming
                    }) {
                        self.set_call_banner(None);
                        self.call.call_started_epoch_secs = None;
                    }
                }
            }
            xbabel_core::CallEvent::Media(surface) => {
                if account_id == jitsi_hub_account_id() {
                    // Jitsi lists only the others, and has no other **Call**s than meetings.
                    self.note_others_in_meeting(account_id, !surface.tiles.is_empty());
                }
                self.call.call_media_override = Some(surface);
            }
            xbabel_core::CallEvent::Lobby(waiting) => self.note_call_lobby(account_id, waiting),
            xbabel_core::CallEvent::LobbyWait(waiting) => {
                self.note_call_lobby_wait(account_id, waiting)
            }
            xbabel_core::CallEvent::ParticipantMarks(marks) => {
                self.note_transcript_speaker(marks.dominant_speaker.as_deref());
                self.call_participant_marks = Some((account_id, marks));
            }
            xbabel_core::CallEvent::MeetingChat(line) => self.on_jitsi_meeting_chat_line(line),
            xbabel_core::CallEvent::Reactions {
                participant_id,
                reactions,
            } => self.on_call_reactions(account_id, participant_id, &reactions),
            xbabel_core::CallEvent::Progress(progress) => {
                self.call.outgoing_call_progress = Some(progress);
                self.sync_call_sound();
            }
            // `note_call_timer` and `note_held_call` above.
            xbabel_core::CallEvent::HeldCallMoved
            | xbabel_core::CallEvent::HeldCallEnded
            | xbabel_core::CallEvent::HeldCallMerged { .. }
            | xbabel_core::CallEvent::MergeFailed
            | xbabel_core::CallEvent::MeetingTimer(_)
            | xbabel_core::CallEvent::MayRunMeetingTimer(_) => {}
            xbabel_core::CallEvent::TurnedOffForMe(off) => {
                self.note_turned_off_for_me(account_id, off)
            }
            xbabel_core::CallEvent::ParticipantOrigins(origins) => {
                self.note_participant_origins(account_id, origins)
            }
            xbabel_core::CallEvent::OthersInMeeting(others) => {
                self.note_others_in_meeting(account_id, others)
            }
            xbabel_core::CallEvent::EndKind(kind) => self.note_call_end_kind(kind),
            xbabel_core::CallEvent::Hold(state) => self.note_call_hold(account_id, state),
            xbabel_core::CallEvent::RecordingConsentRequired(required) => {
                self.note_recording_consent_required(account_id, required)
            }
            xbabel_core::CallEvent::RecordingRunning(running) => {
                if !running {
                    self.forget_recording_started();
                }
                self.note_recording_running(account_id, running)
            }
            xbabel_core::CallEvent::AudioSample(sample) => {
                self.note_call_audio_sample(account_id, sample)
            }
            xbabel_core::CallEvent::Notice(notice) => {
                self.note_call_hold_notice(&notice);
                self.note_call_lobby_notice(&notice);
                self.note_recording_consent_notice(&notice);
                self.note_call_mute_notice(account_id, &notice);
            }
            xbabel_core::CallEvent::CaptureStarted {
                recording,
                transcription,
                by,
            } => self.note_capture_started(account_id, recording, transcription, by),
            xbabel_core::CallEvent::PresentedContent(content) => {
                self.note_presented_content(account_id, content)
            }
            xbabel_core::CallEvent::Renegotiating { .. } => {}
        }
    }

    pub(crate) fn session_use(&self, account_id: &AccountId) -> SessionUse {
        self.call
            .session_use
            .get(account_id)
            .copied()
            .unwrap_or(SessionUse::Down)
    }

    pub(crate) fn blocks_teams_join(&self, account_id: &AccountId) -> bool {
        self.session_use(account_id) == SessionUse::InCall
    }

    pub(crate) fn mark_session_borrowed(&mut self, account_id: &AccountId) {
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::BorrowedByMeeting);
    }

    pub(crate) fn mark_session_teams_client(&mut self, account_id: &AccountId) {
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::TeamsClient);
    }

    pub(crate) fn restore_session_use(&mut self, account_id: &AccountId, previous: SessionUse) {
        self.call.session_use.insert(account_id.clone(), previous);
    }

    pub(crate) fn apply_reported_call(&mut self, account_id: AccountId, state: Option<CallState>) {
        match state {
            Some(CallState::Connected) => {
                self.clear_call_report_for_next_call();
                self.call.outgoing_call_progress = None;
                self.finish_connected_call(account_id)
            }
            Some(CallState::Dialing) => {
                self.clear_call_report_for_next_call();
                self.call.call_video_account = None;
                self.call.call_started_epoch_secs = None;
                self.call_audio_refreshed = false;
                self.call_cameras_refreshed = false;
                self.set_call_banner(Some(CallBanner {
                    account_id,
                    state: CallState::Dialing,
                }));
            }
            _ => {}
        }
    }

    /// An answered **Call** is connected when its **Provider** says so. A Teams Personal page
    /// still reports Dialing after Accept; `follow_call_state` connects it once the page is in.
    pub(crate) fn finish_answered_call(&mut self, account_id: AccountId) {
        let state = self
            .call_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
            .and_then(|provider| provider.call_state());
        if state == Some(CallState::Dialing) {
            self.apply_reported_call(account_id, state);
        } else {
            self.finish_connected_call(account_id);
        }
    }

    pub(crate) fn finish_connected_call(&mut self, account_id: AccountId) {
        if self.session_use(&account_id) == SessionUse::BorrowedByMeeting {
            return;
        }
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::InCall);
        self.set_call_banner(Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::Connected,
        }));
        if self.call.call_started_epoch_secs.is_none() {
            self.call.call_started_epoch_secs = Some(Utc::now().timestamp());
        }
        self.call.call_video_account = Some(account_id.clone());
        self.set_section(HubSection::Calls);
        // Hub-owned Call media (tiles / shared screen) stays in-window — no second Teams window.
        // A native library Call owns that surface even before the first media event arrives.
        let hub_media = self.library_call_accounts.contains(&account_id)
            || self
                .call_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
                .and_then(|provider| provider.call_media())
                .is_some();
        // Only a Teams **Session** has a client window; the Jitsi **Call** shows in the cockpit.
        // A Teams Personal **Call** lives in the windowless page that rang or dialed it: a
        // relaunch kills that page and the **Call** with it, so it stays windowless.
        if !hub_media
            && account_id != jitsi_hub_account_id()
            && !self.account_is_personal_teams(&account_id)
        {
            self.show_teams_client_call_window(&account_id);
        }
        self.stop_device_check();
        if self.computer_call_devices.is_some() {
            let _ = self.refresh_hub_call_devices();
        }
        self.apply_saved_hub_call_devices_once(&account_id);
    }

    fn sip_call_is_up(&self, account_id: &AccountId) -> bool {
        self.account_is_sip(account_id)
            && self.call.call_banner.as_ref().is_some_and(|banner| {
                &banner.account_id == account_id
                    && matches!(banner.state, CallState::Dialing | CallState::Connected)
            })
    }

    fn account_is_personal_teams(&self, account_id: &AccountId) -> bool {
        self.config.accounts.iter().any(|account| {
            &account.id == account_id && account.provider == ProviderKind::TeamsPersonal
        })
    }

    pub(in super::super) fn account_is_sip(&self, account_id: &AccountId) -> bool {
        self.config
            .accounts
            .iter()
            .any(|account| &account.id == account_id && account.provider == ProviderKind::Sip)
    }

    pub(crate) fn call_provider_mut(
        &mut self,
        account_id: &AccountId,
    ) -> Result<&mut Box<dyn CallProvider>, ProviderError> {
        let missing = self.settings_call_provider_missing();
        self.call_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
            .ok_or_else(|| ProviderError::new(missing))
    }
}
