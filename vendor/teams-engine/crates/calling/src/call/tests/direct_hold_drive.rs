//! Hold in a direct call, driven through the real call loop: microphone, camera, computer sound and
//! screen stay silent from the click on.
use super::*;
use chatsvc::{Liveness, TrouterEndpoint};
use serde_json::{Value, json};
use session::{App, BoxFuture, Diagnosis, OpenedTab, SessionConfig, TabChannel, Transport};

const LEG: &str = "https://teams.microsoft.com/original";
const NOTIFY: &str = "https://teams.microsoft.com/notify";
const OFFER: &str = "https://teams.microsoft.com/offer";
const ENDPOINT_STATE: &str = "https://teams.microsoft.com/endpoint-state";
const LEAVE: &str = "https://teams.microsoft.com/leave";

struct GatedMd {
    request_id: u32,
    status: u16,
    body: Value,
    release: Arc<tokio::sync::Notify>,
}

#[derive(Default)]
struct MeetingTab {
    requests: Arc<std::sync::Mutex<Vec<String>>>,
    missed_mute: bool,
    gated_md: Vec<Arc<GatedMd>>,
    /// Every answer to a description from this request ID on gets lost.
    lost_md_from: Option<u64>,
    /// The new description link in the response to a media answer.
    answer_md_link: Option<&'static str>,
    /// Our offers for the running peer never get a response. The final hangup waits for one.
    stuck_offers: bool,
    /// The server refuses the first of these offers.
    first_offer_fails: bool,
}

impl Transport for MeetingTab {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(&self, _: App, _: bool) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let requests = self.requests.clone();
        let missed_mute = self.missed_mute;
        let gated_md = self.gated_md.clone();
        let lost_md_from = self.lost_md_from;
        let answer_md_link = self.answer_md_link;
        let stuck_offers = self.stuck_offers;
        let mut first_offer_fails = self.first_offer_fails;
        Box::pin(async move {
            let TabChannel {
                control,
                mut commands,
                ..
            } = TabChannel::new(false);
            tokio::spawn(async move {
                let mut snapshots = 0;
                let mut stuck = Vec::new();
                while let Some(command) = commands.recv().await {
                    let script = command.params["expression"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    requests.lock().unwrap().push(script.clone());
                    if stuck_offers && script.contains(OFFER) {
                        stuck.push(command);
                        continue;
                    }
                    if script.contains(OFFER) && std::mem::take(&mut first_offer_fails) {
                        command.respond(Ok(json!({
                            "result": {"value": {"results": [{"status": 500, "body": {}}]}}
                        })));
                        continue;
                    }
                    let request_id = update_md_bodies(std::slice::from_ref(&script))
                        .first()
                        .and_then(|body| {
                            body["UpdateMediaDescriptions"]["mediaDescriptions"]["requestId"]
                                .as_u64()
                        });
                    if script.contains(UPDATE_MD)
                        && let Some(gated) = gated_md
                            .iter()
                            .find(|gated| request_id == Some(u64::from(gated.request_id)))
                    {
                        let gated = gated.clone();
                        tokio::spawn(async move {
                            gated.release.notified().await;
                            command.respond(Ok(json!({
                                "result": {"value": {"results": [{"status": gated.status, "body": gated.body}]}}
                            })));
                        });
                        continue;
                    }
                    if let Some(first) = lost_md_from
                        && script.contains(UPDATE_MD)
                        && update_md_bodies(std::slice::from_ref(&script))
                            .iter()
                            .any(|body| {
                                body["UpdateMediaDescriptions"]["mediaDescriptions"]["requestId"]
                                    .as_u64()
                                    .is_some_and(|id| id >= first)
                            })
                    {
                        command.respond(Ok(json!({
                            "result": {"value": {"results": [{"status": 500, "body": {}}]}}
                        })));
                        continue;
                    }
                    let body = if script.contains("/trap/tokens") {
                        json!({"tokens":[{"username":"demo","password":"demo"}],"expires":3600})
                    } else if let Some(link) =
                        answer_md_link.filter(|_| script.contains(MEDIA_ANSWER))
                    {
                        json!({"links": {"updateMediaDescriptions": link}})
                    } else if script.contains("/epconv") {
                        json!({
                            "conversationController":"https://teams.microsoft.com/join",
                            "links":{"notificationLinks":NOTIFY,"updateEndpointState":ENDPOINT_STATE,"leave":LEAVE},
                            "roster":{"sequenceNumber":1,"participants":{"gone":{"state":"active"}}}
                        })
                    } else if script.contains(NOTIFY) {
                        snapshots += 1;
                        if missed_mute && snapshots <= 2 {
                            json!({})
                        } else if missed_mute {
                            json!({"roster":{"type":"Delta","sequenceNumber":3,"participants":{
                                "gone":{"state":"active","endpoints":{"ep":{
                                    "call":{}, "endpointState":{"state":{"isMuted":true}}
                                }}}
                            }}})
                        } else {
                            json!({"roster":{"type":"Delta","sequenceNumber":snapshots+1,
                            "participants":{format!("joined-{snapshots}"):{"state":"active"}}}})
                        }
                    } else {
                        json!({})
                    };
                    command.respond(Ok(
                        json!({"result":{"value":{"results":[{"status":200,"body":body}]}}}),
                    ));
                }
            });
            Ok(Some((control, None)))
        })
    }

    fn wake(&self, _: App) -> BoxFuture<'_, session::Result<()>> {
        unreachable!()
    }

    fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, session::Result<Diagnosis>> {
        unreachable!()
    }
}

fn endpoint(route: &str) -> TrouterEndpoint {
    TrouterEndpoint {
        endpoint_id: "demo".into(),
        trouter_uri: format!("https://example.test/{route}/unifiedPresenceService"),
    }
}

fn queue_connections(peer: &mut PeerSession, states: &[PeerConnectionState]) {
    let (sender, receiver) = mpsc::unbounded_channel();
    peer.events = receiver;
    for &state in states {
        peer.scripted_state = Some(state);
        sender.send(PeerEvent::Connection(state)).unwrap();
    }
}

const UPDATE_MD: &str = "https://teams.microsoft.com/update-md";

