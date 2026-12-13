//! The synchronous `CallProvider` side, over mpsc command and event channels
//! (the shape of `TeamsOrgLiveCallProvider`).

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use tokio::sync::mpsc;
use xbabel_core::{
    AccountId, CallCommand, CallEvent, CallMediaSurface, CallProvider, CallState, ProviderError,
};

use crate::bridge::{self, Order};
use crate::media::MediaCounters;
use crate::ports::JitsiPorts;
use calling::audio_io::AudioMode;

/// How the Hub joins: the profile display name and where the microphone comes from.
#[derive(Debug, Clone)]
pub struct JitsiJoinOptions {
    pub display_name: String,
    pub audio: AudioMode,
    /// Pause between conference requests while Jicofo answers `ready=false`.
    pub focus_retry: Duration,
    /// How long opening the XMPP WebSocket, and then the XMPP login, may each take before the
    /// join is refused as unavailable.
    pub connect_timeout: Duration,
}

/// Jitsi meeting as a native **Call**. Async work runs on the Tokio handle passed to `start`.
pub struct JitsiCallProvider {
    account_id: AccountId,
    commands: mpsc::UnboundedSender<Order>,
    events: mpsc::UnboundedReceiver<CallEvent>,
    state: Option<CallState>,
    muted: bool,
    /// The meeting's tiles, as the last `CallEvent::Media` reported them.
    media: Option<CallMediaSurface>,
    counters: Arc<MediaCounters>,
}

impl JitsiCallProvider {
    pub fn start(
        account_id: AccountId,
        runtime: &tokio::runtime::Handle,
        ports: JitsiPorts,
        options: JitsiJoinOptions,
    ) -> Self {
        let (event_tx, events) = mpsc::unbounded_channel();
        let counters = Arc::new(MediaCounters::default());
        let commands = bridge::spawn(runtime, ports, options, event_tx, counters.clone());
        Self {
            account_id,
            commands,
            events,
            state: None,
            muted: false,
            media: None,
            counters,
        }
    }

    /// RTP packets received from the meeting's remote audio, sampled every few seconds.
    /// Diagnostics for the live interop test.
    pub fn received_audio_packets(&self) -> u64 {
        self.counters.audio_packets.load(Ordering::Relaxed)
    }

    /// Video frames decoded from the meeting's remote cameras so far.
    /// Diagnostics for the live interop test.
    pub fn decoded_video_frames(&self) -> u64 {
        self.counters.video_frames.load(Ordering::Relaxed)
    }

    fn send_command(&self, command: CallCommand) -> Result<(), ProviderError> {
        self.send_order(Order::Command(command))
    }

    fn send_order(&self, order: Order) -> Result<(), ProviderError> {
        self.commands
            .send(order)
            .map_err(|_| ProviderError::new("Jitsi-Bridge geschlossen"))
    }

    fn live(&self) -> bool {
        matches!(
            self.state,
            Some(CallState::Connected | CallState::Dialing | CallState::RingingIncoming)
        )
    }

    fn join(&mut self, meeting_url: &str, password: Option<String>) -> Result<(), ProviderError> {
        if self.live() {
            return Err(ProviderError::new(
                xbabel_core::call_messages::ALREADY_ACTIVE,
            ));
        }
        self.send_order(Order::Join {
            url: meeting_url.to_owned(),
            password,
        })?;
        self.state = Some(CallState::Dialing);
        self.muted = false;
        self.media = None;
        Ok(())
    }

    fn apply_event(&mut self, event: &CallEvent) {
        match event {
            CallEvent::State(state) => {
                self.state = Some(*state);
                if *state == CallState::Ended {
                    self.muted = false;
                }
            }
            CallEvent::Muted(muted) => self.muted = *muted,
            CallEvent::Media(surface) => self.media = Some(surface.clone()),
            _ => {}
        }
    }
}

impl CallProvider for JitsiCallProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("place_call"))
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("answer"))
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("reject"))
    }

    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        self.join(meeting_url, None)
    }

    fn join_meeting_with_password(
        &mut self,
        meeting_url: &str,
        password: &str,
    ) -> Result<(), ProviderError> {
        self.join(meeting_url, Some(password.to_owned()))
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.send_command(CallCommand::Hangup)?;
        self.state = Some(CallState::Ended);
        self.muted = false;
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.send_command(CallCommand::SetMuted(muted))?;
        self.muted = muted;
        Ok(())
    }

    fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
        match command {
            CallCommand::SetMuted(muted) => self.set_muted(muted),
            CallCommand::ToggleMute => self.set_muted(!self.muted),
            CallCommand::Hangup => self.hangup(),
            other => self.send_command(other),
        }
    }

    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        let mut out = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            self.apply_event(&event);
            out.push(event);
        }
        out
    }

    fn call_media(&self) -> Option<CallMediaSurface> {
        self.media.clone()
    }

    fn send_meeting_chat(&mut self, text: &str) -> Result<(), ProviderError> {
        if !self.live() {
            return Err(ProviderError::new("Kein Jitsi-Meeting"));
        }
        self.send_order(Order::Chat(text.to_owned()))
    }

    fn is_muted(&self) -> bool {
        self.muted
    }
}
