//! Together mode in the real drive loop: a scene choice with no bot is refused.
use std::sync::Arc;
use std::time::Duration;

use super::recovery_drive::{MeetingTab, demo_engine, demo_meeting, demo_options};
use super::*;
use serde_json::json;

#[tokio::test]
async fn choosing_a_scene_before_the_together_bot_arrives_is_refused() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let timeline = Timeline::new(false);
    let mut asked = false;
    let mut refused = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        while let Ok(update) = handle.updates.try_recv() {
            if update == CallUpdate::TogetherScene(crate::together::TogetherNews::SceneRefused) {
                refused = true;
            }
        }
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !asked {
                handle
                    .commands
                    .send(CallCommand::ChooseTogetherScene(
                        "https://statics.teams.cdn.office.net/evergreen-assets/apps/scenes/b28edfb7.json"
                            .into(),
                    ))
                    .unwrap();
                asked = true;
                return;
            }
            if refused {
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
        }
    };
    let mut live = Live::default();
    let options = demo_options();
    let recording = Arc::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let call = Box::pin(drive(
        &engine.inner,
        &options,
        &timeline,
        &recording,
        demo_meeting(),
        &mut live,
        &mut control,
        &mut state,
        &mut report,
        before_tick,
    ));
    let result = tokio::time::timeout(Duration::from_secs(150), call).await;
    live.peers
        .iter()
        .for_each(libwebrtc::prelude::PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && refused,
        "{result:?} refused={refused}"
    );
}

#[tokio::test]
async fn a_scene_choice_is_refused_while_the_data_channel_is_not_open() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let (callbacks, received) = tokio::sync::mpsc::unbounded_channel();
    let mut received = Some(received);
    let timeline = Timeline::new(false);
    let mut bot_told = false;
    let mut asked = false;
    let mut refused = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        if let Some(received) = received.take() {
            s.callbacks = received;
        }
        while let Ok(update) = handle.updates.try_recv() {
            if update == CallUpdate::TogetherScene(crate::together::TogetherNews::SceneRefused) {
                refused = true;
            }
        }
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !bot_told {
                let body = json!({"type": "Delta", "sequenceNumber": 1000, "participants": {
                    crate::together::TOGETHER_BOT_MRI: {
                        "version": 1000,
                        "state": "active",
                        "details": {"displayName": ""},
                        "endpoints": {"ep": {"call": {"mediaStreams": [
                            {"type": "data", "label": "data", "sourceId": 427}
                        ]}}}
                    }
                }});
                callbacks
                    .send(TrouterCallback {
                        request_id: 1,
                        content_encoding: None,
                        path: format!(
                            "callAgent/{}/roster/conversation/rosterUpdate/",
                            s.links.call_id()
                        ),
                        body: body.to_string(),
                    })
                    .unwrap();
                bot_told = true;
                return;
            }
            let bot_ready = s
                .roster
                .together_bot()
                .and_then(|bot| bot.data_source)
                .is_some();
            let channel_open = s.current.data_channel.as_ref().is_some_and(|channel| {
                channel.state() == libwebrtc::data_channel::DataChannelState::Open
            });
            if bot_ready && !channel_open && !asked {
                handle
                    .commands
                    .send(CallCommand::ChooseTogetherScene(
                        "https://statics.teams.cdn.office.net/evergreen-assets/apps/scenes/b28edfb7.json"
                            .into(),
                    ))
                    .unwrap();
                asked = true;
                return;
            }
            if asked && refused {
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
        }
    };
    let mut live = Live::default();
    let mut options = demo_options();
    options.data_channel = true;
    let recording = Arc::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let call = Box::pin(drive(
        &engine.inner,
        &options,
        &timeline,
        &recording,
        demo_meeting(),
        &mut live,
        &mut control,
        &mut state,
        &mut report,
        before_tick,
    ));
    let result = tokio::time::timeout(Duration::from_secs(20), call).await;
    live.peers.iter().for_each(PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && refused && asked,
        "{result:?} refused={refused} asked={asked}"
    );
}

