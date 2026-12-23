//! The media side of a meeting on the workspace `libwebrtc`: answer the JVB offer, carry the
//! microphone, renegotiate remote sources locally, and the SCTP bridge channel.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use calling::audio_io::{AudioMode, AudioSetup};
use calling::devices::{DeviceChoice, shared_factory};
use calling::video_frame::{FrameGate, VideoHub, VideoKey, picture_from_frame};
use futures_util::StreamExt;
use libwebrtc::data_channel::{DataChannel, DataChannelInit, DataChannelState};
use libwebrtc::media_stream_track::MediaStreamTrack;
use libwebrtc::peer_connection::{IceGatheringState, PeerConnection};
use libwebrtc::peer_connection_factory::{ContinualGatheringPolicy, RtcConfiguration};
use libwebrtc::session_description::{SdpType, SessionDescription};
use libwebrtc::stats::RtcStats;
use libwebrtc::video_stream::native::NativeVideoStream;
use libwebrtc::video_track::RtcVideoTrack;
use tokio::sync::mpsc;

use crate::remote_sdp::RemoteSdp;
use crate::xml::Elem;

/// What the media side has received, for diagnostics.
#[derive(Default)]
pub(crate) struct MediaCounters {
    pub audio_packets: AtomicU64,
    pub video_frames: AtomicU64,
}

const ICE_GATHER_LIMIT: Duration = Duration::from_secs(3);
const BRIDGE_PROTOCOL: &str = "http://jitsi.org/protocols/colibri";

/// What the media side reports back to the meeting.
pub(crate) enum MediaEvent {
    BridgeOpen,
    BridgeMessage(String),
    /// A remote video track arrived on the m-line `mid`.
    VideoTrack {
        mid: String,
        track: RtcVideoTrack,
    },
}

pub(crate) struct MediaSession {
    pc: PeerConnection,
    bridge: DataChannel,
    remote: RemoteSdp,
    audio: Option<AudioSetup>,
}

