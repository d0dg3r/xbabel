//! The media side of a meeting on the workspace `libwebrtc`: answer the JVB offer, carry the
//! microphone, renegotiate remote sources locally, and the SCTP bridge channel.

use std::time::{Duration, Instant};

use calling::audio_io::{AudioMode, AudioSetup};
use calling::devices::{DeviceChoice, shared_factory};
use libwebrtc::data_channel::{DataChannel, DataChannelInit, DataChannelState};
use libwebrtc::media_stream_track::MediaStreamTrack;
use libwebrtc::peer_connection::{IceGatheringState, PeerConnection};
use libwebrtc::peer_connection_factory::{ContinualGatheringPolicy, RtcConfiguration};
use libwebrtc::session_description::{SdpType, SessionDescription};
use libwebrtc::stats::RtcStats;
use tokio::sync::mpsc;

use crate::remote_sdp::RemoteSdp;
use crate::xml::Elem;

const ICE_GATHER_LIMIT: Duration = Duration::from_secs(3);
const BRIDGE_PROTOCOL: &str = "http://jitsi.org/protocols/colibri";

/// What the media side reports back to the meeting.
pub(crate) enum MediaEvent {
    BridgeOpen,
    BridgeMessage(String),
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
        events: mpsc::UnboundedSender<MediaEvent>,
    ) -> Result<(MediaSession, String), String> {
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
        );
        audio.set_device_tracks_enabled(!muted);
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
            audio.set_device_tracks_enabled(!muted);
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
