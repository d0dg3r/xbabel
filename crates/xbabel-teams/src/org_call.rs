//! Org Call from Conversation via the library CallProvider (fake calling transport in tests).

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use tokio::sync::mpsc;
use xbabel_core::{
    AccountId, CallCommand, CallEndKind, CallEvent, CallMediaSurface, CallProgress, CallProvider,
    CallRenegotiationKind, CallScreenShare, CallStartMedia, CallState, CallTarget, CallTile,
    CameraDevice, DeviceChoice, IncomingCallOffer, Participant, ProviderError, VideoKey,
    VideoPicture,
};

/// Thin calling seam so Hub tests never open a browser or real media.
pub trait OrgCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError>;
    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError>;
    fn answer(&mut self) -> Result<(), ProviderError>;
    fn reject(&mut self) -> Result<(), ProviderError>;
    fn hangup(&mut self) -> Result<(), ProviderError>;
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError>;
    fn set_camera(&mut self, _enabled: bool) -> Result<(), ProviderError> {
        Ok(())
    }
    fn select_camera(&mut self, _choice: &DeviceChoice) -> Result<(), ProviderError> {
        Ok(())
    }
    fn list_cameras(&mut self) -> Result<Vec<CameraDevice>, ProviderError> {
        Ok(Vec::new())
    }
}

/// Placeholder until a live `calling` transport is wired; Hub shows the error (no page bridge).
#[derive(Debug, Default, Clone, Copy)]
pub struct UnconnectedOrgCallTransport;

impl OrgCallTransport for UnconnectedOrgCallTransport {
    fn place(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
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
        self.log
            .borrow_mut()
            .push(format!("join:{meeting_url}"));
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
        self.log
            .borrow_mut()
            .push(format!("select_camera:{label}"));
        Ok(())
    }

    fn list_cameras(&mut self) -> Result<Vec<CameraDevice>, ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("list_cameras".into());
        Ok(Vec::new())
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
                .or_else(|| parsed.as_ref().and_then(|target| target.meeting_data.clone()));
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

/// Map framework-free `DeviceChoice` into `calling::DeviceChoice`.
pub fn to_calling_device_choice(choice: &DeviceChoice) -> calling::DeviceChoice {
    match choice {
        DeviceChoice::SystemDefault => calling::DeviceChoice::SystemDefault,
        DeviceChoice::Device(key) => calling::DeviceChoice::Device(key.clone()),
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
        calling::CallUpdate::ScreenShare(peer) | calling::CallUpdate::LocalShare(peer) => {
            vec![CallEvent::Renegotiating {
                kind: CallRenegotiationKind::ScreenShare,
                active: peer.is_some(),
            }]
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
            let shared_screen = entries.iter().find(|entry| entry.sharing).map(|entry| {
                CallScreenShare {
                    participant: Participant {
                        id: entry.mri.clone(),
                        display_name: entry.display_name.clone(),
                        email: None,
                    },
                }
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
        CallCommand::SetCamera(on) => Some(calling::CallCommand::SetCamera(*on)),
        CallCommand::SelectCamera(choice) => Some(calling::CallCommand::SelectCamera(
            to_calling_device_choice(choice),
        )),
        CallCommand::Hangup => Some(calling::CallCommand::Hangup),
        CallCommand::EndMeeting => Some(calling::CallCommand::EndMeeting),
        CallCommand::Dial { .. }
        | CallCommand::Answer { .. }
        | CallCommand::Decline { .. }
        | CallCommand::ListCameras => None,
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
    fn list_cameras(&self) -> Pin<Box<dyn Future<Output = Vec<calling::CameraDevice>> + Send + '_>> {
        Box::pin(async { Vec::new() })
    }
    fn set_default_camera(&self, _camera: calling::DeviceChoice) {}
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

    fn list_cameras(&self) -> Pin<Box<dyn Future<Output = Vec<calling::CameraDevice>> + Send + '_>> {
        Box::pin(async move {
            tokio::task::spawn_blocking(calling::camera::list_cameras)
                .await
                .unwrap_or_default()
        })
    }

    fn set_default_camera(&self, camera: calling::DeviceChoice) {
        calling::CallEngine::set_default_camera(self, camera);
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
                                    "bereits ein aktiver Call auf diesem Konto".into(),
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
                                        "Eingehender Call ist nicht mehr aktiv".into(),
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
            | CallEvent::Cameras(_)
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
                "bereits ein aktiver Call auf diesem Konto",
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
                "bereits ein aktiver Call auf diesem Konto",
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
            .ok_or_else(|| ProviderError::new("kein eingehender Call zum Annehmen"))?;
        self.send_command(CallCommand::Answer { ring_id, media })?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        self.camera = matches!(media, CallStartMedia::Video);
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        let ring_id = self
            .active_ring_id
            .take()
            .ok_or_else(|| ProviderError::new("kein eingehender Call zum Ablehnen"))?;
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
                        "bereits ein aktiver Call auf diesem Konto",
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
            CallCommand::ListCameras | CallCommand::SelectCamera(_) => self.send_command(command),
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
            media_fixture: None,
            events: Vec::new(),
        }
    }

    /// Fixture camera devices for headless Hub Call picker tests.
    pub fn with_cameras_fixture(mut self, cameras: Vec<CameraDevice>) -> Self {
        self.cameras_fixture = cameras;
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
                "bereits ein aktiver Call auf diesem Konto",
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
        self.events
            .push(CallEvent::Progress(CallProgress::Calling));
        self.events
            .push(CallEvent::Progress(CallProgress::Ringing));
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
                    self.events
                        .push(CallEvent::Progress(CallProgress::Calling));
                    self.events.push(CallEvent::Camera(camera));
                    self.events.push(CallEvent::State(CallState::Connected));
                    Ok(())
                }
            },
            CallCommand::Answer { media, .. } => self.answer_with_media(media),
            CallCommand::Decline { .. } => self.reject(),
            CallCommand::SetMuted(muted) => self.set_muted(muted),
            CallCommand::ToggleMute => self.set_muted(!self.muted),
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
