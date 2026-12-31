//! Org Call from Conversation via the library CallProvider (fake calling transport in tests).
use std::cell::RefCell;
use std::rc::Rc;
use tokio::sync::mpsc;
use xbabel_core::{
    AccountId, AudioDevice, CallAudioSample, CallCommand, CallEndKind, CallEvent, CallHealth,
    CallHealthLimitation, CallHoldState, CallMediaSurface, CallProgress, CallProvider,
    CallRenegotiationKind, CallScreenShare, CallStartMedia, CallState, CallTarget, CallTile,
    CameraDevice, DeviceChoice, DeviceLists, IncomingCallOffer, MeetingTimer, MicSettings,
    NetworkLevel, NoiseSuppression, Participant, ParticipantTile, ProviderError, ShareKind,
    SharePicker, ShareSource, VideoKey, VideoPicture,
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
    /// The room has its own microphone and speaker, or not.
    fn set_room_sound(&mut self, _room: bool) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("set_room_sound"))
    }

    fn set_speaker_volume(&mut self, _percent: u8) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("set_speaker_volume"))
    }
    fn set_tile_widths(&mut self, _tiles: &[ParticipantTile]) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("set_tile_widths"))
    }
    /// See `CallCommand::KeepHeldCall`.
    fn keep_held_call(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("keep_held_call"))
    }
    fn take_back_held_call(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("take_back_held_call"))
    }
    fn merge_held_call(
        &mut self,
        _held: &Participant,
        _live: Option<&Participant>,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("merge_held_call"))
    }
    /// Start the **MeetingTimer** for `duration_ms`, or cancel it.
    fn run_meeting_timer(&mut self, _duration_ms: Option<u64>) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("run_meeting_timer"))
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
    /// Let one **Participant** (`Some(id)`) or everyone (`None`) in from the lobby.
    fn admit(&mut self, _participant_id: Option<&str>) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("admit"))
    }
    /// Put the connected 1:1 **Call** on **Hold** (`true`) or resume it (`false`).
    fn hold(&mut self, _on: bool) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("hold"))
    }
    /// Give **RecordingConsent** for the Teams cloud recording of the live meeting.
    fn consent_to_recording(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("consent_to_recording"))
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

/// Format a directory user id or MRI into a canonical Teams `8:orgid:<id>` MRI.
pub fn org_callee_mri(id_or_mri: &str) -> String {
    chatsvc::members::user_mri(id_or_mri)
}

/// Map `calling::AcceptMode` from framework-free `CallStartMedia`.
pub fn to_accept_mode(media: CallStartMedia) -> calling::AcceptMode {
    match media {
        CallStartMedia::Audio => calling::AcceptMode::Audio,
        CallStartMedia::Video => calling::AcceptMode::Video,
    }
}

mod bridge;
pub(super) mod call_end;
mod calling_command;
mod calling_spec;
mod camera_handover;
mod devices;
mod engine_event;
mod engine_port;
mod fake_transport;
mod meeting_timer;
mod organizer_limits;
mod origins;
pub(super) mod roster_tiles;
mod start_error;
mod tile_wants;
mod two_calls;

pub use bridge::spawn_org_call_bridge;
pub use call_end::map_end_kind;
pub use calling_command::to_calling_command;
pub use calling_spec::to_calling_spec;
pub use camera_handover::{CameraHandover, CheckCamera};
pub use devices::*;
pub use engine_port::{GroupChat, OrgCallEnginePort};
pub use fake_transport::FakeOrgCallTransport;
pub use meeting_timer::may_run_timer;
pub use origins::{OriginAnswer, OriginLookup, look_up_origins};
pub use start_error::org_call_start_error;
pub use tile_wants::tile_wants;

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

pub use engine_event::{hub_call_event, map_call_update, map_engine_event};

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
        own_video: engine_event::own_video(&health.sample),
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

/// Start a live `calling::CallEngine` from Org `Session` + `poll_session` and attach the bridge.
pub async fn start_live_org_call_bridge(
    session: session::Session,
    poll_session: session::Session,
    event_tx: mpsc::UnboundedSender<CallEvent>,
) -> Result<mpsc::UnboundedSender<CallCommand>, ProviderError> {
    let (engine, engine_events) =
        calling::CallEngine::start(session, poll_session, calling::EngineConfig::default())
            .await
            .map_err(org_call_start_error)?;
    Ok(spawn_org_call_bridge(
        engine,
        engine_events,
        event_tx,
        CameraHandover::of_this_computer(),
    ))
}

/// Live `CallProvider` forwarding `CallCommand`s to the Tokio `CallEngine` bridge and draining `CallEvent`s.
pub struct TeamsOrgLiveCallProvider {
    account_id: AccountId,
    /// A Teams Personal **Account** addresses its callees in its own way.
    personal: bool,
    commands: mpsc::UnboundedSender<CallCommand>,
    events: mpsc::UnboundedReceiver<CallEvent>,
    state: Option<CallState>,
    active_ring_id: Option<u64>,
    muted: bool,
    camera: bool,
    media: Option<CallMediaSurface>,
    /// How often the live **Call** changed without the bridge saying so yet.
    moves: u32,
}

