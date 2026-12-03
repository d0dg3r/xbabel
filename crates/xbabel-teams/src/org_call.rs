//! Org Call from Conversation via the library CallProvider (fake calling transport in tests).

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use tokio::sync::mpsc;
use xbabel_core::{
    AccountId, AudioDevice, CallCommand, CallEndKind, CallEvent, CallHealth, CallHealthLimitation,
    CallMediaSurface, CallProgress, CallProvider, CallRenegotiationKind, CallScreenShare,
    CallStartMedia, CallState, CallTarget, CallTile, CameraDevice, DeviceChoice, DeviceLists,
    IncomingCallOffer, MicSettings, NetworkLevel, NoiseSuppression, Participant, ProviderError,
    ShareKind, SharePicker, ShareSource, VideoKey, VideoPicture,
};

/// Thin calling seam so Hub tests never open a browser or real media.
pub trait OrgCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError>;
    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError>;
    fn answer(&mut self) -> Result<(), ProviderError>;
    fn reject(&mut self) -> Result<(), ProviderError>;
    fn hangup(&mut self) -> Result<(), ProviderError>;
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError>;
    fn set_mic_settings(&mut self, _settings: &MicSettings) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("set_mic_settings"))
    }
    fn select_input(&mut self, _choice: &DeviceChoice) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("select_input"))
    }
    fn select_output(&mut self, _choice: &DeviceChoice) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("select_output"))
    }
    fn refresh_devices(&mut self) -> Result<DeviceLists, ProviderError> {
        Err(ProviderError::unsupported("refresh_devices"))
    }
    fn set_camera(&mut self, _enabled: bool) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("set_camera"))
    }
    fn select_camera(&mut self, _choice: &DeviceChoice) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("select_camera"))
    }
    fn list_cameras(&mut self) -> Result<Vec<CameraDevice>, ProviderError> {
        Err(ProviderError::unsupported("list_cameras"))
    }
    fn share_picker(&self) -> SharePicker {
        map_share_picker(calling::screen::current_share_picker())
    }
    fn list_share_sources(&mut self) -> Result<Vec<ShareSource>, ProviderError> {
        Err(ProviderError::unsupported("list_share_sources"))
    }
    fn start_portal_share(&mut self, _kind: ShareKind) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("start_portal_share"))
    }
    fn start_share(&mut self, _source: &ShareSource) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("start_share"))
    }
    fn stop_share(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("stop_share"))
    }
    fn set_share_sound(&mut self, _enabled: bool) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("set_share_sound"))
    }
}

/// Placeholder until a live `calling` transport is wired; Hub shows the error (no page bridge).
#[derive(Debug, Default, Clone, Copy)]
pub struct UnconnectedOrgCallTransport;

impl OrgCallTransport for UnconnectedOrgCallTransport {
    fn place(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new(
            xbabel_core::call_messages::TRANSPORT_NOT_CONNECTED,
        ))
    }

    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new(
            xbabel_core::call_messages::TRANSPORT_NOT_CONNECTED,
        ))
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new(
            xbabel_core::call_messages::TRANSPORT_NOT_CONNECTED,
        ))
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new(
            xbabel_core::call_messages::TRANSPORT_NOT_CONNECTED,
        ))
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new(
            xbabel_core::call_messages::TRANSPORT_NOT_CONNECTED,
        ))
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Err(ProviderError::new(
            xbabel_core::call_messages::TRANSPORT_NOT_CONNECTED,
        ))
    }
}

/// Records Org Call signalling for provider tests.
#[derive(Debug, Clone)]
pub struct FakeOrgCallTransport {
    log: Rc<RefCell<Vec<String>>>,
    fail_with: Option<String>,
}

impl FakeOrgCallTransport {
    pub fn recording(log: Rc<RefCell<Vec<String>>>) -> Self {
        Self {
            log,
            fail_with: None,
        }
    }

    /// Every signalling call fails with the given Hub-visible message (no page-bridge fallback).
    pub fn failing(message: impl Into<String>) -> Self {
        Self {
            log: Rc::new(RefCell::new(Vec::new())),
            fail_with: Some(message.into()),
        }
    }
}

impl OrgCallTransport for FakeOrgCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log
            .borrow_mut()
            .push(format!("place:{conversation_id}"));
        Ok(())
    }

    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(format!("join:{meeting_url}"));
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("answer".into());
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("reject".into());
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("hangup".into());
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(format!("mute:{muted}"));
        Ok(())
    }

    fn set_mic_settings(&mut self, settings: &MicSettings) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let noise = match settings.noise_suppression {
            NoiseSuppression::Auto => "auto",
            NoiseSuppression::Low => "low",
            NoiseSuppression::Off => "off",
        };
        self.log
            .borrow_mut()
            .push(format!("set_mic_settings:{noise}:{}", settings.music_mode));
        Ok(())
    }

    fn select_input(&mut self, choice: &DeviceChoice) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let label = match choice {
            DeviceChoice::SystemDefault => "default",
            DeviceChoice::Device(key) => key.as_str(),
        };
        self.log.borrow_mut().push(format!("select_input:{label}"));
        Ok(())
    }

    fn select_output(&mut self, choice: &DeviceChoice) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let label = match choice {
            DeviceChoice::SystemDefault => "default",
            DeviceChoice::Device(key) => key.as_str(),
        };
        self.log.borrow_mut().push(format!("select_output:{label}"));
        Ok(())
    }

    fn refresh_devices(&mut self) -> Result<DeviceLists, ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("refresh_devices".into());
        Ok(DeviceLists::default())
    }

    fn set_camera(&mut self, enabled: bool) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(format!("camera:{enabled}"));
        Ok(())
    }

    fn select_camera(&mut self, choice: &DeviceChoice) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let label = match choice {
            DeviceChoice::SystemDefault => "default",
            DeviceChoice::Device(key) => key.as_str(),
        };
        self.log.borrow_mut().push(format!("select_camera:{label}"));
        Ok(())
    }

    fn list_cameras(&mut self) -> Result<Vec<CameraDevice>, ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("list_cameras".into());
        Ok(Vec::new())
    }

    fn list_share_sources(&mut self) -> Result<Vec<ShareSource>, ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("list_share_sources".into());
        Ok(Vec::new())
    }

    fn start_portal_share(&mut self, kind: ShareKind) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let tag = match kind {
            ShareKind::Screen => "screen",
            ShareKind::Window => "window",
        };
        self.log
            .borrow_mut()
            .push(format!("start_portal_share:{tag}"));
        Ok(())
    }

    fn start_share(&mut self, source: &ShareSource) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log
            .borrow_mut()
            .push(format!("start_share:{}:{}", source.id, source.title));
        Ok(())
    }

    fn stop_share(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("stop_share".into());
        Ok(())
    }

    fn set_share_sound(&mut self, enabled: bool) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log
            .borrow_mut()
            .push(format!("set_share_sound:{enabled}"));
        Ok(())
    }
}