#[tokio::test]
async fn the_bot_scene_change_reaches_the_call() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let timeline = Timeline::new(false);
    let mut injected = false;
    let mut seen = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        while let Ok(update) = handle.updates.try_recv() {
            if update
                == CallUpdate::TogetherScene(crate::together::TogetherNews::Scene {
                    id: "b28edfb7".into(),
                    by: Some("8:orgid:ana".into()),
                })
            {
                seen = true;
            }
        }
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !injected {
                let payload = json!({"eventType": "sceneChanged", "payload": {
                    "id": 1982924248, "userId": "8:orgid:ana", "sceneId": "b28edfb7.json",
                    "seating": "", "seqId": 1, "sceneType": "default"
                }})
                .to_string();
                let frame = crate::data_channel::frame(
                    crate::together::TOGETHER_DATA_ID,
                    1,
                    0,
                    true,
                    427,
                    payload.as_bytes(),
                );
                let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
                s.current.events = receiver;
                sender.send(PeerEvent::Data(frame)).unwrap();
                injected = true;
                return;
            }
            if seen {
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
        }
    };
    let mut live = Live::default();
    let options = demo_options();
    let recording = Arc::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let call = Box::pin(drive(
        &engine.inner,
        &options,
        &timeline,
        &recording,
        demo_meeting(),
        &mut live,
        &mut control,
        &mut state,
        &mut report,
        before_tick,
    ));
    let result = tokio::time::timeout(Duration::from_secs(20), call).await;
    live.peers.iter().for_each(PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && seen,
        "{result:?} seen={seen} injected={injected}"
    );
}

#[tokio::test]
async fn applying_together_mode_for_everyone_publishes_the_together_state() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab.clone()).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let timeline = Timeline::new(false);
    let mut asked = false;
    let mut published = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        while let Ok(update) = handle.updates.try_recv() {
            if let CallUpdate::Organizer { action, outcome } = update
                && action == "together mode for everyone"
                && outcome.is_ok()
            {
                published = true;
            }
        }
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !asked {
                handle
                    .commands
                    .send(CallCommand::TogetherForAll(true))
                    .unwrap();
                asked = true;
                return;
            }
            if published {
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
        }
    };
    let mut live = Live::default();
    let options = demo_options();
    let recording = Arc::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let call = Box::pin(drive(
        &engine.inner,
        &options,
        &timeline,
        &recording,
        demo_meeting(),
        &mut live,
        &mut control,
        &mut state,
        &mut report,
        before_tick,
    ));
    let result = tokio::time::timeout(Duration::from_secs(20), call).await;
    live.peers.iter().for_each(PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && published,
        "{result:?} published={published} asked={asked}"
    );
}

#[tokio::test]
async fn stopping_together_mode_for_everyone_removes_the_together_state() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let timeline = Timeline::new(false);
    let mut asked = false;
    let mut stopped = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        while let Ok(update) = handle.updates.try_recv() {
            if let CallUpdate::Organizer { action, outcome } = update
                && action == "together mode for everyone"
                && outcome.is_ok()
            {
                stopped = true;
            }
        }
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !asked {
                handle
                    .commands
                    .send(CallCommand::TogetherForAll(false))
                    .unwrap();
                asked = true;
                return;
            }
            if stopped {
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
        }
    };
    let mut live = Live::default();
    let options = demo_options();
    let recording = Arc::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let call = Box::pin(drive(
        &engine.inner,
        &options,
        &timeline,
        &recording,
        demo_meeting(),
        &mut live,
        &mut control,
        &mut state,
        &mut report,
        before_tick,
    ));
    let result = tokio::time::timeout(Duration::from_secs(20), call).await;
    live.peers.iter().for_each(PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && stopped,
        "{result:?} stopped={stopped} asked={asked}"
    );
}

#[tokio::test]
async fn a_failed_invite_of_only_the_together_bot_stays_quiet() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let timeline = Timeline::new(false);
    let mut asked = false;
    let mut noticed = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        while let Ok(update) = handle.updates.try_recv() {
            if matches!(&update, CallUpdate::Notice(text) if text == INVITE_PERSON_FAILED_NOTICE)
                || matches!(
                    &update,
                    CallUpdate::Organizer { action, outcome }
                        if action == "invite" && outcome.is_err()
                )
            {
                noticed = true;
            }
        }
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !asked {
                handle
                    .commands
                    .send(CallCommand::Invite {
                        callees: vec![Callee {
                            mri: crate::together::TOGETHER_BOT_MRI.into(),
                            display_name: String::new(),
                        }],
                        group_thread: None,
                    })
                    .unwrap();
                asked = true;
                return;
            }
            finished = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let mut live = Live::default();
    let options = demo_options();
    let recording = Arc::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let call = Box::pin(drive(
        &engine.inner,
        &options,
        &timeline,
        &recording,
        demo_meeting(),
        &mut live,
        &mut control,
        &mut state,
        &mut report,
        before_tick,
    ));
    let result = tokio::time::timeout(Duration::from_secs(20), call).await;
    live.peers.iter().for_each(PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && asked && !noticed,
        "{result:?} noticed={noticed} asked={asked}"
    );
}
