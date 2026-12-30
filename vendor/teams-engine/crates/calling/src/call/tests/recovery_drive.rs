//! Exercise the real drive loop and SDP stack. Only the Teams tab and transport
//! state notifications are scripted; no account, camera or microphone is used.
use super::*;
use chatsvc::{Liveness, TrouterEndpoint};
use serde_json::json;
use session::{App, BoxFuture, Diagnosis, OpenedTab, SessionConfig, TabChannel, Transport};

const LEG: &str = "https://teams.microsoft.com/original";
const NEXT_LEG: &str = "https://teams.microsoft.com/successor";
const NEW_CONTROL: &str = "https://teams.microsoft.com/new-control";
const NOTIFY: &str = "https://teams.microsoft.com/notify";
const PUBLISH: &str = "https://teams.microsoft.com/publish";
const ENDPOINT_STATE: &str = "https://teams.microsoft.com/endpoint-state";
const OFFER: &str = "https://teams.microsoft.com/offer";

#[derive(Default)]
pub(super) struct MeetingTab {
    requests: Arc<std::sync::Mutex<Vec<String>>>,
    missed_mute: bool,
    stall_offers: bool,
    fail_hold_offers: bool,
    /// `meetingDetails` of the join answer.
    meeting_details: serde_json::Value,
    /// Runs once while Teams answers the recording consent.
    pub(super) during_consent: DuringConsent,
    /// The roster Teams sends after the address of the app changed.
    pub(super) missed_roster: Option<serde_json::Value>,
}

pub(super) type DuringConsent = Arc<std::sync::Mutex<Option<Box<dyn FnOnce() + Send>>>>;

impl MeetingTab {
    pub(super) fn with_details(meeting_details: serde_json::Value) -> Self {
        Self {
            meeting_details,
            ..Default::default()
        }
    }