/// Format a directory user id or MRI into a canonical Teams `8:orgid:<id>` MRI.
pub fn org_callee_mri(id_or_mri: &str) -> String {
    chatsvc::members::user_mri(id_or_mri)
}

/// Map a framework-free `CallTarget` into `calling::CallSpec`.
pub fn to_calling_spec(target: &CallTarget) -> Result<calling::CallSpec, ProviderError> {
    match target {
        CallTarget::People {
            conversation_id,
            callees,
        } => Ok(calling::CallSpec::People {
            callees: callees
                .iter()
                .map(|callee| calling::Callee {
                    mri: org_callee_mri(&callee.id),
                    display_name: callee.display_name.clone(),
                })
                .collect(),
            thread_id: conversation_id.clone(),
        }),
        CallTarget::Meeting {
            url,
            conversation_id,
            tenant_id,
            organizer_id,
            meeting_data_json,
        } => {
            let parsed = calling::breakout::target_from_join_url(url);
            let meeting_data = meeting_data_json
                .as_deref()
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
                .or_else(|| {
                    parsed
                        .as_ref()
                        .and_then(|target| target.meeting_data.clone())
                });
            let thread_id = conversation_id
                .clone()
                .or_else(|| parsed.as_ref().map(|target| target.thread_id.clone()))
                .ok_or_else(|| ProviderError::new("Meeting-Link enthält keine Conversation-ID"))?;
            let tenant_id = tenant_id
                .clone()
                .or_else(|| parsed.as_ref().map(|target| target.tenant_id.clone()))
                .ok_or_else(|| ProviderError::new("Meeting-Link enthält keine Tenant-ID"))?;
            let organizer_id = organizer_id
                .clone()
                .or_else(|| parsed.as_ref().map(|target| target.organizer_id.clone()))
                .ok_or_else(|| ProviderError::new("Meeting-Link enthält keine Organizer-ID"))?;
            Ok(calling::CallSpec::Meeting(calling::MeetingTarget {
                thread_id,
                tenant_id,
                organizer_id,
                meeting_data,
            }))
        }
    }
}

/// Map `calling::AcceptMode` from framework-free `CallStartMedia`.
pub fn to_accept_mode(media: CallStartMedia) -> calling::AcceptMode {
    match media {
        CallStartMedia::Audio => calling::AcceptMode::Audio,
        CallStartMedia::Video => calling::AcceptMode::Video,
    }
}

/// Map `calling::EndKind` into framework-free `CallEndKind`.
pub fn map_end_kind(kind: calling::EndKind) -> CallEndKind {
    match kind {
        calling::EndKind::Normal => CallEndKind::Normal,
        calling::EndKind::Cancelled => CallEndKind::Cancelled,
        calling::EndKind::Declined => CallEndKind::Declined,
        calling::EndKind::NoAnswer => CallEndKind::NoAnswer,
        calling::EndKind::Unavailable => CallEndKind::Unavailable,
        calling::EndKind::AnsweredElsewhere => CallEndKind::AnsweredElsewhere,
        calling::EndKind::Forwarded => CallEndKind::Forwarded,
        calling::EndKind::MediaError => CallEndKind::MediaError,
        calling::EndKind::RoomClosed => CallEndKind::RoomClosed,
        calling::EndKind::Removed => CallEndKind::Removed,
        calling::EndKind::Other => CallEndKind::Other,
    }
}

/// Map `calling::CallState` into framework-free `CallState`.
pub fn map_call_state(state: calling::CallState) -> Option<CallState> {
    match state {
        calling::CallState::Idle => None,
        calling::CallState::Connecting => Some(CallState::Dialing),
        calling::CallState::Connected { .. } | calling::CallState::Reconnecting { .. } => {
            Some(CallState::Connected)
        }
        calling::CallState::Ended { .. } => Some(CallState::Ended),
    }
}

/// Map `calling::EngineEvent` into framework-free `CallEvent`.
pub fn map_engine_event(event: calling::EngineEvent) -> CallEvent {
    match event {
        calling::EngineEvent::Incoming(ring) => CallEvent::IncomingRing(IncomingCallOffer {
            ring_id: ring.ring_id,
            caller: Participant {
                id: ring.caller.mri,
                display_name: ring.caller.display_name,
                email: None,
            },
            conversation_id: ring.thread_id,
            video: ring.video,
            is_group: ring.is_group,
            subject: ring.subject,
        }),
        calling::EngineEvent::RingEnded {
            ring_id,
            kind,
            answered_by,
        } => CallEvent::RingEnded {
            ring_id,
            kind: map_end_kind(kind),
            answered_by,
        },
    }
}

/// Map `calling::VideoKey` into framework-free `VideoKey`.
pub fn map_video_key(key: calling::VideoKey) -> VideoKey {
    match key {
        calling::VideoKey::Person(id) => VideoKey::Participant(id),
        calling::VideoKey::Screen => VideoKey::Screen,
        calling::VideoKey::LocalCamera => VideoKey::LocalCamera,
        calling::VideoKey::LocalScreen => VideoKey::LocalScreen,
    }
}

/// Map `calling::VideoPicture` into framework-free `VideoPicture`.
pub fn map_video_picture(picture: &calling::VideoPicture) -> VideoPicture {
    VideoPicture {
        width: picture.width,
        height: picture.height,
        bgra: picture.bgra.clone(),
    }
}

/// Map `calling::CameraDevice` into framework-free `CameraDevice`.
pub fn map_camera_device(device: calling::CameraDevice) -> CameraDevice {
    CameraDevice {
        key: device.key,
        name: device.name,
    }
}