impl TeamsOrgLiveCallProvider {
    /// Whether `event` is still about the **Call** that was live before the last change.
    fn is_of_the_other_call(&mut self, event: &CallEvent) -> bool {
        if *event == CallEvent::HeldCallMoved {
            self.moves = self.moves.saturating_sub(1);
            return true;
        }
        self.moves > 0
            && !matches!(
                event,
                CallEvent::IncomingRing(_)
                    | CallEvent::RingEnded { .. }
                    | CallEvent::Devices(_)
                    | CallEvent::Cameras(_)
                    | CallEvent::HeldCallEnded
            )
    }

    /// The **Call** is over here, whatever the engine still has to do.
    fn end_locally(&mut self) {
        self.state = Some(CallState::Ended);
        self.muted = false;
        self.camera = false;
        self.media = None;
    }

    pub fn new(
        account_id: AccountId,
        commands: mpsc::UnboundedSender<CallCommand>,
        events: mpsc::UnboundedReceiver<CallEvent>,
    ) -> Self {
        Self {
            account_id,
            personal: false,
            commands,
            events,
            state: None,
            active_ring_id: None,
            muted: false,
            camera: false,
            media: None,
            moves: 0,
        }
    }

    /// The **Provider** of a Teams Personal **Account**, over the same engine bridge.
    pub fn new_personal(
        account_id: AccountId,
        commands: mpsc::UnboundedSender<CallCommand>,
        events: mpsc::UnboundedReceiver<CallEvent>,
    ) -> Self {
        Self {
            personal: true,
            ..Self::new(account_id, commands, events)
        }
    }

    fn send_command(&self, mut command: CallCommand) -> Result<(), ProviderError> {
        if self.personal
            && let CallCommand::Dial {
                target: CallTarget::People { callees, .. },
                ..
            } = &mut command
        {
            for callee in callees {
                *callee = crate::personal_call::personal_callee(callee);
            }
        }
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
            // Nothing else changes what this provider reports about its **Call**.
            _ => {}
        }
    }
}

impl CallProvider for TeamsOrgLiveCallProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    /// The engine bridge still listens.
    fn audio_call_ready(&self) -> bool {
        !self.commands.is_closed()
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
                message_id: None,
            },
            media: CallStartMedia::Audio,
        })?;
        self.state = Some(CallState::Dialing);
        self.muted = false;
        self.camera = false;
        Ok(())
    }

    fn join_meeting_with_room_sound(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        self.join_meeting(meeting_url)?;
        self.dispatch_call_command(CallCommand::SetRoomSound(true))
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
        self.end_locally();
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
            CallCommand::SetRoomSound(room) => {
                self.send_command(command.clone())?;
                self.muted |= *room;
                Ok(())
            }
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
            | CallCommand::SetSpeakerVolume(_)
            | CallCommand::SetTileWidths(_)
            | CallCommand::StartMeetingTimer(_)
            | CallCommand::CancelMeetingTimer
            | CallCommand::RefreshDevices
            | CallCommand::ListCameras
            | CallCommand::SelectCamera(_)
            | CallCommand::RefreshShareSources
            | CallCommand::StartPortalShare(_)
            | CallCommand::StartShare(_)
            | CallCommand::StopShare
            | CallCommand::Admit { .. }
            | CallCommand::AdmitAll
            | CallCommand::Hold(_)
            | CallCommand::RecordingConsent => self.send_command(command),
            CallCommand::MergeHeldCall { .. } => self.send_command(command),
            CallCommand::KeepHeldCall => {
                self.send_command(command)?;
                self.moves += 1;
                if self.state == Some(CallState::Connected) {
                    self.state = None;
                }
                self.media = None;
                Ok(())
            }
            CallCommand::TakeBackHeldCall => {
                self.send_command(command)?;
                self.moves += 1;
                self.state = Some(CallState::Connected);
                Ok(())
            }
            CallCommand::Hangup => self.hangup(),
            CallCommand::EndMeeting => {
                self.send_command(command)?;
                self.end_locally();
                Ok(())
            }
        }
    }

    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        let mut drained = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            if self.is_of_the_other_call(&event) {
                continue;
            }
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

    fn join_meeting_with_room_sound(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        self.join_meeting(meeting_url)?;
        self.dispatch_call_command(CallCommand::SetRoomSound(true))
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
            CallCommand::SetRoomSound(room) => {
                self.transport.set_room_sound(room)?;
                self.muted |= room;
                Ok(())
            }
            CallCommand::SetSpeakerVolume(percent) => self.transport.set_speaker_volume(percent),
            CallCommand::SetTileWidths(tiles) => self.transport.set_tile_widths(&tiles),
            CallCommand::StartMeetingTimer(duration_ms) => {
                self.transport.run_meeting_timer(Some(duration_ms))
            }
            CallCommand::CancelMeetingTimer => self.transport.run_meeting_timer(None),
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
            CallCommand::KeepHeldCall => {
                self.transport.keep_held_call()?;
                self.state = None;
                Ok(())
            }
            CallCommand::TakeBackHeldCall => {
                self.transport.take_back_held_call()?;
                self.state = Some(CallState::Connected);
                Ok(())
            }
            CallCommand::MergeHeldCall { held, live } => {
                self.transport.merge_held_call(&held, live.as_ref())
            }
            CallCommand::Hangup | CallCommand::EndMeeting => self.hangup(),
            CallCommand::Admit { participant_id } => self.transport.admit(Some(&participant_id)),
            CallCommand::AdmitAll => self.transport.admit(None),
            CallCommand::Hold(on) => self.transport.hold(on),
            CallCommand::RecordingConsent => self.transport.consent_to_recording(),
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