    /// Whether the call told Teams that the microphone is on. It tells Teams in the background.
    pub(super) async fn heard_unmute(&self) -> bool {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let requests = self.requests.lock().unwrap();
        requests
            .iter()
            .any(|r| r.contains(ENDPOINT_STATE) && r.contains(r#"isMuted\":false"#))
    }
}

impl Transport for MeetingTab {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(&self, _: App, _: bool) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let requests = self.requests.clone();
        let missed_mute = self.missed_mute;
        let stall_offers = self.stall_offers;
        let fail_hold_offers = self.fail_hold_offers;
        let meeting_details = self.meeting_details.clone();
        let during_consent = self.during_consent.clone();
        let missed_roster = self.missed_roster.clone();
        Box::pin(async move {
            let TabChannel {
                control,
                mut commands,
                ..
            } = TabChannel::new(false);
            tokio::spawn(async move {
                let mut snapshots = 0;
                while let Some(command) = commands.recv().await {
                    let script = command.params["expression"].as_str().unwrap_or_default();
                    let hold_offer = script.contains(OFFER)
                        && (script.contains("\"callModalities\":[]")
                            || script.contains("\\\"callModalities\\\":[]"));
                    if fail_hold_offers && hold_offer {
                        requests.lock().unwrap().push(script.to_owned());
                        command.respond(Ok(
                            json!({"result":{"value":{"results":[{"status":403,"body":{}}]}}}),
                        ));
                        continue;
                    }
                    if stall_offers
                        && script.contains(OFFER)
                        && (script.contains("\"callModalities\":[]")
                            || script.contains("\\\"callModalities\\\":[]"))
                    {
                        requests.lock().unwrap().push(script.to_owned());
                        std::future::pending::<()>().await;
                    }
                    let body = if script.contains("/trap/tokens") {
                        json!({"tokens":[{"username":"demo","password":"demo"}],"expires":3600})
                    } else if script.contains("/epconv") {
                        json!({
                            "conversationController":"https://teams.microsoft.com/join",
                            "links":{"notificationLinks":NOTIFY,"updateEndpointState":ENDPOINT_STATE,"publishState":PUBLISH},
                            "meetingDetails":meeting_details,
                            "roster":{"sequenceNumber":1,"participants":{"gone":{"state":"active"}}}
                        })
                    } else if script.contains(NOTIFY) {
                        snapshots += 1;
                        if let Some(roster) = &missed_roster {
                            json!({"roster":roster})
                        } else if missed_mute && snapshots <= 2 {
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
                    if script.contains("consentToRecording")
                        && let Some(run) = during_consent.lock().unwrap().take()
                    {
                        run();
                    }
                    requests.lock().unwrap().push(script.to_owned());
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

pub(super) fn endpoint(route: &str) -> TrouterEndpoint {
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

fn queue_answer(
    callbacks: &mut mpsc::UnboundedReceiver<TrouterCallback>,
    call_id: &str,
    next: &NextPeer,
) -> String {
    // Echo the negotiated codecs without the sender's own stream IDs or
    // candidates. The test controls which peer connects first.
    let answer = next
        .offered
        .as_ref()
        .unwrap()
        .signaled
        .sdp
        .lines()
        .filter(|line| {
            !line.starts_with("a=msid:")
                && !line.starts_with("a=ssrc")
                && !line.starts_with("a=x-ssrc-range:")
        })
        .map(|line| format!("{line}\r\n"))
        .collect::<String>()
        .replace("setup:actpass", "setup:active")
        .replace("a=recvonly", "a=inactive");
    let (tx, rx) = mpsc::unbounded_channel();
    *callbacks = rx;
    tx.send(TrouterCallback {
        request_id: 1,
        content_encoding: None,
        path: format!(
            "callAgent/{call_id}/{}/call/mediaAnswer/",
            next.reply_tags[0]
        ),
        body: json!({"mediaAnswer":{"mediaContent":{"blob":answer,"fromMixer":true},
            "links":if next.recovery {json!({"callLeg":NEXT_LEG})} else {json!({})}}})
        .to_string(),
    })
    .unwrap();
    if !next.recovery {
        return answer;
    }
    // A superseded answer on this same peer must not consume the live tag.
    tx.send(TrouterCallback {
        request_id: 4,
        content_encoding: None,
        path: format!("callAgent/{call_id}/obsolete/call/mediaAcknowledgement/"),
        body: json!({"mediaAcknowledgement":{"links":{"callLeg":OFFER}}}).to_string(),
    })
    .unwrap();
    tx.send(TrouterCallback {
        request_id: 2,
        content_encoding: None,
        path: format!("callAgent/{call_id}/live/call/mediaAcknowledgement/"),
        body: json!({"mediaAcknowledgement":{"links":{"mediaRenegotiation":NEW_CONTROL}}})
            .to_string(),
    })
    .unwrap();
    answer
}

#[derive(Clone, Copy, PartialEq)]
enum Outcome {
    ParkedShareSound,
    Escalate,
    MissedMute,
    Promote,
    RecoveredBeforeOffer,
    LateReplacement,
    OriginalRecovered,
    ReplacementFailed,
    Timeout,
}

pub(super) async fn demo_engine(tab: Arc<MeetingTab>) -> (CallEngine, impl Sized, impl Sized) {
    let session = Session::with_transport(
        tab,
        SessionConfig {
            native_http: false,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    CallEngine::with_endpoint(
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
    )
}

pub(super) fn demo_options() -> CallOptions {
    CallOptions {
        audio: AudioMode::Silence,
        video: VideoMode::Off,
        relay_host: "127.0.0.1".into(),
        // The parallel SDP tests use the same native WebRTC thread. A slow
        // offer can time out there; leave room for drive's real retry.
        reconnect_window: Duration::from_secs(120),
        data_channel: false,
        trace: false,
        ..Default::default()
    }
}

pub(super) fn demo_meeting() -> Plan {
    Plan::Outgoing(CallSpec::Meeting(MeetingTarget {
        thread_id: "demo".into(),
        message_id: None,
        tenant_id: "tenant".into(),
        organizer_id: "organizer".into(),
        meeting_data: None,
    }))
}

async fn run_meeting(outcome: Outcome) {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
    let tab = Arc::new(MeetingTab {
        missed_mute: outcome == Outcome::MissedMute,
        ..Default::default()
    });
    let (engine, _events, _stop) = demo_engine(tab.clone()).await;
    let mut diagnostics = engine.subscribe_recovery();
    let options = demo_options();
    let plan = demo_meeting();
    let (mut handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut sent_answer = None;
    let mut connected = false;
    let mut periodic = false;
    let mut finished = false;
    let mut deadline = None;
    let mut retrying = false;
    let mut stale_original = false;
    let mut delayed_ack = false;
    let mut retry_started = None;
    let before_tick = |s: &mut setup::DriveState, state: &CallState, _: &mut CallControl| {
        if finished {
            assert!(
                outcome != Outcome::LateReplacement,
                "expired recovery continued"
            );
            return;
        }
        if outcome == Outcome::ParkedShareSound {
            if !started {
                started = true;
                s.local_hold = true;
                s.share_sound_wanted = false;
                handle
                    .commands
                    .send(CallCommand::SetShareSound(true))
                    .unwrap();
            }
            assert!(!s.share_sound_wanted);
            while let Ok(update) = handle.updates.try_recv() {
                if matches!(update, CallUpdate::Notice(text) if text == ON_HOLD_NOTICE) {
                    finished = true;
                    handle.commands.send(CallCommand::Hangup).unwrap();
                    break;
                }
            }
            return;
        }
        if !started {
            // Start at an accepted mixer meeting and interrupt the active peer.
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(outcome != Outcome::Escalate);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            if outcome == Outcome::RecoveredBeforeOffer {
                queue_connections(
                    &mut s.current,
                    &[PeerConnectionState::Connected, PeerConnectionState::Failed],
                );
            } else {
                queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            }
            if outcome == Outcome::Escalate {
                let (tx, rx) = mpsc::unbounded_channel();
                s.callbacks = rx;
                tx.send(TrouterCallback {
                    request_id: 0,
                    content_encoding: None,
                    path: format!("callAgent/{}/mixer/call/acceptance/", s.links.call_id()),
                    body: json!({"callAcceptance":{"mediaContent":{"blob":"","fromMixer":true},
                        "links":{"callLeg":NEXT_LEG,"mediaRenegotiation":OFFER}}})
                    .to_string(),
                })
                .unwrap();
                return;
            }
            engine.inner.announce_endpoint(endpoint("after"));
            return;
        }
        if outcome == Outcome::Escalate {
            if let Some(next) = &mut s.next {
                assert!(!next.recovery);
                if sent_answer.is_none() {
                    sent_answer = Some(queue_answer(&mut s.callbacks, s.links.call_id(), next));
                } else if s.callbacks.is_empty() && !connected {
                    connected = true;
                    queue_connections(&mut next.session, &[PeerConnectionState::Connected]);
                }
            } else if connected {
                assert_eq!(s.keep_alive_link.as_deref(), Some(NEXT_LEG));
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
            return;
        }
        if outcome == Outcome::MissedMute {
            assert!(s.next.is_none() && s.reconnect_deadline.is_none());
            while let Ok(detail) = diagnostics.try_recv() {
                if detail == "no roster snapshot, retrying conversation once" {
                    retry_started = Some(Instant::now());
                    s.keep_alive_at = Some(Instant::now());
                }
            }
            if let Some(start) = retry_started {
                assert!(
                    start.elapsed() < Duration::from_secs(10),
                    "missed roster retry"
                );
            }
            if s.roster
                .members()
                .iter()
                .any(|m| m.mri == "gone" && m.muted)
            {
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
            return;
        }
        if outcome == Outcome::RecoveredBeforeOffer {
            assert!(s.next.is_none());
            if matches!(state, CallState::Reconnecting { .. }) {
                assert!(s.restart_requested);
                deadline = s.reconnect_deadline;
                // Delay the notification until after the restart wake.
                s.current.scripted_state = Some(PeerConnectionState::Connected);
            } else if deadline.is_some() {
                assert!(matches!(state, CallState::Connected { .. }));
                assert!(!s.restart_requested && !s.restart_attempted);
                assert!(s.reconnect_deadline.is_none());
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
            return;
        }
        if deadline.is_none()
            && matches!(state, CallState::Connected { .. })
            && s.current.connected()
        {
            queue_connections(&mut s.current, &[PeerConnectionState::Failed]);
        }
        if let Some(next) = &mut s.next {
            assert!(next.recovery);
            assert!(matches!(state, CallState::Reconnecting { .. }));
            assert_eq!(
                *deadline.get_or_insert(s.reconnect_deadline.unwrap()),
                s.reconnect_deadline.unwrap()
            );
            if outcome == Outcome::LateReplacement && next.connected {
                // The connection event won select! just as the window expired.
                s.reconnect_deadline = Some(Instant::now());
                finished = true;
                return;
            }
            if outcome == Outcome::Timeout {
                if retrying {
                    assert!(next.offered.is_some());
                    assert_eq!(
                        tab.requests
                            .lock()
                            .unwrap()
                            .iter()
                            .filter(|r| r.contains(OFFER) && r.contains("newOffer"))
                            .count(),
                        2
                    );
                    finished = true;
                    handle.commands.send(CallCommand::Hangup).unwrap();
                    return;
                }
                s.portal_pending = Some(ShareKind::Window);
                s.share_pending = Some(ShareSource {
                    id: 7,
                    kind: ShareKind::Screen,
                    title: "demo".into(),
                });
                next.deadline = Some(Instant::now());
                return;
            }
            if sent_answer.is_none() {
                next.deadline = deadline;
                // A second, rejected answer must not consume the first one's callback.
                s.current.note_answer(Some("live".into()), &Ok(json!({})));
                s.current.note_answer(
                    Some("rejected".into()),
                    &Err(Error::Signaling("mediaAnswer rejected".into())),
                );
                sent_answer = Some(queue_answer(&mut s.callbacks, s.links.call_id(), next));
            }
            if next.recovery_answer.is_some()
                && s.callbacks.is_empty()
                && !connected
                // A retried link refresh may already have replaced joined-1.
                // Only Promote asserts the exact adoption/keep-alive sequence.
                && s.roster.members().iter().any(|m| {
                    m.mri == "joined-1" || (outcome != Outcome::Promote && m.mri.starts_with("joined-"))
                })
            {
                assert_eq!(next.recovery_answer, sent_answer);
                assert_eq!(s.media_links["callLeg"], LEG);
                assert_eq!(s.media_links["mediaRenegotiation"], NEW_CONTROL);
                assert!(!next.leg_links.contains_key("mediaRenegotiation"));
                assert_eq!(s.roster.members().len(), 1);
                if !stale_original {
                    stale_original = true;
                    queue_connections(
                        &mut s.current,
                        &[PeerConnectionState::Connected, PeerConnectionState::Failed],
                    );
                    return;
                }
                if !s.current.events.is_empty() {
                    return;
                }
                connected = true;
                if outcome == Outcome::Promote {
                    s.current.answer_ack = Some("late".into());
                }
                if outcome == Outcome::ReplacementFailed {
                    queue_connections(
                        &mut next.session,
                        &[PeerConnectionState::Connected, PeerConnectionState::Failed],
                    );
                    return;
                }
                let peer = if matches!(outcome, Outcome::Promote | Outcome::LateReplacement) {
                    &mut next.session
                } else {
                    &mut s.current
                };
                queue_connections(peer, &[PeerConnectionState::Connected]);
            }
            return;
        }
        if outcome == Outcome::Timeout && deadline.is_some() {
            assert_eq!(s.reconnect_deadline, deadline);
            if retrying {
                return;
            }
            assert!(s.restart_at.is_some_and(|t| t < deadline.unwrap()));
            assert_eq!(s.share_pending.take().unwrap().id, 7);
            assert_eq!(s.portal_pending.take(), Some(ShareKind::Window));
            retrying = true;
            return;
        } else if outcome == Outcome::ReplacementFailed && connected {
            assert_eq!(s.reconnect_deadline, deadline);
            assert!(s.restart_at.is_some());
            assert_eq!(s.keep_alive_link.as_deref(), Some(LEG));
        } else if connected {
            assert!(matches!(state, CallState::Connected { .. }));
            assert!(s.reconnect_deadline.is_none());
            assert_eq!(s.media_links["mediaRenegotiation"], NEW_CONTROL);
            if outcome == Outcome::Promote {
                assert_eq!(s.keep_alive_link.as_deref(), Some(NEXT_LEG));
                if !delayed_ack {
                    delayed_ack = true;
                    let (tx, rx) = mpsc::unbounded_channel();
                    s.callbacks = rx;
                    tx.send(TrouterCallback {
                        request_id: 3,
                        content_encoding: None,
                        path: format!(
                            "callAgent/{}/late/call/mediaAcknowledgement/",
                            s.links.call_id()
                        ),
                        body: json!({"mediaAcknowledgement":{"links":{
                            "callLeg":LEG,"mediaRenegotiation":OFFER
                        }}})
                        .to_string(),
                    })
                    .unwrap();
                    return;
                }
                // Leg adoption must repair the new leg before a periodic
                // keep-alive renews the same conversation again.
                if !periodic && s.roster.members().iter().any(|m| m.mri == "joined-2") {
                    periodic = true;
                    s.keep_alive_at = Some(Instant::now());
                }
                if !s.roster.members().iter().any(|m| m.mri == "joined-3") {
                    return;
                }
                assert!(s.callbacks.is_empty());
            } else {
                assert_eq!(s.keep_alive_link.as_deref(), Some(LEG));
            }
        } else {
            return;
        }
        finished = true;
        handle.commands.send(CallCommand::Hangup).unwrap();
    };
    let result = timeout(
        Duration::from_secs(150),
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
    if outcome == Outcome::LateReplacement {
        assert_eq!(
            state,
            CallState::Ended {
                reason: crate::state::EndReason::Dropped
            }
        );
        assert_eq!(live.peers.len(), 2);
        assert_ne!(
            live.peers[0].connection_state(),
            PeerConnectionState::Closed
        );
    } else if outcome == Outcome::RecoveredBeforeOffer {
        assert!(report.peer_connected_ms.is_some());
        assert_eq!(live.peers.len(), 1);
        assert!(
            !tab.requests
                .lock()
                .unwrap()
                .iter()
                .any(|r| r.contains("newOffer"))
        );
    } else if matches!(outcome, Outcome::MissedMute | Outcome::ParkedShareSound) {
        assert_eq!(live.peers.len(), 1);
    } else if finished {
        assert_eq!(live.peers.len(), if retrying { 3 } else { 2 });
        let closed = usize::from(!matches!(outcome, Outcome::Promote | Outcome::Escalate));
        assert_eq!(
            live.peers[closed].connection_state(),
            PeerConnectionState::Closed
        );
        assert_ne!(
            live.peers[1 - closed].connection_state(),
            PeerConnectionState::Closed
        );
    }
    for peer in &live.peers {
        peer.close();
    }
    if let Some(broker) = live.broker {
        broker.abort();
    }
    // This helper drives the loop without `tear_down`, so mute must not leave the
    // **Transcript** tap silenced for the next capture.
    crate::transcript_tap::microphone_tap().set_silenced(false);
    let recovery_events: Vec<_> = timeline
        .entries()
        .into_iter()
        .filter(|e| e.label.contains("recovery") || e.label.contains("replacement"))
        .collect();
    assert!(
        matches!(result, Ok(Ok(()))) && finished,
        "{result:?}: {recovery_events:?}"
    );
    let mut roster = Vec::new();
    while let Ok(update) = handle.updates.try_recv() {
        match update {
            CallUpdate::Notice(text) => assert_ne!(text, VIDEO_FAILED_NOTICE),
            CallUpdate::Roster(entries) => roster = entries,
            _ => {}
        }
    }
    if outcome == Outcome::MissedMute {
        assert_eq!(roster.len(), 1);
        assert!(roster[0].muted);
        let requests = tab.requests.lock().unwrap();
        assert!(retry_started.unwrap().elapsed() >= Duration::from_millis(1900));
        assert_eq!(requests.iter().filter(|r| r.contains(NOTIFY)).count(), 3);
        assert_eq!(
            requests
                .iter()
                .filter(|r| r.contains(LEG) && r.contains("mediaAnswer"))
                .count(),
            1
        );
    } else if outcome == Outcome::Promote {
        assert_eq!(roster.len(), 1);
        assert_eq!(roster[0].mri, "joined-3");
        let requests = tab.requests.lock().unwrap();
        let notifications: Vec<_> = requests.iter().filter(|r| r.contains(NOTIFY)).collect();
        assert_eq!(notifications.len(), 3);
        for request in notifications {
            for field in [
                "participants",
                "rosterUpdate",
                "conversationUpdate",
                "example.test/after/callAgent/",
            ] {
                assert!(request.contains(field), "missing {field}");
            }
        }
        for leg in [LEG, NEXT_LEG] {
            assert!(requests.iter().any(|r| r.contains(leg)
                && r.contains("mediaAnswer")
                && r.contains("example.test/after/callAgent/")));
        }
    }
}

#[tokio::test]
async fn a_parked_meeting_rejects_queued_share_sound_changes() {
    run_meeting(Outcome::ParkedShareSound).await;
}

#[tokio::test]
async fn drive_uses_mixer_acceptance_leg_when_escalation_answer_omits_it() {
    run_meeting(Outcome::Escalate).await;
}

#[tokio::test]
async fn drive_repairs_a_missed_mute_even_after_an_early_empty_heartbeat() {
    run_meeting(Outcome::MissedMute).await;
}

#[tokio::test]
async fn drive_promotes_answered_replacement_repairs_its_leg_and_renews_roster() {
    run_meeting(Outcome::Promote).await;
}

#[tokio::test]
async fn drive_records_queued_connection_and_skips_offer_when_failed_peer_recovers() {
    run_meeting(Outcome::RecoveredBeforeOffer).await;
}

#[tokio::test]
async fn drive_drops_meeting_instead_of_promoting_after_reconnect_deadline() {
    run_meeting(Outcome::LateReplacement).await;
}

#[tokio::test]
async fn drive_cancels_answered_replacement_when_original_recovers() {
    run_meeting(Outcome::OriginalRecovered).await;
}

#[tokio::test]
async fn drive_keeps_original_and_deadline_when_replacement_connected_then_failed() {
    run_meeting(Outcome::ReplacementFailed).await;
}

#[tokio::test]
async fn drive_retries_lost_answer_without_consuming_queued_sharing_or_failing_video() {
    run_meeting(Outcome::Timeout).await;
}

#[tokio::test]
async fn a_finished_drive_leaves_the_microphone_tap_ready_for_the_next_capture() {
    run_meeting(Outcome::MissedMute).await;
    let tap = crate::transcript_tap::microphone_tap();
    tap.start();
    tap.push(&[1000; 480], 48_000);
    tap.stop();
    assert_eq!(tap.take(), vec![1000; 160]);
}

#[tokio::test]
async fn meeting_hold_parks_the_call_before_the_mixer_answers() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut parked = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::Hold(true)).unwrap();
            return;
        }
        if s.local_hold {
            parked = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && parked,
        "meeting Hold must park locally before the mixer answers: {result:?}"
    );
}

#[tokio::test]
async fn meeting_hold_asks_the_mixer_to_park_the_same_peer() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
    let tab = Arc::new(MeetingTab::default());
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut offered = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::Hold(true)).unwrap();
            return;
        }
        if tab.requests.lock().unwrap().iter().any(|request| {
            request.contains(OFFER)
                && (request.contains("\"callModalities\":[]")
                    || request.contains("\\\"callModalities\\\":[]"))
        }) {
            offered = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
        let _ = s;
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && offered,
        "meeting Hold must offer every stream inactive: {result:?}"
    );
}

#[tokio::test]
async fn meeting_hold_for_switch_parks_before_the_mixer_answers() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut parked = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::HoldForSwitch).unwrap();
            return;
        }
        if s.local_hold {
            parked = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && parked,
        "HoldForSwitch must park the meeting: {result:?}"
    );
}

fn answer_same_peer(s: &mut setup::DriveState) {
    let pending = s.same_peer.as_ref().expect("hold offer pending");
    let hold = matches!(pending.change, Change::Hold { .. });
    let answer = pending
        .signaled
        .sdp
        .lines()
        .filter(|line| {
            !line.starts_with("a=msid:")
                && !line.starts_with("a=ssrc")
                && !line.starts_with("a=x-ssrc-range:")
        })
        .map(|line| format!("{line}\r\n"))
        .collect::<String>()
        .replace("setup:actpass", "setup:active");
    let answer = if hold {
        answer.replace("a=recvonly", "a=inactive")
    } else {
        answer
    };
    let tag = pending.reply_tags[0].clone();
    let (tx, rx) = mpsc::unbounded_channel();
    s.callbacks = rx;
    tx.send(TrouterCallback {
        request_id: 9,
        content_encoding: None,
        path: format!("callAgent/{}/{}/call/mediaAnswer/", s.links.call_id(), tag),
        body: json!({"mediaAnswer":{"mediaContent":{"blob":answer,"fromMixer":true},"links":{}}})
            .to_string(),
    })
    .unwrap();
}

#[tokio::test]
async fn meeting_resume_unparks_after_the_mixer_answers() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked_hold = false;
    let mut answered_hold = false;
    let mut asked_resume = false;
    let mut answered_resume = false;
    let mut resumed = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked_hold {
            asked_hold = true;
            handle.commands.send(CallCommand::Hold(true)).unwrap();
            return;
        }
        if !answered_hold {
            if s.same_peer
                .as_ref()
                .is_some_and(|pending| matches!(pending.change, Change::Hold { .. }))
            {
                answer_same_peer(s);
                answered_hold = true;
            }
            return;
        }
        if !asked_resume {
            if s.same_peer.is_none() && s.local_hold {
                asked_resume = true;
                handle.commands.send(CallCommand::Hold(false)).unwrap();
            }
            return;
        }
        if !answered_resume {
            if s.same_peer
                .as_ref()
                .is_some_and(|pending| pending.change == Change::Resume)
            {
                answer_same_peer(s);
                answered_resume = true;
            }
            return;
        }
        if !s.local_hold {
            resumed = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && resumed,
        "meeting Resume must unpark after the mixer answers: {result:?}"
    );
}

#[tokio::test]
async fn a_parked_meeting_rejects_a_queued_camera_start() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
    let mut started = false;
    let mut asked = false;
    let mut rejected = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.local_hold = true;
            handle.commands.send(CallCommand::SetCamera(true)).unwrap();
            return;
        }
        if !asked {
            asked = true;
        }
        while let Ok(update) = handle.updates.try_recv() {
            if matches!(update, CallUpdate::Notice(text) if text == ON_HOLD_NOTICE) {
                rejected = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
                break;
            }
        }
        let _ = s;
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && rejected,
        "a parked meeting must reject a camera start: {result:?}"
    );
}

#[tokio::test]
async fn disable_audio_silences_this_meetings_remote_tracks() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut silenced = false;
    let mut ticks = 0u8;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if s.remote_audio.is_none() {
            use libwebrtc::audio_source::native::NativeAudioSource;
            use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
            let factory = devices::shared_factory();
            let source = NativeAudioSource::new(
                AudioSourceOptions::default(),
                crate::audio::SAMPLE_RATE,
                1,
                100,
            );
            let track = factory.create_audio_track("remote", source);
            track.set_enabled(true);
            s.remote_audio = Some(track);
        }
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::DisableAudio).unwrap();
            return;
        }
        ticks = ticks.saturating_add(1);
        if s.audio_disabled {
            silenced = s.audio_receivers().all(|track| !track.enabled());
            handle.commands.send(CallCommand::Hangup).unwrap();
        } else if ticks > 20 {
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && silenced,
        "DisableAudio must silence this meeting's remote tracks: {result:?}"
    );
}

#[tokio::test]
async fn a_camera_pick_stays_pending_until_the_call_loop_handles_it() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut finished = false;
    let mut ticks = 0u8;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.video.queue_camera_pick();
            handle
                .commands
                .send(CallCommand::SelectCamera(DeviceChoice::SystemDefault))
                .unwrap();
            return;
        }
        ticks = ticks.saturating_add(1);
        if !handle.video.camera_pick_pending() {
            finished = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        } else if ticks > 20 {
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && finished,
        "the call loop must finish a queued camera pick: {result:?}"
    );
}