/// Map framework-free `NoiseSuppression` into `calling::NoiseSuppression`.
pub fn to_calling_noise_suppression(mode: NoiseSuppression) -> calling::NoiseSuppression {
    match mode {
        NoiseSuppression::Auto => calling::NoiseSuppression::Auto,
        NoiseSuppression::Low => calling::NoiseSuppression::Low,
        NoiseSuppression::Off => calling::NoiseSuppression::Off,
    }
}

/// Map `calling::NoiseSuppression` into framework-free `NoiseSuppression`.
pub fn map_noise_suppression(mode: calling::NoiseSuppression) -> NoiseSuppression {
    match mode {
        calling::NoiseSuppression::Auto => NoiseSuppression::Auto,
        calling::NoiseSuppression::Low => NoiseSuppression::Low,
        calling::NoiseSuppression::Off => NoiseSuppression::Off,
    }
}

/// Map framework-free `MicSettings` into `calling::MicSettings`.
pub fn to_calling_mic_settings(settings: MicSettings) -> calling::MicSettings {
    calling::MicSettings {
        noise_suppression: to_calling_noise_suppression(settings.noise_suppression),
        music_mode: settings.music_mode,
    }
}

/// Map `calling::MicSettings` into framework-free `MicSettings`.
pub fn map_mic_settings(settings: calling::MicSettings) -> MicSettings {
    MicSettings {
        noise_suppression: map_noise_suppression(settings.noise_suppression),
        music_mode: settings.music_mode,
    }
}

/// Map framework-free `DeviceChoice` into `calling::DeviceChoice`.
pub fn to_calling_device_choice(choice: &DeviceChoice) -> calling::DeviceChoice {
    match choice {
        DeviceChoice::SystemDefault => calling::DeviceChoice::SystemDefault,
        DeviceChoice::Device(key) => calling::DeviceChoice::Device(key.clone()),
    }
}

/// Map `calling::DeviceChoice` into framework-free `DeviceChoice`.
pub fn map_device_choice(choice: calling::DeviceChoice) -> DeviceChoice {
    match choice {
        calling::DeviceChoice::SystemDefault => DeviceChoice::SystemDefault,
        calling::DeviceChoice::Device(key) => DeviceChoice::Device(key),
    }
}

/// Map `calling::AudioDevice` into framework-free `AudioDevice`.
pub fn map_audio_device(device: calling::AudioDevice) -> AudioDevice {
    AudioDevice {
        index: device.index,
        key: device.key(),
        name: device.name,
    }
}

/// Map `calling::DeviceLists` into framework-free `DeviceLists`.
pub fn map_device_lists(lists: calling::DeviceLists) -> DeviceLists {
    DeviceLists {
        inputs: lists.inputs.into_iter().map(map_audio_device).collect(),
        outputs: lists.outputs.into_iter().map(map_audio_device).collect(),
    }
}

/// Map `calling::NetworkLevel` into framework-free `NetworkLevel`.
pub fn map_network_level(level: calling::NetworkLevel) -> NetworkLevel {
    match level {
        calling::NetworkLevel::Good => NetworkLevel::Good,
        calling::NetworkLevel::Poor => NetworkLevel::Poor,
        calling::NetworkLevel::Bad => NetworkLevel::Bad,
    }
}

/// Map `calling::Limitation` into framework-free `CallHealthLimitation`.
pub fn map_health_limitation(limitation: calling::Limitation) -> CallHealthLimitation {
    match limitation {
        calling::Limitation::None => CallHealthLimitation::None,
        calling::Limitation::Cpu => CallHealthLimitation::Cpu,
        calling::Limitation::Bandwidth => CallHealthLimitation::Bandwidth,
    }
}

/// Map `calling::CallHealth` into framework-free `CallHealth`.
pub fn map_call_health(health: &calling::CallHealth) -> CallHealth {
    CallHealth {
        level: map_network_level(health.level),
        round_trip_ms: health.sample.round_trip_ms.max(0.0).round() as u32,
        packet_loss_tenths_percent: (health.sample.loss_percent.clamp(0.0, 100.0) * 10.0).round()
            as u16,
        jitter_ms: health.sample.jitter_ms.max(0.0).round() as u32,
        cpu_limited: health.cpu_limited,
        limitation: map_health_limitation(health.sample.limitation),
    }
}

/// Resolve the `SharePicker` from an optional `WAYLAND_DISPLAY` environment value.
pub fn share_picker_for_wayland(wayland_display: Option<&str>) -> SharePicker {
    map_share_picker(calling::screen::share_picker_for(wayland_display))
}

/// Map `calling::SharePicker` into framework-free `SharePicker`.
pub fn map_share_picker(picker: calling::SharePicker) -> SharePicker {
    match picker {
        calling::SharePicker::List => SharePicker::List,
        calling::SharePicker::Portal => SharePicker::Portal,
    }
}

/// Map framework-free `ShareKind` into `calling::ShareKind`.
pub fn to_calling_share_kind(kind: ShareKind) -> calling::ShareKind {
    match kind {
        ShareKind::Screen => calling::ShareKind::Screen,
        ShareKind::Window => calling::ShareKind::Window,
    }
}

/// Map `calling::ShareKind` into framework-free `ShareKind`.
pub fn map_share_kind(kind: calling::ShareKind) -> ShareKind {
    match kind {
        calling::ShareKind::Screen => ShareKind::Screen,
        calling::ShareKind::Window => ShareKind::Window,
    }
}

/// Map `calling::ShareSource` into framework-free `ShareSource`.
pub fn map_share_source(source: calling::ShareSource) -> ShareSource {
    ShareSource {
        id: source.id,
        kind: map_share_kind(source.kind),
        title: source.title,
    }
}

/// Map framework-free `ShareSource` into `calling::ShareSource`.
pub fn to_calling_share_source(source: &ShareSource) -> calling::ShareSource {
    calling::ShareSource {
        id: source.id,
        kind: to_calling_share_kind(source.kind),
        title: source.title.clone(),
    }
}