fn update_md_bodies(requests: &[String]) -> Vec<Value> {
    requests
        .iter()
        .filter_map(|script| {
            let url_pos = script.find(UPDATE_MD)?;
            let tail = &script[url_pos..];
            let body_key = tail.find(r#""body":"#)?;
            let body_value = &tail[body_key + r#""body":"#.len()..];
            let mut stream = serde_json::Deserializer::from_str(body_value).into_iter::<String>();
            let raw_body = stream.next()?.ok()?;
            serde_json::from_str::<Value>(&raw_body).ok()
        })
        .collect()
}

fn share_source() -> ShareSource {
    ShareSource {
        id: 1,
        kind: ShareKind::Screen,
        title: "Synthetic screen".into(),
    }
}

fn conference_answer_sdp(offered: &OfferedMedia) -> String {
    accepting_sdp(&offered.signaled.sdp)
}

fn accepting_sdp(offer: &str) -> String {
    let mut sdp = String::new();
    let mut in_share = false;
    for line in offer.lines() {
        if line.starts_with("a=msid:")
            || line.starts_with("a=ssrc")
            || line.starts_with("a=x-ssrc-range:")
        {
            continue;
        }
        if line.starts_with("m=") {
            in_share = false;
        }
        if line == "a=label:applicationsharing-video" {
            in_share = true;
        }
        let rewritten = line
            .replace("setup:actpass", "setup:active")
            // A later offer names our role, and the other side keeps its own.
            .replace("setup:passive", "setup:active")
            .replace("a=recvonly", "a=sendonly");
        sdp.push_str(&rewritten);
        sdp.push_str("\r\n");
        if in_share && line == "a=label:applicationsharing-video" {
            sdp.push_str("a=x-source-streamid:207\r\n");
        }
    }
    sdp
}

async fn run_meeting_share_scenario_with_tab(
    listen_only: bool,
    tab: MeetingTab,
    mut step: impl FnMut(
        &mut setup::DriveState,
        &mpsc::UnboundedSender<TrouterCallback>,
        &mpsc::UnboundedSender<CallCommand>,
        &mut Vec<CallUpdate>,
        &Arc<std::sync::Mutex<Vec<String>>>,
    ) -> bool
    + Send,
) -> (Vec<CallUpdate>, Vec<Value>) {
    // The drive silences the one tap all tests of this process share.
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(tab);
    let session = Session::with_transport(
        tab.clone(),
        SessionConfig {
            native_http: false,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let (engine, _events, _stop) = CallEngine::with_endpoint(
        session.clone(),
        session,
        EngineConfig::default(),
        crate::signaling::SelfIdentity {
            object_id: "local".into(),
            display_name: "Demo".into(),
        },
        endpoint("before"),
        Liveness::default(),
        None,
        crate::signaling::EPCONV_URL,
    );
    let options = CallOptions {
        audio: AudioMode::Silence,
        video: VideoMode::Pattern,
        relay_host: "127.0.0.1".into(),
        reconnect_window: Duration::from_secs(120),
        data_channel: false,
        trace: false,
        ..Default::default()
    };
    let plan = Plan::Outgoing(CallSpec::Meeting(MeetingTarget {
        thread_id: "demo".into(),
        message_id: None,
        tenant_id: "tenant".into(),
        organizer_id: "organizer".into(),
        meeting_data: None,
    }));
    let (mut handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut initialized = false;
    let mut finished = false;
    let mut updates = Vec::new();
    let mut cb_tx: Option<mpsc::UnboundedSender<TrouterCallback>> = None;
    let requests = tab.requests.clone();
    let commands = handle.commands.clone();
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        while let Ok(update) = handle.updates.try_recv() {
            updates.push(update);
        }
        if finished {
            return;
        }
        if !initialized {
            initialized = true;
            s.audio_disabled = listen_only;
            let answer = conference_answer_sdp(s.offered.as_ref().expect("meeting offer"));
            let (tx, rx) = mpsc::unbounded_channel();
            s.callbacks = rx;
            tx.send(TrouterCallback {
                request_id: 0,
                content_encoding: None,
                path: format!("callAgent/{}/mixer/call/acceptance/", s.links.call_id()),
                body: json!({
                    "callAcceptance": {
                        "mediaContent": {"blob": answer, "fromMixer": true},
                        "links": {
                            "callLeg": LEG,
                            "updateMediaDescriptions": UPDATE_MD
                        }
                    }
                })
                .to_string(),
            })
            .unwrap();
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            cb_tx = Some(tx);
            return;
        }
        let ready = s.local_video.share_sending() || s.layout == Layout::OneToOne;
        if !s.remote_set || !ready {
            return;
        }
        if step(
            s,
            cb_tx.as_ref().expect("callback sender"),
            &commands,
            &mut updates,
            &requests,
        ) {
            finished = true;
            if tab.stuck_offers {
                let (commands, requests) = (commands.clone(), requests.clone());
                tokio::spawn(async move {
                    while !requests.lock().unwrap().iter().any(|r| r.contains(OFFER)) {
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                    let _ = commands.send(CallCommand::Hangup);
                });
            } else {
                let _ = commands.send(CallCommand::Hangup);
            }
        }
    };
    let recording = Arc::default();
    let result = timeout(
        Duration::from_secs(if tab.stuck_offers { 20 } else { 60 }),
        // Boxed: the call loop is too large for the stack of a test thread.
        on_heap(|| {
            drive(
                &engine.inner,
                &options,
                &timeline,
                &recording,
                plan,
                &mut live,
                &mut control,
                &mut state,
                &mut report,
                before_tick,
            )
        }),
    )
    .await;
    while let Ok(update) = handle.updates.try_recv() {
        updates.push(update);
    }
    for peer in &live.peers {
        peer.close();
    }
    if let Some(broker) = live.broker {
        broker.abort();
    }
    assert!(matches!(result, Ok(Ok(()))) && finished, "{result:?}");
    let bodies = update_md_bodies(&tab.requests.lock().unwrap());
    (updates, bodies)
}

const MEDIA_ANSWER: &str = "https://teams.microsoft.com/media-answer";

/// The other side's offer in a direct call, with its screen share line set to `direction`.
fn direct_offer(answer: &str, direction: &str) -> TrouterCallback {
    let mut sdp = String::new();
    for section in answer.split_inclusive("\r\nm=") {
        let share = section.contains("a=label:applicationsharing-video");
        let mut section = section.replace("setup:active", "setup:actpass");
        if share {
            for old in ["a=sendrecv", "a=sendonly", "a=recvonly", "a=inactive"] {
                section = section.replace(old, "a=share-direction");
            }
            section = section.replace("a=share-direction", &format!("a={direction}"));
        }
        sdp.push_str(&section);
    }
    TrouterCallback {
        request_id: 0,
        content_encoding: None,
        path: String::new(),
        body: json!({
            "mediaRenegotiation": {
                "mediaContent": {"blob": sdp},
                "links": {"mediaAnswer": MEDIA_ANSWER}
            }
        })
        .to_string(),
    }
}

/// Like [`run_meeting_share_scenario`], in a direct call. `step` gets a function that sends an
/// offer of the other side with the given direction of its share line.
async fn run_direct_share_scenario(
    mut step: impl FnMut(
        &mut setup::DriveState,
        &dyn Fn(&str),
        &mpsc::UnboundedSender<CallCommand>,
        &mut Vec<CallUpdate>,
        &Arc<std::sync::Mutex<Vec<String>>>,
    ) -> bool
    + Send,
) -> Vec<CallUpdate> {
    let mut answer = None;
    run_meeting_share_scenario(false, |s, callbacks, commands, updates, requests| {
        let answer = answer.get_or_insert_with(|| {
            s.layout = Layout::OneToOne;
            s.is_meeting = false;
            s.negotiator.answered_incoming(false);
            s.peer_mri = Some("8:orgid:bo".into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            conference_answer_sdp(s.offered.as_ref().expect("our offer"))
        });
        let path = format!("callAgent/{}/1/call/mediaRenegotiation/", s.links.call_id());
        let offer = |direction: &str| {
            let mut callback = direct_offer(answer, direction);
            callback.path = path.clone();
            callbacks.send(callback).unwrap();
        };
        step(s, &offer, commands, updates, requests)
    })
    .await
    .0
}

fn sends_the_screen(s: &setup::DriveState) -> bool {
    s.local_video.share_line().is_some_and(|line| {
        let encodings = line.sender().parameters().encodings;
        encodings.iter().any(|encoding| encoding.active)
    })
}

/// The screen stops with the click on Hold, before the other side answers. This hold is never
/// answered, so the call goes on and the share with it.
#[tokio::test]
async fn our_hold_pauses_the_direct_share_until_it_fails() {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, _, commands, updates, _| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                assert!(sends_the_screen(s));
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 2;
            }
            2 if s.same_peer.is_some() => {
                assert!(!s.local_hold, "nobody answered yet");
                assert!(s.local_video.share_live(), "the share is only paused");
                assert!(!sends_the_screen(s));
                s.same_peer_deadline = None;
                s.same_peer_grace_until = Some(Instant::now());
                phase = 3;
            }
            3 if updates.contains(&CallUpdate::Notice(HOLD_CHANGE_FAILED_NOTICE.into())) => {
                // This pass undid the hold; the next one lets the share continue.
                phase = 4;
            }
            4 => {
                assert!(s.local_video.share_live());
                assert!(sends_the_screen(s));
                assert!(!updates.contains(&CallUpdate::LocalShare(None)));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// The computer sound of the share follows the share: silent with the click on Hold, on again when
/// nobody answers the hold. A mute alone leaves it on.
#[tokio::test]
async fn our_hold_silences_the_computer_sound_until_it_fails() {
    let sound_on = |s: &setup::DriveState| {
        let audio = s.software_audio.as_ref().expect("computer sound");
        assert!(audio.plan.computer_sound);
        audio.track.enabled()
    };
    let sound_starts = |updates: &[CallUpdate]| {
        let started = |update: &&CallUpdate| **update == CallUpdate::ShareSound(true);
        updates.iter().filter(started).count()
    };
    let mut starts = 0;
    let mut phase = 0u8;
    run_direct_share_scenario(|s, _, commands, updates, _| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                commands.send(CallCommand::SetShareSound(true)).unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() && s.software_audio.is_some() => {
                s.muted = true;
                phase = 2;
            }
            2 => {
                assert!(sound_on(s), "a mute is only for the microphone");
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 3;
            }
            3 if s.same_peer.is_some() => {
                assert!(!sound_on(s), "the hold is on its way");
                // Switched off and on again: a new track in the same hold.
                commands.send(CallCommand::SetShareSound(false)).unwrap();
                commands.send(CallCommand::SetShareSound(true)).unwrap();
                phase = 4;
            }
            4 if updates.contains(&CallUpdate::ShareSound(false)) && s.software_audio.is_some() => {
                assert!(!sound_on(s), "a new track during the hold");
                starts = sound_starts(updates);
                commands
                    .send(CallCommand::SelectInput(DeviceChoice::Device(
                        "other".into(),
                    )))
                    .unwrap();
                phase = 5;
            }
            5 if sound_starts(updates) > starts => {
                assert!(!sound_on(s), "restarted for another microphone");
                s.same_peer_deadline = None;
                s.same_peer_grace_until = Some(Instant::now());
                phase = 6;
            }
            6 if updates.contains(&CallUpdate::Notice(HOLD_CHANGE_FAILED_NOTICE.into())) => {
                phase = 7;
            }
            7 => {
                assert!(s.muted && sound_on(s));
                s.local_hold = true;
                phase = 8;
            }
            8 => {
                assert!(!sound_on(s), "on hold");
                s.local_hold = false;
                phase = 9;
            }
            9 => {
                assert!(sound_on(s), "resumed");
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// A user pause keeps the share live and tells the call it is paused. Resume lets it go on.
/// Hold pause is a different path: it stops the encodings, this one does not.
#[tokio::test]
async fn a_user_pause_freezes_the_share_and_reports_it() {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, _, commands, updates, _| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                assert!(sends_the_screen(s));
                commands.send(CallCommand::PauseShare(true)).unwrap();
                phase = 2;
            }
            2 if updates.contains(&CallUpdate::SharePaused(true)) => {
                assert!(s.local_video.share_frozen());
                assert!(s.local_video.share_live(), "the share stays live");
                assert!(sends_the_screen(s), "pause keeps the last picture going");
                commands.send(CallCommand::PauseShare(false)).unwrap();
                phase = 3;
            }
            3 if updates.contains(&CallUpdate::SharePaused(false)) => {
                assert!(!s.local_video.share_frozen());
                assert!(s.local_video.share_live());
                assert!(sends_the_screen(s));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// Ends the running offer as if nobody had answered it.
fn let_the_offer_expire(s: &mut setup::DriveState) {
    s.same_peer_deadline = None;
    s.same_peer_grace_until = Some(Instant::now());
}

fn change_in_flight(s: &setup::DriveState) -> Option<&Change> {
    s.same_peer.as_ref().map(|pending| &pending.change)
}

/// A click on Hold while our camera start is not answered yet. `resumed` takes it back.
async fn hold_during_a_camera_start(resumed: bool) {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, _, commands, updates, _| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                commands.send(CallCommand::SetCamera(true)).unwrap();
                phase = 1;
            }
            1 if change_in_flight(s) == Some(&Change::Camera(true)) => {
                assert!(sends_the_screen(s) && s.local_video.camera_on());
                commands.send(CallCommand::Hold(true)).unwrap();
                // Wakes the loop once more after the hold.
                commands.send(CallCommand::SetCamera(true)).unwrap();
                phase = 2;
            }
            2 if updates.iter().any(|update| {
                matches!(update, CallUpdate::Notice(text)
                    if text == ON_HOLD_NOTICE || text == CHANGE_RUNNING_NOTICE)
            }) =>
            {
                assert!(!sends_the_screen(s), "the hold waits");
                assert!(!s.local_video.camera_on());
                assert!(updates.contains(&CallUpdate::Notice(ON_HOLD_NOTICE.into())));
                assert_eq!(change_in_flight(s), Some(&Change::Camera(true)));
                if resumed {
                    commands.send(CallCommand::Hold(false)).unwrap();
                }
                phase = 3;
            }
            3 if resumed != s.hold_asked() => {
                let_the_offer_expire(s);
                phase = 4;
            }
            4 if s.same_peer_grace_until.is_none() => {
                assert!(!resumed || !s.hold_asked(), "the hold was taken back");
                if resumed && change_in_flight(s) == Some(&Change::Camera(false)) {
                    // The camera stays off, and the other side has to know.
                    assert!(s.local_video.share_live() && sends_the_screen(s));
                    return true;
                }
                if matches!(change_in_flight(s), Some(Change::Hold { .. })) {
                    assert!(!sends_the_screen(s));
                    return !resumed;
                }
            }
            _ => {}
        }
        false
    })
    .await;
}

#[tokio::test]
async fn a_hold_during_a_camera_start_waits_and_goes_out() {
    hold_during_a_camera_start(false).await;
}

#[tokio::test]
async fn a_resume_cancels_a_hold_that_still_waits() {
    hold_during_a_camera_start(true).await;
}

fn make_direct(s: &mut setup::DriveState) {
    s.layout = Layout::OneToOne;
    s.is_meeting = false;
    s.negotiator.answered_incoming(false);
    s.media_links
        .insert("mediaRenegotiation".into(), OFFER.into());
}

/// The hangup comes while the request of the hold runs, which never finishes.
#[tokio::test]
async fn a_hangup_does_not_wait_for_the_hold_request() {
    let tab = MeetingTab {
        stuck_offers: true,
        ..Default::default()
    };
    run_meeting_share_scenario_with_tab(false, tab, |s, _, commands, _, _| {
        make_direct(s);
        commands.send(CallCommand::Hold(true)).unwrap();
        // The scenario hangs up once the request is out.
        true
    })
    .await;
}

/// An unanswered hold would keep the ICE restart from running until the call ends.
#[tokio::test]
async fn a_hold_waits_for_the_reconnect() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, _, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                queue_connections(
                    &mut s.current,
                    &[
                        PeerConnectionState::Connected,
                        PeerConnectionState::Disconnected,
                    ],
                );
                phase = 1;
            }
            1 if s.reconnect_deadline.is_some() => {
                commands.send(CallCommand::Hold(true)).unwrap();
                // Wakes the loop once more after the hold.
                commands.send(CallCommand::SetCamera(true)).unwrap();
                phase = 2;
            }
            2 if updates.contains(&CallUpdate::Notice(ON_HOLD_NOTICE.into())) => {
                assert_eq!(change_in_flight(s), None);
                assert_eq!(s.hold_requested, Some(true));
                queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
                phase = 3;
            }
            3 => return matches!(change_in_flight(s), Some(Change::Hold { .. })),
            _ => {}
        }
        false
    })
    .await;
}

/// Hold and Resume while a new peer is set up, then the camera on again: it stays on.
#[tokio::test]
async fn a_cancelled_hold_keeps_a_camera_that_was_turned_on_again() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, _, _, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                s.hold_requested = Some(false);
                s.camera_stop_untold = true;
                assert!(s.local_video.preview_camera(&s.camera_choice).is_ok());
                assert!(s.local_video.camera_previewing());
                updates.clear();
                phase = 1;
            }
            _ if s.hold_requested.is_some() => {}
            // The camera would go off in the pass after the wish is used up.
            1..=3 => phase += 1,
            _ => {
                assert!(s.local_video.camera_previewing());
                assert!(!updates.contains(&CallUpdate::Camera(false)));
                return true;
            }
        }
        false
    })
    .await;
}