#[tokio::test]
async fn an_explicit_camera_pick_releases_the_join_preview_binding() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut released = false;
    let mut ticks = 0u8;
    let choice = DeviceChoice::SystemDefault;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            let binding = crate::camera::CameraBinding::for_capture("join-preview".into()).unwrap();
            s.local_video.bind_preview_camera(binding);
            return;
        }
        if !asked {
            asked = true;
            handle
                .commands
                .send(CallCommand::SelectCamera(choice.clone()))
                .unwrap();
            return;
        }
        ticks = ticks.saturating_add(1);
        if s.local_video.camera_selection(&choice)
            == crate::camera::CameraSelection::Saved(choice.clone())
        {
            released = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        } else if ticks > 20 {
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && released,
        "an explicit camera pick must drop the join preview binding: {result:?}"
    );
}

#[tokio::test]
async fn a_missed_meeting_hold_answer_does_not_undo_the_parked_hold() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let mut started = false;
    let mut asked = false;
    let mut expired = false;
    let mut kept = false;
    let mut ticks = 0u8;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::Hold(true)).unwrap();
            return;
        }
        if !expired
            && s.same_peer
                .as_ref()
                .is_some_and(|pending| matches!(pending.change, Change::Hold { .. }))
        {
            expired = true;
            s.same_peer_deadline = Some(Instant::now());
            return;
        }
        if expired && s.same_peer_grace_until.is_some() {
            s.same_peer_grace_until = Some(Instant::now());
            return;
        }
        ticks = ticks.saturating_add(1);
        while let Ok(update) = handle.updates.try_recv() {
            if matches!(update, CallUpdate::Notice(text) if text == HOLD_CHANGE_FAILED_NOTICE) {
                handle.commands.send(CallCommand::Hangup).unwrap();
                return;
            }
        }
        if expired && s.same_peer_grace_until.is_none() && s.local_hold && ticks > 2 {
            kept = true;
            handle.commands.send(CallCommand::Hangup).unwrap();
        } else if ticks > 40 {
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && kept,
        "a missed meeting Hold answer must keep the parked hold: {result:?}"
    );
}