/// Map `calling::CallUpdate` into zero or more framework-free `CallEvent`s.
pub fn map_call_update(update: calling::CallUpdate) -> Vec<CallEvent> {
    match update {
        calling::CallUpdate::Progress(calling::Progress::Calling) => {
            vec![CallEvent::Progress(CallProgress::Calling)]
        }
        calling::CallUpdate::Progress(calling::Progress::Ringing) => {
            vec![CallEvent::Progress(CallProgress::Ringing)]
        }
        calling::CallUpdate::State(state) => {
            let mut out = Vec::new();
            if let calling::CallState::Ended {
                reason: calling::EndReason::Failed(ref msg),
            } = state
            {
                out.push(CallEvent::Failed(msg.clone()));
            }
            if let Some(mapped) = map_call_state(state) {
                out.push(CallEvent::State(mapped));
            }
            out
        }
        calling::CallUpdate::Muted(muted) => vec![CallEvent::Muted(muted)],
        calling::CallUpdate::Devices(lists) => vec![CallEvent::Devices(map_device_lists(lists))],
        calling::CallUpdate::Selected { input, output } => {
            vec![CallEvent::SelectedAudioDevices {
                input: map_device_choice(input),
                output: map_device_choice(output),
            }]
        }
        calling::CallUpdate::Health(health) => vec![CallEvent::Health(map_call_health(&health))],
        calling::CallUpdate::Camera(active) => vec![
            CallEvent::Camera(active),
            CallEvent::Renegotiating {
                kind: CallRenegotiationKind::Camera,
                active,
            },
        ],
        calling::CallUpdate::Cameras(devices) => {
            vec![CallEvent::Cameras(
                devices.into_iter().map(map_camera_device).collect(),
            )]
        }
        calling::CallUpdate::VideoStopped(key) => {
            vec![CallEvent::VideoStopped(map_video_key(key))]
        }
        calling::CallUpdate::SharePicker(picker) => {
            vec![CallEvent::SharePicker(map_share_picker(picker))]
        }
        calling::CallUpdate::ShareSources(sources) => {
            vec![CallEvent::ShareSources(
                sources.into_iter().map(map_share_source).collect(),
            )]
        }
        calling::CallUpdate::ScreenShare(peer) => vec![
            CallEvent::ScreenShare(peer.clone()),
            CallEvent::Renegotiating {
                kind: CallRenegotiationKind::ScreenShare,
                active: peer.is_some(),
            },
        ],
        calling::CallUpdate::LocalShare(source) => {
            let label = source.map(|s| map_share_source(s).title);
            vec![
                CallEvent::LocalShare(label.clone()),
                CallEvent::Renegotiating {
                    kind: CallRenegotiationKind::ScreenShare,
                    active: label.is_some(),
                },
            ]
        }
        calling::CallUpdate::Roster(entries) => {
            let tiles = entries
                .iter()
                .map(|entry| CallTile {
                    participant: Participant {
                        id: entry.mri.clone(),
                        display_name: entry.display_name.clone(),
                        email: None,
                    },
                })
                .collect();
            let shared_screen =
                entries
                    .iter()
                    .find(|entry| entry.sharing)
                    .map(|entry| CallScreenShare {
                        participant: Participant {
                            id: entry.mri.clone(),
                            display_name: entry.display_name.clone(),
                            email: None,
                        },
                    });
            vec![CallEvent::Media(CallMediaSurface {
                tiles,
                shared_screen,
            })]
        }
        calling::CallUpdate::Notice(notice) => vec![CallEvent::Notice(notice)],
        _ => Vec::new(),
    }
}

/// Map an in-call `xbabel_core::CallCommand` into `calling::CallCommand`.
pub fn to_calling_command(command: &CallCommand) -> Option<calling::CallCommand> {
    match command {
        CallCommand::SetMuted(true) => Some(calling::CallCommand::Mute(calling::MuteCommand::Mute)),
        CallCommand::SetMuted(false) => {
            Some(calling::CallCommand::Mute(calling::MuteCommand::Unmute))
        }
        CallCommand::ToggleMute => Some(calling::CallCommand::Mute(calling::MuteCommand::Toggle)),
        CallCommand::SetMicSettings(settings) => Some(calling::CallCommand::SetMicSettings(
            to_calling_mic_settings(*settings),
        )),
        CallCommand::SelectInput(choice) => Some(calling::CallCommand::SelectInput(
            to_calling_device_choice(choice),
        )),
        CallCommand::SelectOutput(choice) => Some(calling::CallCommand::SelectOutput(
            to_calling_device_choice(choice),
        )),
        CallCommand::RefreshDevices => Some(calling::CallCommand::RefreshDevices),
        CallCommand::SetCamera(on) => Some(calling::CallCommand::SetCamera(*on)),
        CallCommand::SelectCamera(choice) => Some(calling::CallCommand::SelectCamera(
            to_calling_device_choice(choice),
        )),
        CallCommand::StartPortalShare(kind) => Some(calling::CallCommand::StartPortalShare(
            to_calling_share_kind(*kind),
        )),
        CallCommand::StartShare(source) => Some(calling::CallCommand::StartShare(
            to_calling_share_source(source),
        )),
        CallCommand::StopShare => Some(calling::CallCommand::StopShare),
        CallCommand::SetShareSound(enabled) => {
            if cfg!(target_os = "linux") && *enabled {
                None
            } else {
                Some(calling::CallCommand::SetShareSound(*enabled))
            }
        }
        CallCommand::Hangup => Some(calling::CallCommand::Hangup),
        CallCommand::EndMeeting => Some(calling::CallCommand::EndMeeting),
        CallCommand::Dial { .. }
        | CallCommand::Answer { .. }
        | CallCommand::Decline { .. }
        | CallCommand::ListCameras
        | CallCommand::RefreshShareSources => None,
    }
}

/// Thin async port over `calling::CallEngine` so live and headless tests share one bridge loop.
pub trait OrgCallEnginePort: Send + Sync + 'static {
    fn start_call(&self, spec: calling::CallSpec, start_camera: bool) -> calling::CallHandle;
    fn accept_ring(
        &self,
        ring_id: u64,
        mode: calling::AcceptMode,
    ) -> Pin<Box<dyn Future<Output = Option<calling::CallHandle>> + Send + '_>>;
    fn decline_ring(&self, ring_id: u64);
    fn stop(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
    fn list_cameras(
        &self,
    ) -> Pin<Box<dyn Future<Output = Vec<calling::CameraDevice>> + Send + '_>> {
        Box::pin(async { Vec::new() })
    }
    fn set_default_camera(&self, _camera: calling::DeviceChoice) {}
    fn set_default_mic(&self, _mic: calling::MicSettings) {}
    fn list_audio_devices(
        &self,
    ) -> Pin<Box<dyn Future<Output = calling::DeviceLists> + Send + '_>> {
        Box::pin(async { calling::DeviceLists::default() })
    }
    fn share_picker(&self) -> calling::SharePicker {
        calling::screen::current_share_picker()
    }
    fn list_share_sources(&self) -> Vec<calling::ShareSource> {
        calling::screen::list_share_sources()
    }
}

