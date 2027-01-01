//! Changing the name a meeting shows, in the real drive loop.
use std::sync::Arc;
use std::time::Duration;

use super::recovery_drive::{MeetingTab, demo_engine, demo_meeting, demo_options};
use super::*;
use serde_json::json;

#[tokio::test]
async fn a_refused_meeting_name_is_told() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let (callbacks, received) = tokio::sync::mpsc::unbounded_channel();
    let mut received = Some(received);
    let timeline = Timeline::new(false);
    let mut told_refusal = false;
    let mut refused = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        if let Some(received) = received.take() {
            s.callbacks = received;
        }
        while let Ok(update) = handle.updates.try_recv() {
            if matches!(&update, CallUpdate::Notice(text) if text == crate::notices::RENAME_FAILED_NOTICE)
            {
                refused = true;
            }
        }
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !told_refusal {
                let body = json!({
                    "operationId": "o",
                    "participantInfos": [{
                        "participant": {"id": "8:orgid:local", "key": "displayNameOverride"},
                        "transactionEnd": {"code": 403, "subCode": 0, "phrase": ""},
                    }],
                });
                callbacks
                    .send(TrouterCallback {
                        request_id: 1,
                        content_encoding: None,
                        path: format!(
                            "callAgent/{}/1/conversation/updateParticipantPropertiesStatus/",
                            s.links.call_id()
                        ),
                        body: body.to_string(),
                    })
                    .unwrap();
                told_refusal = true;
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
    let result = tokio::time::timeout(Duration::from_secs(20), call).await;
    live.peers
        .iter()
        .for_each(libwebrtc::prelude::PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && refused,
        "{result:?} refused={refused}"
    );
}

#[tokio::test]
async fn renaming_yourself_asks_the_meeting() {
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::with_details(json!(null)));
    let (engine, _events, _stop) = demo_engine(tab.clone()).await;
    let (mut handle, mut control) = crate::control::call_channel();
    let timeline = Timeline::new(false);
    let mut asked = false;
    let mut heard = false;
    let mut finished = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, control: &mut CallControl| {
        while handle.updates.try_recv().is_ok() {}
        if finished {
            return;
        }
        if s.callbacks.is_empty() && !control.has_waiting() {
            if !asked {
                handle
                    .commands
                    .send(CallCommand::RenameSelf("Ada L".into()))
                    .unwrap();
                asked = true;
                return;
            }
            if tab.heard_rename("Ada L") {
                heard = true;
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
    live.peers
        .iter()
        .for_each(libwebrtc::prelude::PeerConnection::close);
    assert!(
        matches!(result, Ok(Ok(()))) && finished && heard,
        "{result:?} heard={heard} asked={asked}"
    );
}