#[tokio::test]
async fn an_ice_restart_before_the_mixer_holds_does_not_signal_hold() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut failed = false;
    let mut active_restart = false;
    let mut ticks = 0u8;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::Hold(true)).unwrap();
            return;
        }
        if s.local_hold && !failed {
            failed = true;
            s.same_peer = None;
            s.same_peer_deadline = None;
            s.same_peer_grace_until = None;
            s.meeting_hold.requested = None;
            queue_connections(&mut s.current, &[PeerConnectionState::Failed]);
            return;
        }
        ticks = ticks.saturating_add(1);
        let restart_sdp = s
            .same_peer
            .as_ref()
            .filter(|pending| pending.change == Change::IceRestart)
            .map(|pending| pending.signaled.sdp.clone())
            .or_else(|| {
                s.next
                    .as_ref()
                    .and_then(|next| next.offered.as_ref())
                    .map(|offer| offer.signaled.sdp.clone())
            });
        if let Some(sdp) = restart_sdp {
            active_restart = !crate::hold::is_hold(&sdp).unwrap_or(true);
            handle.commands.send(CallCommand::Hangup).unwrap();
        } else if ticks > 40 {
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(20),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && active_restart,
        "an ICE restart before the mixer holds must keep active directions: {result:?}"
    );
}