/// An offer of Teams for a new peer (`escalation`), or a later one for the same new peer.
fn offer_of_teams(
    s: &setup::DriveState,
    callbacks: &mpsc::UnboundedSender<TrouterCallback>,
    escalation: bool,
) {
    let lines = conference_answer_sdp(s.offered.as_ref().expect("our offer"));
    let mut offer = direct_offer(&lines, "sendrecv");
    let mut body: Value = serde_json::from_str(&offer.body).unwrap();
    body["mediaRenegotiation"]["mediaContent"]["escalationOccurring"] = json!(escalation);
    offer.body = body.to_string();
    offer.path = format!("callAgent/{}/1/call/mediaRenegotiation/", s.links.call_id());
    callbacks.send(offer).unwrap();
}

/// Whether the new peer has the screen before it takes over.
fn new_peer_has_the_screen(s: &setup::DriveState) -> bool {
    let screen = s.local_video.share_track().id();
    let senders = s.next.as_ref().expect("a new peer").session.peer.senders();
    senders.iter().any(|sender| {
        matches!(sender.track(), Some(MediaStreamTrack::Video(track)) if track.id() == screen)
    })
}

fn new_peer_takes_over(s: &mut setup::DriveState) {
    let next = s.next.as_mut().expect("a new peer");
    next.connected = true;
    next.retargeted = true;
}

