//! The loop between the calling engine and the **Hub**: engine updates become `CallEvent`s, and
//! `CallCommand`s reach the engine. It has one live **Call** and at most one on **Hold** aside.

use super::origins::Origins;
use super::two_calls::{Merge, OneCall, next_update};
use super::*;

/// Spawn the async bridge pumping `EngineEvent` + active `CallUpdate` into `CallEvent`s
/// and dispatching incoming `CallCommand`s to `engine`.
///
/// A **Call** with video goes on with the camera waiting in `handover`, if there is one.
pub fn spawn_org_call_bridge<E: OrgCallEnginePort>(
    engine: E,
    mut engine_events: mpsc::UnboundedReceiver<calling::EngineEvent>,
    event_tx: mpsc::UnboundedSender<CallEvent>,
    handover: CameraHandover,
) -> mpsc::UnboundedSender<CallCommand> {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<CallCommand>();
    tokio::spawn(async move {
        let mut active_call: Option<OneCall> = None;
        let mut held_call: Option<OneCall> = None;
        let mut merge = Merge::default();
        let mut wants = Vec::new();
        let own_mri = engine.own_mri().unwrap_or_default();
        let mut origins = Origins::default();
        let (answer_tx, mut origin_answers) = mpsc::unbounded_channel();
        loop {
            tokio::select! {
                Some(engine_ev) = engine_events.recv() => {
                    if let Some(event) = hub_call_event(engine_ev) {
                        let _ = event_tx.send(event);
                    }
                }
                Some(update) = next_update(&mut held_call) => {
                    if let Some(held) = held_call.as_mut()
                        && held.keep_aside(update)
                    {
                        held_call = None;
                        let _ = event_tx.send(CallEvent::HeldCallEnded);
                    }
                }
                Some(answer) = origin_answers.recv() => {
                    let known = origins.learn(answer);
                    if !known.is_empty() {
                        let _ = event_tx.send(CallEvent::ParticipantOrigins(known));
                    }
                }
                step = merge.next_step() => {
                    if let Some(event) = merge.go_on(step, active_call.as_ref()) {
                        let _ = event_tx.send(event);
                    }
                }
                Some(update) = next_update(&mut active_call) => {
                    if matches!(update, calling::CallUpdate::VideoReady)
                        && let Some(call) = active_call.as_ref()
                    {
                        let frames: Vec<(VideoKey, VideoPicture)> = call
                            .handle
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
                    if let calling::CallUpdate::MergeResult { succeeded } = &update {
                        if let Some(event) = merge.answered(*succeeded) {
                            if matches!(event, CallEvent::HeldCallMerged { .. })
                                && let Some(held) = held_call.as_ref()
                            {
                                held.send(calling::CallCommand::Hangup);
                            }
                            let _ = event_tx.send(event);
                        }
                        continue;
                    }
                    if active_call.as_ref().is_some_and(|call| call.in_meeting)
                        && let calling::CallUpdate::Roster(roster) = &update
                    {
                        let may = may_run_timer(roster, &own_mri);
                        let _ = event_tx.send(CallEvent::MayRunMeetingTimer(may));
                    }
                    if let calling::CallUpdate::Roster(roster) = &update {
                        let (known, look_up) = origins.meet(roster, &own_mri);
                        if !known.is_empty() {
                            let _ = event_tx.send(CallEvent::ParticipantOrigins(known));
                        }
                        if !look_up.is_empty() {
                            let (answer_tx, answer) = (answer_tx.clone(), engine.look_up_origins(look_up));
                            tokio::spawn(async move {
                                let _ = answer_tx.send(answer.await);
                            });
                        }
                    }
                    if let Some(call) = active_call.as_mut() {
                        for event in call.note(&update) {
                            let _ = event_tx.send(event);
                        }
                    }
                    for mapped in map_call_update(update) {
                        if let Some(call) = active_call.as_mut() {
                            call.remember(&mapped);
                        }
                        let ended = matches!(mapped, CallEvent::State(CallState::Ended));
                        let _ = event_tx.send(mapped);
                        if ended {
                            active_call = None;
                            merge = Merge::default();
                            origins.forget_unanswered();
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
                            let camera = handover.take_for(media, &engine);
                            if active_call.is_some() {
                                let _ = event_tx.send(CallEvent::Failed(
                                    xbabel_core::call_messages::ALREADY_ACTIVE.into(),
                                ));
                                continue;
                            }
                            match to_calling_spec(&target) {
                                Ok(spec) => {
                                    let in_meeting = matches!(spec, calling::CallSpec::Meeting(_));
                                    let handle = match camera {
                                        Some(camera) => engine.start_call_with_camera(spec, camera),
                                        None => {
                                            engine.start_call(spec, media == CallStartMedia::Video)
                                        }
                                    };
                                    active_call = Some(OneCall::new(handle, in_meeting, &own_mri));
                                }
                                Err(err) => {
                                    let _ = event_tx.send(CallEvent::Failed(err.message));
                                }
                            }
                        }
                        CallCommand::Answer { ring_id, media } => {
                            let camera = handover.take_for(media, &engine);
                            if let Some(existing) = active_call.take() {
                                existing.send(calling::CallCommand::Hangup);
                            }
                            let answered = match camera {
                                Some(camera) => engine.accept_ring_with_camera(ring_id, camera),
                                None => engine.accept_ring(ring_id, to_accept_mode(media)),
                            };
                            match answered.await {
                                Some(handle) => active_call = Some(OneCall::new(handle, false, &own_mri)),
                                None => {
                                    let _ = event_tx.send(CallEvent::Failed(
                                        xbabel_core::call_messages::RING_INACTIVE.into(),
                                    ));
                                }
                            }
                        }
                        CallCommand::KeepHeldCall => {
                            let _ = event_tx.send(CallEvent::HeldCallMoved);
                            let Some(call) = active_call.take() else {
                                let _ = event_tx.send(CallEvent::HeldCallEnded);
                                continue;
                            };
                            // An older one is only left while a merge still ends it.
                            if let Some(old) = held_call.replace(call) {
                                old.send(calling::CallCommand::Hangup);
                            }
                        }
                        CallCommand::TakeBackHeldCall => {
                            merge = Merge::default();
                            active_call = held_call.take();
                            let _ = event_tx.send(CallEvent::HeldCallMoved);
                            let said = match active_call.as_ref() {
                                Some(call) => call.said(),
                                // It ended before the **Hub** asked for it.
                                None => vec![CallEvent::State(CallState::Ended)],
                            };
                            for event in said {
                                let _ = event_tx.send(event);
                            }
                        }
                        CallCommand::MergeHeldCall { held, live } => {
                            let replaces = held_call.as_ref().and_then(OneCall::replacement);
                            let Some(replaces) = replaces else {
                                let _ = event_tx.send(CallEvent::MergeFailed);
                                continue;
                            };
                            merge = Merge::start(&engine, &held, live.as_ref(), replaces);
                        }
                        CallCommand::SetRoomSound(room) => {
                            if let Some(call) = active_call.as_mut() {
                                call.set_room_sound(room);
                            }
                        }
                        held_back if active_call
                            .as_ref()
                            .is_some_and(|call| call.leaves_to_room(&held_back)) =>
                        {
                            let _ = event_tx.send(CallEvent::Muted(true));
                        }
                        CallCommand::Decline { ring_id } => {
                            engine.decline_ring(ring_id);
                        }
                        CallCommand::SetTileWidths(tiles) => {
                            if let Some(call) = active_call.as_ref() {
                                wants = tile_wants(&tiles, &wants);
                                call.send(calling::CallCommand::SetVideoWants(wants.clone()));
                            }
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
                            if let Some(call) = active_call.as_ref() {
                                call.send(calling::CallCommand::SelectCamera(calling_choice));
                            }
                        }
                        CallCommand::SetMicSettings(settings) => {
                            let calling_mic = to_calling_mic_settings(settings);
                            engine.set_default_mic(calling_mic);
                            let _ = event_tx.send(CallEvent::MicSettings(settings));
                            if let Some(call) = active_call.as_ref() {
                                call.send(calling::CallCommand::SetMicSettings(calling_mic));
                            }
                        }
                        CallCommand::RefreshDevices => {
                            if let Some(call) = active_call.as_ref() {
                                call.send(calling::CallCommand::RefreshDevices);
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
                                && let Some(call) = active_call.as_ref()
                            {
                                call.send(calling_cmd);
                            } else if active_call.is_none()
                                && matches!(other, CallCommand::Hangup | CallCommand::EndMeeting)
                            {
                                // Nothing to end on the wire: the Call is over all the same.
                                let _ = event_tx.send(CallEvent::State(CallState::Ended));
                            }
                        }
                    }
                }
            }
        }
    });
    cmd_tx
}