#[tokio::test]
async fn hangup_during_a_stalled_meeting_hold_post_leaves_the_call() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
    let tab = Arc::new(MeetingTab {
        stall_offers: true,
        ..Default::default()
    });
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let hung = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let hangup_commands = handle.commands.clone();
    let hangup_requests = tab.requests.clone();
    let hung_flag = hung.clone();
    tokio::spawn(async move {
        loop {
            let stalled = hangup_requests.lock().unwrap().iter().any(|request| {
                request.contains(OFFER)
                    && (request.contains("\"callModalities\":[]")
                        || request.contains("\\\"callModalities\\\":[]"))
            });
            if stalled {
                hung_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                let _ = hangup_commands.send(CallCommand::Hangup);
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::Hold(true)).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(8),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && hung.load(std::sync::atomic::Ordering::SeqCst),
        "Hangup during a stalled meeting Hold POST must leave the call: {result:?} hung={}",
        hung.load(std::sync::atomic::Ordering::SeqCst)
    );
}

#[tokio::test]
async fn hangup_during_a_stalled_meeting_hold_glare_retry_leaves_the_call() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
    let tab = Arc::new(MeetingTab {
        stall_offers: true,
        ..Default::default()
    });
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
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut queued = false;
    let hung = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let hangup_commands = handle.commands.clone();
    let hangup_requests = tab.requests.clone();
    let hung_flag = hung.clone();
    tokio::spawn(async move {
        loop {
            let stalled = hangup_requests.lock().unwrap().iter().any(|request| {
                request.contains(OFFER)
                    && (request.contains("\"callModalities\":[]")
                        || request.contains("\\\"callModalities\\\":[]"))
            });
            if stalled {
                hung_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                let _ = hangup_commands.send(CallCommand::Hangup);
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !queued {
            queued = true;
            s.glare_resend = Some(GlareResend {
                change: Change::hold(),
                reply_tags: Vec::new(),
                at: Instant::now(),
            });
        }
    };
    let result = timeout(
        Duration::from_secs(8),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    assert!(
        matches!(result, Ok(Ok(()))) && hung.load(std::sync::atomic::Ordering::SeqCst),
        "Hangup during a stalled meeting Hold glare retry must leave the call: {result:?} hung={}",
        hung.load(std::sync::atomic::Ordering::SeqCst)
    );
}

#[tokio::test]
async fn a_failed_meeting_hold_offer_tells_the_cockpit() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
    let tab = Arc::new(MeetingTab {
        fail_hold_offers: true,
        ..Default::default()
    });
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
        video: VideoMode::Off,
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
    let mut started = false;
    let mut asked = false;
    let mut noticed = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            s.media_links
                .insert("mediaRenegotiation".into(), OFFER.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::Hold(true)).unwrap();
            return;
        }
        while let Ok(update) = handle.updates.try_recv() {
            if matches!(update, CallUpdate::Notice(text) if text == HOLD_FAILED_NOTICE) {
                noticed = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
                return;
            }
        }
    };
    let result = timeout(
        Duration::from_secs(8),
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
    crate::transcript_tap::microphone_tap().set_silenced(false);
    let posted = tab
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.contains(OFFER))
        .count();
    assert!(
        matches!(result, Ok(Ok(()))) && noticed,
        "a failed meeting Hold offer must tell the cockpit: {result:?} noticed={noticed} offers={posted}"
    );
}

#[tokio::test]
async fn disable_audio_keeps_the_shared_device_when_another_call_holds_it() {
    let _tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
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
        audio: AudioMode::Platform,
        video: VideoMode::Off,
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
    let (handle, mut control) = crate::control::call_channel();
    let mut live = Live::default();
    let mut state = CallState::Connecting;
    let mut report = CallReport::default();
    let timeline = Timeline::new(false);
    let mut started = false;
    let mut asked = false;
    let mut kept = false;
    let mut extra_hold = false;
    let before_tick = |s: &mut setup::DriveState, _: &CallState, _: &mut CallControl| {
        use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
        if !started {
            started = true;
            s.remote_set = true;
            s.negotiator.answered_incoming(true);
            s.keep_alive_link = Some(LEG.into());
            s.media_links.insert("callLeg".into(), LEG.into());
            queue_connections(&mut s.current, &[PeerConnectionState::Connected]);
            extra_hold = s.factory.acquire_platform_adm();
            if !extra_hold {
                // No sound device (CI): there is nothing to share, so only end the call.
                asked = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
                return;
            }
            s.factory.set_adm_playout_enabled(true);
            return;
        }
        if !asked {
            asked = true;
            handle.commands.send(CallCommand::DisableAudio).unwrap();
            return;
        }
        if s.audio_disabled {
            kept = extra_hold
                && s.factory.platform_adm_ref_count() > 1
                && s.factory.adm_playout_enabled();
            handle.commands.send(CallCommand::Hangup).unwrap();
        }
    };
    let result = timeout(
        Duration::from_secs(8),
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
    if extra_hold {
        use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
        devices::shared_factory().release_platform_adm();
    }
    crate::transcript_tap::microphone_tap().set_silenced(false);
    if started && !extra_hold {
        assert!(matches!(result, Ok(Ok(()))), "{result:?}");
        eprintln!("skipped: this machine has no sound device two calls could share");
        return;
    }
    assert!(
        matches!(result, Ok(Ok(()))) && kept,
        "DisableAudio must leave the shared device running for the other call: {result:?} kept={kept}"
    );
}