/// Teams moves the call to a new peer while our Hold waits. Its second offer attaches the screen
/// there, before or after the click.
async fn hold_while_teams_moves_the_call(offered_before_the_click: bool) {
    let mut phase = if offered_before_the_click { 10u8 } else { 20 };
    let mut answers = 0;
    let mut shared = false;
    run_meeting_share_scenario(false, |s, callbacks, commands, _, requests| {
        if !shared {
            make_direct(s);
            commands
                .send(CallCommand::StartShare(share_source()))
                .unwrap();
            shared = true;
            return false;
        }
        let new_peer = s.next.as_ref().is_some_and(|next| next.answered.is_some());
        match phase {
            10 | 20 if s.local_video.share_live() => {
                offer_of_teams(s, callbacks, true);
                phase += 1;
            }
            11 if new_peer => {
                answers = answered(requests);
                offer_of_teams(s, callbacks, false);
                phase = 12;
            }
            12 if answered(requests) > answers => {
                assert!(new_peer_has_the_screen(s), "without a hold");
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 13;
            }
            // The click is handled in the pass before, the peers follow at the start of this one.
            13 if s.hold_requested == Some(true) => phase = 30,
            21 if new_peer => {
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 22;
            }
            22 if s.hold_requested == Some(true) => {
                answers = answered(requests);
                offer_of_teams(s, callbacks, false);
                phase = 23;
            }
            23 if answered(requests) > answers => {
                // Before the loop looks after the new peer again: the answer itself left it off.
                assert!(!new_peer_has_the_screen(s), "the answer during the hold");
                phase = 30;
            }
            30 => {
                assert!(!new_peer_has_the_screen(s), "the hold waits");
                assert!(!sends_the_screen(s));
                if offered_before_the_click {
                    commands.send(CallCommand::Hold(false)).unwrap();
                    phase = 31;
                } else {
                    new_peer_takes_over(s);
                    phase = 40;
                }
            }
            31 if !s.hold_asked() => {
                new_peer_takes_over(s);
                phase = 50;
            }
            40 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => {
                assert_eq!(s.layout, Layout::Conference);
                assert!(s.local_video.share_live() && s.local_video.has_share_line());
                assert!(!sends_the_screen(s));
                return true;
            }
            50 if s.layout == Layout::Conference => {
                assert!(s.local_video.share_live() && sends_the_screen(s), "resumed");
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

#[tokio::test]
async fn a_new_peer_does_not_get_the_screen_while_a_hold_waits() {
    hold_while_teams_moves_the_call(false).await;
}

#[tokio::test]
async fn a_new_peer_loses_the_screen_with_the_click_on_hold() {
    hold_while_teams_moves_the_call(true).await;
}

/// The computer sound could not start before. With the new peer it starts, in the middle of a hold.
#[tokio::test]
async fn sound_that_starts_with_a_new_peer_is_off_while_a_hold_waits() {
    let mut phase = 0u8;
    let mut answers = 0;
    run_meeting_share_scenario(false, |s, callbacks, commands, _, requests| {
        match phase {
            0 => {
                make_direct(s);
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                commands.send(CallCommand::SetShareSound(true)).unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() && s.software_audio.is_some() => {
                offer_of_teams(s, callbacks, true);
                phase = 2;
            }
            2 if s.next.as_ref().is_some_and(|next| next.answered.is_some()) => {
                answers = answered(requests);
                offer_of_teams(s, callbacks, false);
                phase = 3;
            }
            3 if answered(requests) > answers => {
                s.software_audio = None;
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 4;
            }
            // Sound starts with a new peer only when its remote sound is there.
            4 if s.hold_requested == Some(true)
                && s.next
                    .as_ref()
                    .is_some_and(|next| next.remote_audio.is_some()) =>
            {
                assert!(s.software_audio.is_none());
                new_peer_takes_over(s);
                phase = 5;
            }
            5 if s.layout == Layout::Conference => {
                // The hold request went out in the same pass, before the loop silences again.
                assert!(matches!(change_in_flight(s), Some(Change::Hold { .. })));
                let audio = s.software_audio.as_ref().expect("started");
                assert!(!audio.track.enabled());
                assert!(!hears_the_other_side(s), "on hold");
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// The other side accepts the offer that runs.
fn accept_the_offer(s: &setup::DriveState, callbacks: &mpsc::UnboundedSender<TrouterCallback>) {
    answer_the_offer(s, callbacks, accepting_sdp);
}

/// Back to the first call of a consult before the other side has answered the hold.
#[tokio::test]
async fn a_resume_before_the_hold_is_answered_is_sent_afterwards() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, callbacks, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 1;
            }
            1 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => {
                commands.send(CallCommand::Hold(false)).unwrap();
                phase = 2;
            }
            2 if s.hold_requested == Some(false) => {
                accept_the_offer(s, callbacks);
                phase = 3;
            }
            3 if updates.contains(&CallUpdate::Hold(HoldState::Local)) => phase = 4,
            _ => {}
        }
        if phase == 4 && change_in_flight(s) == Some(&Change::Resume) {
            assert!(s.local_hold, "until the other side answers");
            s.local_hold = false;
            return true;
        }
        false
    })
    .await;
}

/// Our camera start is accepted after the click on Hold: the camera stays off and shows as off.
#[tokio::test]
async fn an_accepted_camera_start_stays_off_while_a_hold_waits() {
    let mut phase = 0u8;
    let mut seen = 0;
    run_meeting_share_scenario(false, |s, callbacks, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                commands.send(CallCommand::SetCamera(true)).unwrap();
                phase = 1;
            }
            1 if change_in_flight(s) == Some(&Change::Camera(true)) => {
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 2;
            }
            2 if s.hold_requested == Some(true) => {
                assert!(!s.local_video.camera_on());
                seen = updates.len();
                accept_the_offer(s, callbacks);
                phase = 3;
            }
            3 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => {
                assert!(updates[seen..].contains(&CallUpdate::Camera(false)));
                assert!(!updates[seen..].contains(&CallUpdate::Camera(true)));
                assert!(!s.local_video.camera_on());
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

enum HoldEnd {
    RequestFails,
    NoAnswer,
    Accepted,
}

/// The click on Hold turned the camera off. The other side learns it from the hold, or from an
/// offer of its own when the hold fails.
async fn camera_stopped_by_a_hold(end: HoldEnd) {
    let tab = MeetingTab {
        first_offer_fails: matches!(end, HoldEnd::RequestFails),
        ..Default::default()
    };
    let mut phase = 0u8;
    run_meeting_share_scenario_with_tab(false, tab, |s, callbacks, commands, updates, _| {
        match phase {
            0 => {
                commands.send(CallCommand::SetCamera(true)).unwrap();
                phase = 1;
            }
            1 if s.local_video.camera_on() => {
                make_direct(s);
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 2;
            }
            2 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => {
                assert!(!matches!(end, HoldEnd::RequestFails));
                assert!(!s.local_video.camera_on() && s.camera_stop_untold);
                if matches!(end, HoldEnd::Accepted) {
                    accept_the_offer(s, callbacks);
                } else {
                    let_the_offer_expire(s);
                }
                phase = 3;
            }
            2 if updates.contains(&CallUpdate::Notice(HOLD_FAILED_NOTICE.into())) => phase = 3,
            3 if s.local_hold => {
                assert!(matches!(end, HoldEnd::Accepted) && !s.camera_stop_untold);
                return true;
            }
            3 if change_in_flight(s) == Some(&Change::Camera(false)) => {
                assert!(!matches!(end, HoldEnd::Accepted) && !s.camera_stop_untold);
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// The hold request fails while the next click already waits: that click counts, not the camera
/// stop that the failed hold still owes.
async fn click_during_a_failing_hold(click: CallCommand) {
    let tab = MeetingTab {
        first_offer_fails: true,
        ..Default::default()
    };
    let mut click = Some(click);
    let mut started = false;
    run_meeting_share_scenario_with_tab(false, tab, |s, _, commands, updates, _| {
        if !started {
            commands.send(CallCommand::SetCamera(true)).unwrap();
            started = true;
        } else if s.local_video.camera_on()
            && let Some(click) = click.take()
        {
            make_direct(s);
            updates.clear();
            commands.send(CallCommand::Hold(true)).unwrap();
            commands.send(click).unwrap();
        } else if let Some(change) = change_in_flight(s) {
            assert!(updates.contains(&CallUpdate::Notice(HOLD_FAILED_NOTICE.into())));
            for refused in [ON_HOLD_NOTICE, CHANGE_RUNNING_NOTICE] {
                assert!(!updates.contains(&CallUpdate::Notice(refused.into())));
            }
            match change {
                Change::Camera(true) => assert!(s.local_video.camera_on()),
                Change::Hold { .. } => assert!(s.camera_stop_untold, "still owed"),
                other => panic!("{other:?} went out first"),
            }
            return true;
        }
        false
    })
    .await;
}

#[tokio::test]
async fn a_camera_start_during_a_failing_hold_is_not_refused() {
    click_during_a_failing_hold(CallCommand::SetCamera(true)).await;
}

#[tokio::test]
async fn a_second_hold_during_a_failing_hold_still_owes_the_camera_stop() {
    click_during_a_failing_hold(CallCommand::Hold(true)).await;
}

#[tokio::test]
async fn a_failed_hold_request_still_tells_that_the_camera_is_off() {
    camera_stopped_by_a_hold(HoldEnd::RequestFails).await;
}

#[tokio::test]
async fn an_unanswered_hold_still_tells_that_the_camera_is_off() {
    camera_stopped_by_a_hold(HoldEnd::NoAnswer).await;
}

#[tokio::test]
async fn an_accepted_hold_has_told_that_the_camera_is_off() {
    camera_stopped_by_a_hold(HoldEnd::Accepted).await;
}

/// Teams moves the call to a new peer during the hold: its first answer must not carry the screen.
#[tokio::test]
async fn the_first_answer_on_a_new_peer_never_has_the_screen() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, callbacks, commands, _, _| {
        match phase {
            0 => {
                make_direct(s);
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                s.local_hold = true;
                offer_of_teams(s, callbacks, true);
                phase = 2;
            }
            // Before the loop looks after the new peer: the answer itself left it off.
            2 if s.next.as_ref().is_some_and(|next| next.answered.is_some()) => {
                assert!(!new_peer_has_the_screen(s));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// A share that libwebrtc does not let continue after Resume ends, instead of showing as live
/// while nothing arrives.
#[tokio::test]
async fn a_share_that_cannot_continue_after_our_hold_ends_with_a_notice() {
    share_that_cannot_continue(false).await;
}

/// The request that withdraws the share never finishes.
#[tokio::test]
async fn a_hangup_does_not_wait_for_a_share_that_cannot_continue() {
    share_that_cannot_continue(true).await;
}

async fn share_that_cannot_continue(stuck_offers: bool) {
    // A sender that is off and refuses changes, because the offer with it was rolled back.
    let factory = devices::shared_factory();
    let other = factory
        .create_peer_connection(RtcConfiguration::default())
        .unwrap();
    let line = add_share_line(&other, &factory).unwrap();
    LocalVideo::set_sender_active(&line.sender(), false).unwrap();
    let offer = other.create_offer(OfferOptions::default()).await.unwrap();
    other.set_local_description(offer).await.unwrap();
    rollback_offer(&other).await;
    assert!(LocalVideo::set_sender_active(&line.sender(), true).is_err());

    let mut phase = 0u8;
    let tab = MeetingTab {
        stuck_offers,
        ..Default::default()
    };
    let mut step = |s: &mut setup::DriveState,
                    commands: &mpsc::UnboundedSender<CallCommand>,
                    updates: &mut Vec<CallUpdate>| {
        match phase {
            0 => {
                make_direct(s);
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                s.local_video.add_share_line(line.clone(), None).unwrap();
                updates.clear();
                s.local_hold = true;
                phase = 2;
            }
            2 => {
                assert!(s.local_video.share_live());
                s.local_hold = false;
                phase = 3;
            }
            // The scenario hangs up once the stuck request is out. Ours goes out in the same step
            // that ends the share, so the call loop does not come by here in between.
            3 if stuck_offers => return true,
            3 if !s.local_video.share_live() => {
                assert!(updates.contains(&CallUpdate::LocalShare(None)));
                return change_in_flight(s) == Some(&Change::Share(false));
            }
            _ => {}
        }
        false
    };
    let (updates, _) =
        run_meeting_share_scenario_with_tab(false, tab, |s, _, commands, updates, _| {
            step(s, commands, updates)
        })
        .await;
    other.close();
    assert!(updates.iter().any(
        |update| matches!(update, CallUpdate::Notice(text) if text.starts_with(SHARING_START_NOTICE))
    ));
}

/// Paused for the whole hold, and on again with the end of it.
#[tokio::test]
async fn the_direct_share_continues_when_our_hold_ends() {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, _, commands, _, _| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                s.local_hold = true;
                phase = 2;
            }
            2 => {
                assert!(!sends_the_screen(s));
                s.local_hold = false;
                phase = 3;
            }
            3 => {
                assert!(s.local_video.share_live() && sends_the_screen(s));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

async fn run_meeting_share_scenario(
    listen_only: bool,
    step: impl FnMut(
        &mut setup::DriveState,
        &mpsc::UnboundedSender<TrouterCallback>,
        &mpsc::UnboundedSender<CallCommand>,
        &mut Vec<CallUpdate>,
        &Arc<std::sync::Mutex<Vec<String>>>,
    ) -> bool
    + Send,
) -> (Vec<CallUpdate>, Vec<Value>) {
    run_meeting_share_scenario_with_tab(listen_only, MeetingTab::default(), step).await
}

fn answered(requests: &Arc<std::sync::Mutex<Vec<String>>>) -> usize {
    requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.contains(MEDIA_ANSWER))
        .count()
}

/// Sound of the other person, which this harness does not receive.
fn hear_the_other_side(s: &mut setup::DriveState) {
    use libwebrtc::audio_source::native::NativeAudioSource;
    use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;

    let source = NativeAudioSource::new(AudioSourceOptions::default(), SAMPLE_RATE, 1, 100);
    s.remote_audio = Some(s.factory.create_audio_track("other-side", source));
}

fn hears_the_other_side(s: &setup::DriveState) -> bool {
    s.remote_audio.as_ref().expect("their sound").enabled()
}

fn shown_holds(updates: &[CallUpdate]) -> Vec<HoldState> {
    let hold = |update: &CallUpdate| match update {
        CallUpdate::Hold(hold) => Some(*hold),
        _ => None,
    };
    updates.iter().filter_map(hold).collect()
}

/// Hold while our camera start is not answered: the window shows it at once, so the next click is
/// a Resume, and that one takes the hold back.
#[tokio::test]
async fn a_waiting_hold_shows_at_once_and_can_be_taken_back() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, _, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                hear_the_other_side(s);
                commands.send(CallCommand::SetCamera(true)).unwrap();
                phase = 1;
            }
            1 if change_in_flight(s) == Some(&Change::Camera(true)) => {
                assert!(hears_the_other_side(s) && shown_holds(updates).is_empty());
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 2;
            }
            2 if shown_holds(updates) == [HoldState::Local] => {
                assert_eq!(change_in_flight(s), Some(&Change::Camera(true)));
                assert!(!hears_the_other_side(s));
                commands.send(CallCommand::Hold(false)).unwrap();
                phase = 3;
            }
            3 if shown_holds(updates) == [HoldState::Local, HoldState::Active] => {
                assert_eq!(change_in_flight(s), Some(&Change::Camera(true)));
                assert!(hears_the_other_side(s));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// Nobody answers the hold: it shows from the click until it fails.
#[tokio::test]
async fn a_hold_that_fails_shows_until_then() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, _, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                hear_the_other_side(s);
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 1;
            }
            1 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => phase = 2,
            2 if shown_holds(updates) == [HoldState::Local] => {
                assert!(!s.local_hold && !hears_the_other_side(s));
                let_the_offer_expire(s);
                phase = 3;
            }
            3 if shown_holds(updates) == [HoldState::Local, HoldState::Active] => {
                assert!(updates.contains(&CallUpdate::Notice(HOLD_CHANGE_FAILED_NOTICE.into())));
                assert!(hears_the_other_side(s));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

fn answer_the_offer(
    s: &setup::DriveState,
    callbacks: &mpsc::UnboundedSender<TrouterCallback>,
    answer: impl Fn(&str) -> String,
) {
    let pending = s.same_peer.as_ref().expect("an offer runs");
    let tag = pending.reply_tags.first().map_or("1", String::as_str);
    callbacks
        .send(TrouterCallback {
            request_id: 0,
            content_encoding: None,
            path: format!("callAgent/{}/{tag}/call/mediaAnswer/", s.links.call_id()),
            body: json!({"mediaAnswer": {
                "mediaContent": {"blob": answer(&pending.signaled.sdp)},
                "links": {}
            }})
            .to_string(),
        })
        .unwrap();
}

/// During our hold the other side sends an inactive offer. Only its answer to our Resume says
/// whether it mirrored our hold or holds the call too.
#[tokio::test]
async fn after_our_resume_the_answer_says_whether_the_other_side_holds() {
    for both_hold in [false, true] {
        let mut phase = 0u8;
        let mut seen = 0;
        run_meeting_share_scenario(false, |s, callbacks, commands, updates, requests| {
            match phase {
                0 => {
                    make_direct(s);
                    commands.send(CallCommand::Hold(true)).unwrap();
                    phase = 1;
                }
                1 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => {
                    accept_the_offer(s, callbacks);
                    phase = 2;
                }
                2 if s.local_hold => {
                    let ours = conference_answer_sdp(s.offered.as_ref().expect("our offer"));
                    let mut offer = direct_offer(&crate::hold::all_inactive(&ours), "inactive");
                    offer.path =
                        format!("callAgent/{}/1/call/mediaRenegotiation/", s.links.call_id());
                    callbacks.send(offer).unwrap();
                    phase = 3;
                }
                3 if answered(requests) == 1 => {
                    assert!(s.remote_hold, "the offer alone looks like a hold");
                    commands.send(CallCommand::Hold(false)).unwrap();
                    phase = 4;
                }
                4 if change_in_flight(s) == Some(&Change::Resume) => {
                    seen = updates.len();
                    answer_the_offer(s, callbacks, |offer| {
                        let accepted = accepting_sdp(offer);
                        if both_hold {
                            crate::hold::all_inactive(&accepted)
                        } else {
                            accepted
                        }
                    });
                    phase = 5;
                }
                5 if !s.local_hold => {
                    let shown: Vec<_> = updates[seen..]
                        .iter()
                        .filter_map(|update| match update {
                            CallUpdate::Hold(hold) => Some(*hold),
                            _ => None,
                        })
                        .collect();
                    let expected = if both_hold {
                        HoldState::Remote
                    } else {
                        HoldState::Active
                    };
                    assert_eq!(shown, [expected]);
                    return true;
                }
                _ => {}
            }
            false
        })
        .await;
    }
}

#[tokio::test]
async fn direct_hold_for_switch_keeps_local_isolation_until_resumed() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, _, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                s.remote_set = true;
                commands.send(CallCommand::HoldForSwitch).unwrap();
                phase = 1;
            }
            1 if updates.contains(&CallUpdate::HeldForSwitch) => {
                assert!(s.switch_held);
                assert!(updates.contains(&CallUpdate::Hold(HoldState::Local)));
                // Simulate a failed/rejected signaling hold offer leaving local_hold false.
                s.hold_requested = None;
                s.same_peer = None;
                s.local_hold = false;
                updates.clear();
                phase = 2;
            }
            2 => {
                // Local isolation stays on despite local_hold being false.
                assert!(s.switch_held);
                assert!(!updates.contains(&CallUpdate::Hold(HoldState::Active)));
                commands.send(CallCommand::Hold(false)).unwrap();
                phase = 3;
            }
            3 if !s.switch_held => {
                assert!(updates.contains(&CallUpdate::Hold(HoldState::Active)));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// After a direct switch-hold offer fails, `sync_direct_hold` defers `SetCamera(false)` to tell
/// the remote side the camera is off. That stop-only offer must run while `switch_held` keeps
/// local audio isolation intact.
#[tokio::test]
async fn direct_switch_hold_allows_camera_stop_fallback_offer() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, _, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                commands.send(CallCommand::HoldForSwitch).unwrap();
                phase = 1;
            }
            1 if updates.contains(&CallUpdate::HeldForSwitch) => {
                // Simulate a failed switch-hold offer leaving local_hold false while the
                // camera stop notification is still owed to the remote peer.
                s.hold_requested = None;
                s.same_peer = None;
                s.local_hold = false;
                s.camera_stop_untold = true;
                updates.clear();
                phase = 2;
            }
            2 if change_in_flight(s) == Some(&Change::Camera(false)) => {
                assert!(!s.camera_stop_untold);
                assert!(s.switch_held);
                assert!(!s.track.enabled(), "the parked call stays silent");
                assert!(!updates.contains(&CallUpdate::Notice(ON_HOLD_NOTICE.into())));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// The user resumes the call and switches to another one before the resume is answered.
#[tokio::test]
async fn a_late_resume_answer_does_not_open_a_call_parked_for_a_switch() {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, callbacks, commands, updates, _| {
        match phase {
            0 => {
                make_direct(s);
                commands
                    .send(CallCommand::Mute(MuteCommand::Unmute))
                    .unwrap();
                phase = 1;
            }
            1 if s.track.enabled() => {
                commands.send(CallCommand::Hold(true)).unwrap();
                phase = 2;
            }
            2 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => {
                accept_the_offer(s, callbacks);
                phase = 3;
            }
            3 if s.local_hold && s.same_peer.is_none() => {
                commands.send(CallCommand::Hold(false)).unwrap();
                phase = 4;
            }
            4 if change_in_flight(s) == Some(&Change::Resume) => {
                commands.send(CallCommand::HoldForSwitch).unwrap();
                phase = 5;
            }
            5 if updates.contains(&CallUpdate::HeldForSwitch) => {
                assert!(!s.track.enabled());
                accept_the_offer(s, callbacks);
                phase = 6;
            }
            6 if !s.local_hold => {
                assert!(!s.track.enabled(), "the parked call stays silent");
                assert!(s.switch_held);
                // A mute and an unmute of the parked call do not open it either.
                commands
                    .send(CallCommand::Mute(MuteCommand::Unmute))
                    .unwrap();
                phase = 7;
            }
            7 if matches!(change_in_flight(s), Some(Change::Hold { .. })) => {
                assert!(!s.track.enabled());
                accept_the_offer(s, callbacks);
                phase = 8;
            }
            8 if s.local_hold => {
                assert!(!s.track.enabled());
                assert!(!s.switch_held, "the accepted hold took over");
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

#[tokio::test]
async fn direct_hold_for_switch_cancel_before_remote_set_clears_hold() {
    hold_and_resume_before_remote_set(CallCommand::HoldForSwitch).await;
}

#[tokio::test]
async fn direct_hold_before_remote_set_waits_until_it_is_resumed() {
    hold_and_resume_before_remote_set(CallCommand::Hold(true)).await;
}

async fn hold_and_resume_before_remote_set(hold: CallCommand) {
    let for_switch = matches!(hold, CallCommand::HoldForSwitch);
    let mut hold = Some(hold);
    let _tap_lock = crate::transcript_tap::share_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::default());
    let session = Session::with_transport(
        tab,
        SessionConfig {
            native_http: false,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let (engine, _events, _stop) = CallEngine::with_endpoint(
        session.clone(),
        session,
        EngineConfig::default(),
        crate::signaling::SelfIdentity {
            object_id: "local".into(),
            display_name: "Demo".into(),
        },
        endpoint("before"),
        Liveness::default(),
        None,
        crate::signaling::EPCONV_URL,
    );
    let options = CallOptions {
        audio: AudioMode::Silence,
        video: VideoMode::Pattern,
        relay_host: "127.0.0.1".into(),
        reconnect_window: Duration::from_secs(120),
        data_channel: false,
        trace: false,
        ..Default::default()
    };
    let plan = Plan::Outgoing(CallSpec::Meeting(MeetingTarget {
        thread_id: "demo".into(),
        message_id: None,
        tenant_id: "tenant".into(),
        organizer_id: "organizer".into(),
        meeting_data: None,
    }));
    let (mut handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut phase = 0u8;
    let mut finished = false;
    let mut updates = Vec::new();
    let commands = handle.commands.clone();
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        while let Ok(update) = handle.updates.try_recv() {
            updates.push(update);
        }
        if finished {
            return;
        }
        match phase {
            0 => {
                make_direct(s);
                s.remote_set = false;
                commands.send(hold.take().unwrap()).unwrap();
                // Handled after the hold, so its answer shows that the hold is through.
                commands.send(CallCommand::Mute(MuteCommand::Mute)).unwrap();
                phase = 1;
            }
            1 if updates
                .iter()
                .any(|update| matches!(update, CallUpdate::Muted(true))) =>
            {
                assert!(!s.remote_set);
                assert_eq!(s.switch_held, for_switch);
                assert_eq!(updates.contains(&CallUpdate::HeldForSwitch), for_switch);
                assert!(!updates.contains(&CallUpdate::Hold(HoldState::Active)));
                assert_eq!(s.hold_requested, Some(true));
                commands.send(CallCommand::Hold(false)).unwrap();
                phase = 2;
            }
            2 if updates.contains(&CallUpdate::Hold(HoldState::Active)) => {
                assert!(!s.remote_set);
                assert_eq!(s.hold_requested, None);
                assert!(!s.switch_held);
                finished = true;
                let _ = commands.send(CallCommand::Hangup);
            }
            _ => {}
        }
    };
    let result = timeout(
        Duration::from_secs(15),
        drive(
            &engine.inner,
            &options,
            &timeline,
            &Arc::default(),
            plan,
            &mut live,
            &mut control,
            &mut state,
            &mut report,
            before_tick,
        ),
    )
    .await;
    for peer in &live.peers {
        peer.close();
    }
    if let Some(broker) = live.broker {
        broker.abort();
    }
    assert!(matches!(result, Ok(Ok(()))) && finished, "{result:?}");
}