impl OrgCallEnginePort for calling::CallEngine {
    fn start_call(&self, spec: calling::CallSpec, start_camera: bool) -> calling::CallHandle {
        if start_camera {
            self.start_video_call(spec)
        } else {
            self.start_call(spec)
        }
    }

    fn accept_ring(
        &self,
        ring_id: u64,
        mode: calling::AcceptMode,
    ) -> Pin<Box<dyn Future<Output = Option<calling::CallHandle>> + Send + '_>> {
        Box::pin(async move { calling::CallEngine::accept_ring(self, ring_id, mode).await })
    }

    fn decline_ring(&self, ring_id: u64) {
        calling::CallEngine::decline_ring(self, ring_id);
    }

    fn stop(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            calling::CallEngine::stop(self).await;
        })
    }

    fn list_cameras(
        &self,
    ) -> Pin<Box<dyn Future<Output = Vec<calling::CameraDevice>> + Send + '_>> {
        Box::pin(async move {
            tokio::task::spawn_blocking(calling::camera::list_cameras)
                .await
                .unwrap_or_default()
        })
    }

    fn set_default_camera(&self, camera: calling::DeviceChoice) {
        calling::CallEngine::set_default_camera(self, camera);
    }

    fn set_default_mic(&self, mic: calling::MicSettings) {
        calling::CallEngine::set_default_mic(self, mic);
    }

    fn list_audio_devices(
        &self,
    ) -> Pin<Box<dyn Future<Output = calling::DeviceLists> + Send + '_>> {
        Box::pin(async move {
            tokio::task::spawn_blocking(|| {
                let factory = calling::devices::shared_factory();
                calling::devices::list_devices(&factory)
            })
            .await
            .unwrap_or_default()
        })
    }
}

/// Spawn the async bridge pumping `EngineEvent` + active `CallUpdate` into `CallEvent`s
/// and dispatching incoming `CallCommand`s to `engine`.
pub fn spawn_org_call_bridge<E: OrgCallEnginePort>(
    engine: E,
    mut engine_events: mpsc::UnboundedReceiver<calling::EngineEvent>,
    event_tx: mpsc::UnboundedSender<CallEvent>,
) -> mpsc::UnboundedSender<CallCommand> {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<CallCommand>();
    tokio::spawn(async move {
        let mut active_call: Option<calling::CallHandle> = None;
        loop {
            tokio::select! {
                Some(engine_ev) = engine_events.recv() => {
                    let _ = event_tx.send(map_engine_event(engine_ev));
                }
                Some(update) = async {
                    match active_call.as_mut() {
                        Some(handle) => handle.updates.recv().await,
                        None => std::future::pending().await,
                    }
                } => {
                    if matches!(update, calling::CallUpdate::VideoReady)
                        && let Some(handle) = active_call.as_ref()
                    {
                        let frames: Vec<(VideoKey, VideoPicture)> = handle
                            .video
                            .drain()
                            .into_iter()
                            .map(|(key, pic)| (map_video_key(key), map_video_picture(&pic)))
                            .collect();
                        if !frames.is_empty() {
                            let _ = event_tx.send(CallEvent::VideoReady(frames));
                        }
                        continue;
                    }
                    for mapped in map_call_update(update) {
                        let ended = matches!(mapped, CallEvent::State(CallState::Ended));
                        let _ = event_tx.send(mapped);
                        if ended {
                            active_call = None;
                        }
                    }
                }
                cmd = cmd_rx.recv() => {
                    let Some(cmd) = cmd else {
                        engine.stop().await;
                        break;
                    };
                    match cmd {
                        CallCommand::Dial { target, media } => {
                            if active_call.is_some() {
                                let _ = event_tx.send(CallEvent::Failed(
                                    xbabel_core::call_messages::ALREADY_ACTIVE.into(),
                                ));
                                continue;
                            }
                            match to_calling_spec(&target) {
                                Ok(spec) => {
                                    let start_camera = matches!(media, CallStartMedia::Video);
                                    active_call = Some(engine.start_call(spec, start_camera));
                                }
                                Err(err) => {
                                    let _ = event_tx.send(CallEvent::Failed(err.message));
                                }
                            }
                        }
                        CallCommand::Answer { ring_id, media } => {
                            if let Some(existing) = active_call.take() {
                                let _ = existing.commands.send(calling::CallCommand::Hangup);
                            }
                            match engine.accept_ring(ring_id, to_accept_mode(media)).await {
                                Some(handle) => active_call = Some(handle),
                                None => {
                                    let _ = event_tx.send(CallEvent::Failed(
                                        xbabel_core::call_messages::RING_INACTIVE.into(),
                                    ));
                                }
                            }
                        }
                        CallCommand::Decline { ring_id } => {
                            engine.decline_ring(ring_id);
                        }
                        CallCommand::ListCameras => {
                            let cameras = engine
                                .list_cameras()
                                .await
                                .into_iter()
                                .map(map_camera_device)
                                .collect();
                            let _ = event_tx.send(CallEvent::Cameras(cameras));
                        }
                        CallCommand::SelectCamera(ref choice) => {
                            let calling_choice = to_calling_device_choice(choice);
                            engine.set_default_camera(calling_choice.clone());
                            if let Some(handle) = active_call.as_ref() {
                                let _ = handle
                                    .commands
                                    .send(calling::CallCommand::SelectCamera(calling_choice));
                            }
                        }
                        CallCommand::SetMicSettings(settings) => {
                            let calling_mic = to_calling_mic_settings(settings);
                            engine.set_default_mic(calling_mic);
                            let _ = event_tx.send(CallEvent::MicSettings(settings));
                            if let Some(handle) = active_call.as_ref() {
                                let _ = handle
                                    .commands
                                    .send(calling::CallCommand::SetMicSettings(calling_mic));
                            }
                        }
                        CallCommand::RefreshDevices => {
                            if let Some(handle) = active_call.as_ref() {
                                let _ = handle.commands.send(calling::CallCommand::RefreshDevices);
                            } else {
                                let lists = engine.list_audio_devices().await;
                                let _ = event_tx.send(CallEvent::Devices(map_device_lists(lists)));
                            }
                        }
                        CallCommand::RefreshShareSources => {
                            let picker = engine.share_picker();
                            let _ = event_tx.send(CallEvent::SharePicker(map_share_picker(picker)));
                            let sources = match picker {
                                calling::SharePicker::Portal => Vec::new(),
                                calling::SharePicker::List => engine
                                    .list_share_sources()
                                    .into_iter()
                                    .map(map_share_source)
                                    .collect(),
                            };
                            let _ = event_tx.send(CallEvent::ShareSources(sources));
                        }
                        CallCommand::SetShareSound(true) if cfg!(target_os = "linux") => {
                            let _ = event_tx.send(CallEvent::Notice(
                                "Computer-Audio-Freigabe ist unter Linux in V1 deaktiviert".into(),
                            ));
                        }
                        other => {
                            if let Some(calling_cmd) = to_calling_command(&other)
                                && let Some(handle) = active_call.as_ref()
                            {
                                let _ = handle.commands.send(calling_cmd);
                            }
                        }
                    }
                }
            }
        }
    });
    cmd_tx
}