impl MediaSession {
    /// Answer a focus `session-initiate` (JSON sources expanded). Returns the session and the
    /// local answer SDP with gathered candidates.
    pub async fn answer(
        offer: &Elem,
        audio_mode: AudioMode,
        muted: bool,
        mic: calling::MicSettings,
        events: mpsc::UnboundedSender<MediaEvent>,
    ) -> Result<(MediaSession, String), String> {
        // Already built: the meeting opens the device port off the Tokio worker first.
        let factory = shared_factory();
        let mut remote = RemoteSdp::from_offer(offer);
        let offer_sdp = SessionDescription::parse(&remote.render(), SdpType::Offer)
            .map_err(|e| format!("Jitsi-Angebot unlesbar: {e:?}"))?;
        let mut config = RtcConfiguration::default();
        config.continual_gathering_policy = ContinualGatheringPolicy::GatherOnce;
        let pc = factory
            .create_peer_connection(config)
            .map_err(|e| format!("PeerConnection: {e:?}"))?;
        pc.set_remote_description(offer_sdp)
            .await
            .map_err(|e| format!("Jitsi-Angebot abgelehnt: {e:?}"))?;
        let audio = AudioSetup::start(
            &factory,
            audio_mode,
            440.0,
            &DeviceChoice::SystemDefault,
            &DeviceChoice::SystemDefault,
            mic,
        );
        audio.set_track_enabled(!muted);
        pc.add_track(MediaStreamTrack::Audio(audio.track.clone()), &["xbabel"])
            .map_err(|e| format!("Mikrofon: {e:?}"))?;
        let bridge = pc
            .create_data_channel(
                "JVB data channel",
                DataChannelInit {
                    protocol: BRIDGE_PROTOCOL.into(),
                    ..DataChannelInit::default()
                },
            )
            .map_err(|e| format!("Bridge-Kanal: {e:?}"))?;
        wire_tracks(&pc, events.clone());
        wire_bridge(&bridge, events);
        let answer = pc
            .create_answer(Default::default())
            .await
            .map_err(|e| format!("Antwort: {e:?}"))?;
        pc.set_local_description(answer)
            .await
            .map_err(|e| format!("Antwort gesetzt: {e:?}"))?;
        // The JVB is ICE-lite: host candidates gathered once are enough.
        let start = Instant::now();
        while pc.ice_gathering_state() != IceGatheringState::Complete
            && start.elapsed() < ICE_GATHER_LIMIT
        {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let local = pc
            .current_local_description()
            .ok_or("keine lokale Beschreibung")?
            .to_string();
        let session = MediaSession {
            pc,
            bridge,
            remote,
            audio: Some(audio),
        };
        Ok((session, local))
    }

    /// Mute keeps the track and the source; only its samples stop.
    pub fn set_muted(&self, muted: bool) {
        if let Some(audio) = &self.audio {
            audio.set_track_enabled(!muted);
        }
    }

    /// Noise suppression and music mode on the live outgoing track.
    pub fn set_mic_settings(&self, settings: calling::MicSettings) {
        if let Some(audio) = &self.audio {
            audio.set_mic_settings(settings);
        }
    }

    /// Change the remote description and renegotiate locally (SRD, answer, SLD).
    pub async fn update_remote(
        &mut self,
        change: impl FnOnce(&mut RemoteSdp) -> usize,
    ) -> Result<(), String> {
        if change(&mut self.remote) == 0 {
            return Ok(());
        }
        let offer = SessionDescription::parse(&self.remote.render(), SdpType::Offer)
            .map_err(|e| format!("Jitsi-Quellen unlesbar: {e:?}"))?;
        self.pc
            .set_remote_description(offer)
            .await
            .map_err(|e| format!("Jitsi-Quellen abgelehnt: {e:?}"))?;
        let answer = self
            .pc
            .create_answer(Default::default())
            .await
            .map_err(|e| format!("Antwort: {e:?}"))?;
        self.pc
            .set_local_description(answer)
            .await
            .map_err(|e| format!("Antwort gesetzt: {e:?}"))
    }

    /// RTP packets received on all remote audio m-lines so far.
    pub async fn received_audio_packets(&self) -> u64 {
        let Ok(stats) = self.pc.get_stats().await else {
            return 0;
        };
        stats
            .iter()
            .filter_map(|s| match s {
                RtcStats::InboundRtp(i) if i.stream.kind == "audio" => {
                    Some(i.received.packets_received)
                }
                _ => None,
            })
            .sum()
    }

    /// The endpoint id of the **Participant** whose source the m-line `mid` carries.
    pub fn owner_of_mid(&self, mid: &str) -> Option<String> {
        self.remote.owner_of_mid(mid).map(String::from)
    }

    pub fn send_bridge(&self, message: &str) {
        let _ = self.bridge.send(message.as_bytes(), false);
    }

    pub async fn close(mut self) {
        self.bridge.close();
        self.pc.close();
        if let Some(audio) = self.audio.take() {
            audio.stop().await;
        }
    }
}

fn wire_bridge(bridge: &DataChannel, events: mpsc::UnboundedSender<MediaEvent>) {
    let open = events.clone();
    bridge.on_state_change(Some(Box::new(move |s| {
        if s == DataChannelState::Open {
            let _ = open.send(MediaEvent::BridgeOpen);
        }
    })));
    bridge.on_message(Some(Box::new(move |b| {
        let text = String::from_utf8_lossy(b.data).into_owned();
        let _ = events.send(MediaEvent::BridgeMessage(text));
    })));
}

fn wire_tracks(pc: &PeerConnection, events: mpsc::UnboundedSender<MediaEvent>) {
    pc.on_track(Some(Box::new(move |event| {
        if let MediaStreamTrack::Video(track) = event.track {
            let mid = event.transceiver.mid().unwrap_or_default();
            let _ = events.send(MediaEvent::VideoTrack { mid, track });
        }
    })));
}

/// Decode one remote video track into tile-sized BGRA pictures, published under its `mid`.
pub(crate) fn spawn_video_pump(
    track: RtcVideoTrack,
    mid: String,
    hub: Arc<VideoHub>,
    counters: Arc<MediaCounters>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let key = VideoKey::Person(mid);
        let mut gate = FrameGate::new(key.max_fps());
        let mut stream = NativeVideoStream::new(track);
        while let Some(frame) = stream.next().await {
            counters.video_frames.fetch_add(1, Ordering::Relaxed);
            if !gate.admit(Instant::now()) {
                continue;
            }
            if let Some(picture) = picture_from_frame(frame, key.max_width()) {
                hub.publish(key.clone(), picture);
            }
        }
    })
}
