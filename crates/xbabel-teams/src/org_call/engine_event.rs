//! How a Teams Org engine event reaches the **Hub** as a **Call** event.

use super::*;
use xbabel_core::{OwnVideoHealth, PresentedContent};

/// The **Hub** `CallEvent` of an engine event. A callback-socket status is diagnostics only.
pub fn hub_call_event(event: calling::EngineEvent) -> Option<CallEvent> {
    match event {
        calling::EngineEvent::Incoming(ring) => Some(CallEvent::IncomingRing(IncomingCallOffer {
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
        })),
        calling::EngineEvent::RingEnded {
            ring_id,
            kind,
            answered_by,
        } => Some(CallEvent::RingEnded {
            ring_id,
            kind: map_end_kind(kind),
            answered_by,
        }),
        calling::EngineEvent::CallbackSocket(_) => None,
    }
}

/// Map `calling::EngineEvent` into a framework-free `CallEvent`.
pub fn map_engine_event(event: calling::EngineEvent) -> CallEvent {
    hub_call_event(event).expect("Incoming and RingEnded map to Hub events")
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
            let mut out = super::call_end::end_events(&state);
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
            let label = source.as_ref().map(|s| s.label());
            vec![
                CallEvent::LocalShare(label.clone()),
                CallEvent::Renegotiating {
                    kind: CallRenegotiationKind::ScreenShare,
                    active: label.is_some(),
                },
            ]
        }
        calling::CallUpdate::Roster(entries) => {
            vec![
                CallEvent::Media(super::roster_tiles::media_surface(&entries)),
                CallEvent::Lobby(super::roster_tiles::lobby(&entries)),
            ]
        }
        calling::CallUpdate::Notice(notice) => vec![CallEvent::Notice(notice)],
        other => map_remaining_call_update(other),
    }
}

/// Engine **Hold**, self-**Lobby**, and other updates `map_call_update` does not already name.
pub fn map_remaining_call_update(update: calling::CallUpdate) -> Vec<CallEvent> {
    match update {
        calling::CallUpdate::Hold(state) => vec![CallEvent::Hold(match state {
            calling::HoldState::Active => CallHoldState::Active,
            calling::HoldState::Local => CallHoldState::Local,
            calling::HoldState::Remote => CallHoldState::Remote,
        })],
        calling::CallUpdate::MeetingTimer(timer) => vec![CallEvent::MeetingTimer(
            super::meeting_timer::hub_timer(&timer, calling::now_epoch_ms()),
        )],
        calling::CallUpdate::Lobby(waiting) => vec![CallEvent::LobbyWait(waiting)],
        calling::CallUpdate::ConsentRequired(required) => {
            vec![CallEvent::RecordingConsentRequired(required)]
        }
        calling::CallUpdate::Recording(running) => vec![CallEvent::RecordingRunning(running)],
        calling::CallUpdate::Whiteboard(share) => {
            vec![CallEvent::PresentedContent(share.map(|share| {
                PresentedContent {
                    presenter: share.presenter,
                    title: share.subject,
                    whiteboard: share.whiteboard,
                }
            }))]
        }
        calling::CallUpdate::CaptureStarted(start) => vec![CallEvent::CaptureStarted {
            recording: start.recording,
            transcription: start.transcription,
            by: start.by,
        }],
        calling::CallUpdate::Sample(sample) => vec![CallEvent::AudioSample(CallAudioSample {
            codec: sample.audio.in_codec,
            bytes: sample.audio.in_bytes,
            loss: sample.audio.in_lost,
            concealed_samples: sample.audio.in_concealed_samples,
            collected_ms: sample.audio.collected_ms.unwrap_or(0) as u64,
        })],
        _ => Vec::new(),
    }
}

/// The video this computer sends. The engine reports a width of 0 while there is none.
pub(super) fn own_video(sample: &calling::HealthSample) -> Option<OwnVideoHealth> {
    (sample.video_width > 0).then(|| OwnVideoHealth {
        width: sample.video_width,
        height: sample.video_height,
        frames_per_second: sample.video_fps.max(0.0).round() as u32,
        kilobits_per_second: sample.video_sent_kbps.max(0.0).round() as u32,
    })
}