/// Start a live `calling::CallEngine` from Org `Session` + `poll_session` and attach the bridge.
pub async fn start_live_org_call_bridge(
    session: session::Session,
    poll_session: session::Session,
    event_tx: mpsc::UnboundedSender<CallEvent>,
) -> Result<mpsc::UnboundedSender<CallCommand>, ProviderError> {
    let (engine, engine_events) =
        calling::CallEngine::start(session, poll_session, calling::EngineConfig::default())
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(spawn_org_call_bridge(engine, engine_events, event_tx))
}

/// Live `CallProvider` forwarding `CallCommand`s to the Tokio `CallEngine` bridge and draining `CallEvent`s.
pub struct TeamsOrgLiveCallProvider {
    account_id: AccountId,
    commands: mpsc::UnboundedSender<CallCommand>,
    events: mpsc::UnboundedReceiver<CallEvent>,
    state: Option<CallState>,
    active_ring_id: Option<u64>,
    muted: bool,
    camera: bool,
    media: Option<CallMediaSurface>,
}

impl TeamsOrgLiveCallProvider {
    pub fn new(
        account_id: AccountId,
        commands: mpsc::UnboundedSender<CallCommand>,
        events: mpsc::UnboundedReceiver<CallEvent>,
    ) -> Self {
        Self {
            account_id,
            commands,
            events,
            state: None,
            active_ring_id: None,
            muted: false,
            camera: false,
            media: None,
        }
    }

    fn send_command(&self, command: CallCommand) -> Result<(), ProviderError> {
        self.commands
            .send(command)
            .map_err(|_| ProviderError::new("calling bridge geschlossen"))
    }

    fn apply_event(&mut self, event: &CallEvent) {
        match event {
            CallEvent::State(state) => {
                self.state = Some(*state);
                if *state == CallState::Ended {
                    self.camera = false;
                    self.muted = false;
                    self.media = None;
                }
            }
            CallEvent::IncomingRing(offer) => {
                self.active_ring_id = Some(offer.ring_id);
                self.state = Some(CallState::RingingIncoming);
            }
            CallEvent::RingEnded { ring_id, .. } => {
                if self.active_ring_id == Some(*ring_id) {
                    self.active_ring_id = None;
                    if self.state == Some(CallState::RingingIncoming) {
                        self.state = Some(CallState::Ended);
                    }
                }
            }
            CallEvent::Muted(muted) => self.muted = *muted,
            CallEvent::Camera(camera) => self.camera = *camera,
            CallEvent::Media(surface) => self.media = Some(surface.clone()),
            CallEvent::Progress(_)
            | CallEvent::MicSettings(_)
            | CallEvent::Devices(_)
            | CallEvent::SelectedAudioDevices { .. }
            | CallEvent::Health(_)
            | CallEvent::Cameras(_)
            | CallEvent::SharePicker(_)
            | CallEvent::ShareSources(_)
            | CallEvent::LocalShare(_)
            | CallEvent::ScreenShare(_)
            | CallEvent::VideoReady(_)
            | CallEvent::VideoStopped(_)
            | CallEvent::Renegotiating { .. }
            | CallEvent::Notice(_)
            | CallEvent::Failed(_) => {}
        }
    }
}

impl CallProvider for TeamsOrgLiveCallProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.place_call_with_media(conversation_id, CallStartMedia::Audio)
    }

    fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        if matches!(
            self.state,
            Some(CallState::Connected | CallState::Dialing | CallState::RingingIncoming)
        ) {
            return Err(ProviderError::new(
                xbabel_core::call_messages::ALREADY_ACTIVE,
            ));
        }
        self.send_command(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: conversation_id.to_owned(),
                callees: Vec::new(),
            },
            media,
        })?;
        self.state = Some(CallState::Dialing);
        self.muted = false;
        self.camera = matches!(media, CallStartMedia::Video);
        Ok(())
    }

    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        if matches!(
            self.state,
            Some(CallState::Connected | CallState::Dialing | CallState::RingingIncoming)
        ) {
            return Err(ProviderError::new(
                xbabel_core::call_messages::ALREADY_ACTIVE,
            ));
        }
        self.send_command(CallCommand::Dial {
            target: CallTarget::Meeting {
                url: meeting_url.to_owned(),
                conversation_id: None,
                tenant_id: None,
                organizer_id: None,
                meeting_data_json: None,
            },
            media: CallStartMedia::Audio,
        })?;
        self.state = Some(CallState::Dialing);
        self.muted = false;
        self.camera = false;
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.answer_with_media(CallStartMedia::Audio)
    }

    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        let ring_id = self
            .active_ring_id
            .take()
            .ok_or_else(|| ProviderError::new(xbabel_core::call_messages::NO_INCOMING_TO_ANSWER))?;
        self.send_command(CallCommand::Answer { ring_id, media })?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        self.camera = matches!(media, CallStartMedia::Video);
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        let ring_id = self.active_ring_id.take().ok_or_else(|| {
            ProviderError::new(xbabel_core::call_messages::NO_INCOMING_TO_DECLINE)
        })?;
        self.send_command(CallCommand::Decline { ring_id })?;
        if self.state == Some(CallState::RingingIncoming) {
            self.state = Some(CallState::Ended);
        }
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.send_command(CallCommand::Hangup)?;
        self.state = Some(CallState::Ended);
        self.muted = false;
        self.camera = false;
        self.media = None;
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.send_command(CallCommand::SetMuted(muted))?;
        self.muted = muted;
        Ok(())
    }

    fn call_media(&self) -> Option<CallMediaSurface> {
        if self.state == Some(CallState::Connected) {
            self.media.clone()
        } else {
            None
        }
    }

    fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
        match &command {
            CallCommand::Dial { media, .. } => {
                if matches!(
                    self.state,
                    Some(CallState::Connected | CallState::Dialing | CallState::RingingIncoming)
                ) {
                    return Err(ProviderError::new(
                        xbabel_core::call_messages::ALREADY_ACTIVE,
                    ));
                }
                self.send_command(command.clone())?;
                self.state = Some(CallState::Dialing);
                self.muted = false;
                self.camera = matches!(media, CallStartMedia::Video);
                Ok(())
            }
            CallCommand::Answer { media, .. } => {
                self.active_ring_id = None;
                self.send_command(command.clone())?;
                self.state = Some(CallState::Connected);
                self.muted = false;
                self.camera = matches!(media, CallStartMedia::Video);
                Ok(())
            }
            CallCommand::Decline { ring_id } => {
                if self.active_ring_id == Some(*ring_id) {
                    self.active_ring_id = None;
                }
                self.send_command(command)?;
                Ok(())
            }
            CallCommand::SetMuted(muted) => self.set_muted(*muted),
            CallCommand::ToggleMute => self.set_muted(!self.muted),
            CallCommand::SetCamera(camera) => {
                self.send_command(command.clone())?;
                self.camera = *camera;
                Ok(())
            }
            CallCommand::SetShareSound(true) if cfg!(target_os = "linux") => Err(
                ProviderError::new("Computer-Audio-Freigabe ist unter Linux in V1 deaktiviert"),
            ),
            CallCommand::SetShareSound(_) => self.send_command(command),
            CallCommand::SetMicSettings(_)
            | CallCommand::SelectInput(_)
            | CallCommand::SelectOutput(_)
            | CallCommand::RefreshDevices
            | CallCommand::ListCameras
            | CallCommand::SelectCamera(_)
            | CallCommand::RefreshShareSources
            | CallCommand::StartPortalShare(_)
            | CallCommand::StartShare(_)
            | CallCommand::StopShare => self.send_command(command),
            CallCommand::Hangup | CallCommand::EndMeeting => self.hangup(),
        }
    }

    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        let mut drained = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            self.apply_event(&event);
            drained.push(event);
        }
        drained
    }

    fn is_muted(&self) -> bool {
        self.muted
    }

    fn active_camera(&self) -> bool {
        self.camera
    }
}

/// Org CallProvider backed by a calling transport (fake in tests).
#[derive(Debug)]
pub struct TeamsOrgLibraryCall<T> {
    account_id: AccountId,
    transport: T,
    state: Option<CallState>,
    muted: bool,
    camera: bool,
    cameras_fixture: Vec<CameraDevice>,
    selected_camera: DeviceChoice,
    devices_fixture: DeviceLists,
    selected_input: DeviceChoice,
    selected_output: DeviceChoice,
    share_picker_override: Option<SharePicker>,
    share_sources_fixture: Vec<ShareSource>,
    local_share: Option<String>,
    media_fixture: Option<CallMediaSurface>,
    events: Vec<CallEvent>,
}

impl<T> TeamsOrgLibraryCall<T> {
    /// Connected Org CallProvider with no active Call.
    pub fn connected(account_id: AccountId, transport: T) -> Self {
        Self {
            account_id,
            transport,
            state: None,
            muted: false,
            camera: false,
            cameras_fixture: Vec::new(),
            selected_camera: DeviceChoice::SystemDefault,
            devices_fixture: DeviceLists::default(),
            selected_input: DeviceChoice::SystemDefault,
            selected_output: DeviceChoice::SystemDefault,
            share_picker_override: None,
            share_sources_fixture: Vec::new(),
            local_share: None,
            media_fixture: None,
            events: Vec::new(),
        }
    }

    /// Fixture camera devices for headless Hub Call picker tests.
    pub fn with_cameras_fixture(mut self, cameras: Vec<CameraDevice>) -> Self {
        self.cameras_fixture = cameras;
        self
    }

    /// Fixture audio input/output devices for headless Hub Call audio popover tests.
    pub fn with_devices_fixture(mut self, devices: DeviceLists) -> Self {
        self.devices_fixture = devices;
        self
    }

    /// Override `SharePicker` (`Portal` vs `List`) for headless Wayland/X11 tests.
    pub fn with_share_picker(mut self, picker: SharePicker) -> Self {
        self.share_picker_override = Some(picker);
        self
    }

    /// Fixture screen/window share sources for headless X11 picker tests.
    pub fn with_share_sources_fixture(mut self, sources: Vec<ShareSource>) -> Self {
        self.share_sources_fixture = sources;
        self
    }

    /// Fixture tiles and shared screen for headless Hub Call surface tests.
    pub fn with_media_fixture(
        mut self,
        tiles: Vec<CallTile>,
        shared_screen: Option<CallScreenShare>,
    ) -> Self {
        self.media_fixture = Some(CallMediaSurface {
            tiles,
            shared_screen,
        });
        self
    }

    /// Local microphone mute flag observed by the Hub Call surface.
    pub fn muted(&self) -> bool {
        self.muted
    }

    /// Signal an inbound Call so the Hub Call surface can answer or reject.
    pub fn ring_incoming(&mut self) {
        self.state = Some(CallState::RingingIncoming);
    }

    fn refuse_if_busy(&self) -> Result<(), ProviderError> {
        if matches!(
            self.state,
            Some(CallState::Connected | CallState::Dialing | CallState::RingingIncoming)
        ) {
            return Err(ProviderError::new(
                xbabel_core::call_messages::ALREADY_ACTIVE,
            ));
        }
        Ok(())
    }
}

impl<T: OrgCallTransport> CallProvider for TeamsOrgLibraryCall<T> {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.refuse_if_busy()?;
        self.transport.place(conversation_id)?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        Ok(())
    }

    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        self.refuse_if_busy()?;
        self.transport.join_meeting(meeting_url)?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.transport.answer()?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.transport.reject()?;
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.transport.hangup()?;
        self.state = Some(CallState::Ended);
        self.muted = false;
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.transport.set_muted(muted)?;
        self.muted = muted;
        Ok(())
    }

    fn call_media(&self) -> Option<CallMediaSurface> {
        if self.state == Some(CallState::Connected) {
            self.media_fixture.clone()
        } else {
            None
        }
    }

    fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        self.refuse_if_busy()?;
        self.transport.place(conversation_id)?;
        let camera = matches!(media, CallStartMedia::Video);
        self.state = Some(CallState::Connected);
        self.muted = false;
        self.camera = camera;
        self.events.push(CallEvent::Progress(CallProgress::Calling));
        self.events.push(CallEvent::Progress(CallProgress::Ringing));
        self.events.push(CallEvent::Camera(camera));
        self.events.push(CallEvent::Muted(false));
        self.events.push(CallEvent::State(CallState::Connected));
        Ok(())
    }

    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        self.transport.answer()?;
        let camera = matches!(media, CallStartMedia::Video);
        self.state = Some(CallState::Connected);
        self.muted = false;
        self.camera = camera;
        self.events.push(CallEvent::Camera(camera));
        self.events.push(CallEvent::Muted(false));
        self.events.push(CallEvent::State(CallState::Connected));
        Ok(())
    }

    fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
        match command {
            CallCommand::Dial { target, media } => match &target {
                CallTarget::People {
                    conversation_id, ..
                } => self.place_call_with_media(conversation_id, media),
                CallTarget::Meeting { url, .. } => {
                    self.refuse_if_busy()?;
                    self.transport.join_meeting(url)?;
                    let camera = matches!(media, CallStartMedia::Video);
                    self.state = Some(CallState::Connected);
                    self.muted = false;
                    self.camera = camera;
                    self.events.push(CallEvent::Progress(CallProgress::Calling));
                    self.events.push(CallEvent::Camera(camera));
                    self.events.push(CallEvent::State(CallState::Connected));
                    Ok(())
                }
            },
            CallCommand::Answer { media, .. } => self.answer_with_media(media),
            CallCommand::Decline { .. } => self.reject(),
            CallCommand::SetMuted(muted) => self.set_muted(muted),
            CallCommand::ToggleMute => self.set_muted(!self.muted),
            CallCommand::SetMicSettings(settings) => {
                self.transport.set_mic_settings(&settings)?;
                self.events.push(CallEvent::MicSettings(settings));
                Ok(())
            }
            CallCommand::SelectInput(choice) => {
                self.transport.select_input(&choice)?;
                self.selected_input = choice;
                self.events.push(CallEvent::SelectedAudioDevices {
                    input: self.selected_input.clone(),
                    output: self.selected_output.clone(),
                });
                Ok(())
            }
            CallCommand::SelectOutput(choice) => {
                self.transport.select_output(&choice)?;
                self.selected_output = choice;
                self.events.push(CallEvent::SelectedAudioDevices {
                    input: self.selected_input.clone(),
                    output: self.selected_output.clone(),
                });
                Ok(())
            }
            CallCommand::RefreshDevices => {
                let mut devices = self.transport.refresh_devices()?;
                if devices.inputs.is_empty() && devices.outputs.is_empty() {
                    devices = self.devices_fixture.clone();
                }
                self.events.push(CallEvent::Devices(devices));
                Ok(())
            }
            CallCommand::SetCamera(camera) => {
                self.transport.set_camera(camera)?;
                self.camera = camera;
                self.events.push(CallEvent::Camera(camera));
                Ok(())
            }
            CallCommand::ListCameras => {
                let mut cameras = self.transport.list_cameras()?;
                if cameras.is_empty() {
                    cameras = self.cameras_fixture.clone();
                }
                self.events.push(CallEvent::Cameras(cameras));
                Ok(())
            }
            CallCommand::SelectCamera(choice) => {
                self.transport.select_camera(&choice)?;
                self.selected_camera = choice;
                Ok(())
            }
            CallCommand::SetShareSound(true) if cfg!(target_os = "linux") => Err(
                ProviderError::new("Computer-Audio-Freigabe ist unter Linux in V1 deaktiviert"),
            ),
            CallCommand::SetShareSound(enabled) => self.transport.set_share_sound(enabled),
            CallCommand::RefreshShareSources => {
                let picker = self
                    .share_picker_override
                    .unwrap_or_else(|| self.transport.share_picker());
                self.events.push(CallEvent::SharePicker(picker));
                let sources = match picker {
                    SharePicker::Portal => Vec::new(),
                    SharePicker::List => {
                        let mut listed = self.transport.list_share_sources()?;
                        if listed.is_empty() {
                            listed = self.share_sources_fixture.clone();
                        }
                        listed
                    }
                };
                self.events.push(CallEvent::ShareSources(sources));
                Ok(())
            }
            CallCommand::StartPortalShare(kind) => {
                self.transport.start_portal_share(kind)?;
                let label = match kind {
                    ShareKind::Screen => "Entire screen".to_owned(),
                    ShareKind::Window => "Window".to_owned(),
                };
                self.local_share = Some(label.clone());
                self.events.push(CallEvent::LocalShare(Some(label)));
                self.events.push(CallEvent::Renegotiating {
                    kind: CallRenegotiationKind::ScreenShare,
                    active: true,
                });
                Ok(())
            }
            CallCommand::StartShare(source) => {
                self.transport.start_share(&source)?;
                let label = source.title.clone();
                self.local_share = Some(label.clone());
                self.events.push(CallEvent::LocalShare(Some(label)));
                self.events.push(CallEvent::Renegotiating {
                    kind: CallRenegotiationKind::ScreenShare,
                    active: true,
                });
                Ok(())
            }
            CallCommand::StopShare => {
                self.transport.stop_share()?;
                self.local_share = None;
                self.events.push(CallEvent::LocalShare(None));
                self.events
                    .push(CallEvent::VideoStopped(VideoKey::LocalScreen));
                self.events.push(CallEvent::Renegotiating {
                    kind: CallRenegotiationKind::ScreenShare,
                    active: false,
                });
                Ok(())
            }
            CallCommand::Hangup | CallCommand::EndMeeting => self.hangup(),
        }
    }

    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        std::mem::take(&mut self.events)
    }

    fn is_muted(&self) -> bool {
        self.muted
    }

    fn active_camera(&self) -> bool {
        self.camera
    }
}
