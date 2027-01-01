//! Exercise the real drive loop and SDP stack. Only the Teams tab and transport
//! state notifications are scripted; no account, camera or microphone is used.
use super::*;
use chatsvc::{Liveness, TrouterEndpoint};
use serde_json::{Value, json};
use session::{App, BoxFuture, Diagnosis, OpenedTab, SessionConfig, TabChannel, Transport};

const LEG: &str = "https://teams.microsoft.com/original";
const NEXT_LEG: &str = "https://teams.microsoft.com/successor";
const NEW_CONTROL: &str = "https://teams.microsoft.com/new-control";
const NOTIFY: &str = "https://teams.microsoft.com/notify";
const PUBLISH: &str = "https://teams.microsoft.com/publish";
const REMOVE: &str = "https://teams.microsoft.com/remove";
const ENDPOINT_STATE: &str = "https://teams.microsoft.com/endpoint-state";
const OFFER: &str = "https://teams.microsoft.com/offer";
const LEAVE: &str = "https://teams.microsoft.com/leave";
const RENAME: &str = "https://teams.microsoft.com/rename";
const CONTENT_SHARE: &str = "https://teams.microsoft.com/content-share";

struct GatedMd {
    request_id: u32,
    status: u16,
    body: Value,
    release: Arc<tokio::sync::Notify>,
}

#[derive(Default)]
pub(super) struct MeetingTab {
    preview: bool,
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
    gated_md: Vec<Arc<GatedMd>>,
    /// Every answer to a description from this request ID on gets lost.
    lost_md_from: Option<u64>,
    /// The new description link in the response to a media answer.
    answer_md_link: Option<&'static str>,
    /// Who is in the meeting besides `gone` when the user joins.
    present: serde_json::Map<String, serde_json::Value>,
    /// Set by a scenario when the callback address of the app changes.
    address_changes: Arc<AtomicBool>,
    /// Teams' answer to joining shared content. Without one it refuses.
    content_share: Option<serde_json::Value>,
}

pub(super) type DuringConsent = Arc<std::sync::Mutex<Option<Box<dyn FnOnce() + Send>>>>;

impl MeetingTab {
    pub(super) fn with_details(meeting_details: serde_json::Value) -> Self {
        Self {
            meeting_details,
            ..Default::default()
        }
    }

    /// Whether the call asked the meeting to show this name for the user.
    pub(super) fn heard_rename(&self, name: &str) -> bool {
        let requests = self.requests.lock().unwrap();
        requests
            .iter()
            .any(|request| request.contains(RENAME) && request.contains(name))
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
        let preview = self.preview;
        let missed_mute = self.missed_mute;
        let stall_offers = self.stall_offers;
        let fail_hold_offers = self.fail_hold_offers;
        let meeting_details = self.meeting_details.clone();
        let during_consent = self.during_consent.clone();
        let missed_roster = self.missed_roster.clone();
        let gated_md = self.gated_md.clone();
        let lost_md_from = self.lost_md_from;
        let answer_md_link = self.answer_md_link;
        let mut present = self.present.clone();
        present.insert("gone".into(), json!({"state":"active"}));
        let content_share = self.content_share.clone();
        Box::pin(async move {
            let TabChannel {
                control,
                mut commands,
                ..
            } = TabChannel::new(false);
            tokio::spawn(async move {
                let mut snapshots = 0;
                while let Some(command) = commands.recv().await {
                    let script = command.params["expression"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    requests.lock().unwrap().push(script.clone());
                    let hold_offer = script.contains(OFFER)
                        && (script.contains("\"callModalities\":[]")
                            || script.contains("\\\"callModalities\\\":[]"));
                    if fail_hold_offers && hold_offer {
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
                        std::future::pending::<()>().await;
                    }
                    if script.contains(CONTENT_SHARE) {
                        let answer = content_share.as_ref().map_or_else(
                            || json!({"status": 404, "body": {}}),
                            |body| json!({"status": 200, "body": body}),
                        );
                        command.respond(Ok(json!({"result": {"value": {"results": [answer]}}})));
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
                            "links":{"notificationLinks":NOTIFY,"updateEndpointState":ENDPOINT_STATE,"publishState":PUBLISH,"removeState":REMOVE,"leave":LEAVE,"updateParticipantProperties":RENAME},
                            "meetingDetails":meeting_details,
                            "roster":{"sequenceNumber":1,"participants":present}
                        })
                    } else if preview && script.contains(NOTIFY) {
                        json!({"roster":{"sequenceNumber":3,"participants":{
                            "a":{"state":"active","details":{"displayName":"Ana"}},
                            "b":{"state":"active"}, "c":{"state":"active"}
                        }}})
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
    DirectStopShare,
    Escalate,
    MissedMute,
    Promote,
    RecoveredBeforeOffer,
    LateReplacement,
    OriginalRecovered,
    ReplacementFailed,
    Timeout,
}

#[tokio::test]
async fn banner_roster_uses_only_the_running_owner_and_leaves_after_prejoin() {
    let tab = Arc::new(MeetingTab::default());
    let (engine, _events, _stop) = demo_engine(tab.clone()).await;
    let Plan::Outgoing(CallSpec::Meeting(mut target)) = demo_meeting() else {
        unreachable!()
    };
    target.message_id = Some("4321".into());
    let owner = "https://teams.microsoft.com/epconv/running";
    let (updates, mut banner) = tokio::sync::watch::channel(Arc::default());
    let follow = engine.watch_attendance(
        &target,
        crate::call::prejoin::RosterSource::Banner(owner.into(), tokio::sync::watch::channel(()).0),
        updates,
        |_| {},
    );
    let check = async {
        banner.changed().await.unwrap();
        let prejoin = banner.clone();
        drop(banner);
        assert_eq!(prejoin.borrow().count, 1);
        assert!(
            !tab.requests
                .lock()
                .unwrap()
                .iter()
                .any(|r| r.contains(LEAVE))
        );
        drop(prejoin);
    };
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(follow, check);
    })
    .await
    .unwrap();
    let requests = tab.requests.lock().unwrap();
    let posts: Vec<_> = requests.iter().filter(|r| r.contains("/epconv")).collect();
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains(owner) && posts[0].contains("4321"));
    assert!(!posts[0].contains("callInvitation"));
    assert_eq!(requests.iter().filter(|r| r.contains(LEAVE)).count(), 1);
}

#[tokio::test]
async fn banner_roster_never_falls_back_to_creating_a_conversation() {
    let tab = Arc::new(MeetingTab::default());
    let (engine, _events, _stop) = demo_engine(tab.clone()).await;
    let Plan::Outgoing(CallSpec::Meeting(target)) = demo_meeting() else {
        unreachable!()
    };
    let owner = "https://teams.microsoft.com/conv/stale-owner";
    let (updates, _banner) = tokio::sync::watch::channel(Arc::default());
    let (permit, prejoin) = tokio::sync::watch::channel(());
    drop(prejoin);
    tokio::time::timeout(
        Duration::from_secs(5),
        engine.watch_attendance(
            &target,
            crate::call::prejoin::RosterSource::Banner(owner.into(), permit),
            updates,
            |_| {},
        ),
    )
    .await
    .unwrap();
    let requests = tab.requests.lock().unwrap();
    assert!(requests.iter().any(|r| r.contains(owner)));
    assert!(!requests.iter().any(|r| r.contains("/epconv")));
}

#[tokio::test]
async fn banner_roster_can_recover_a_failed_owner_during_explicit_prejoin() {
    let tab = Arc::new(MeetingTab::default());
    let (engine, _events, _stop) = demo_engine(tab.clone()).await;
    let Plan::Outgoing(CallSpec::Meeting(target)) = demo_meeting() else {
        unreachable!()
    };
    let owner = "https://teams.microsoft.com/conv/stale-owner";
    let (permit, _prejoin) = tokio::sync::watch::channel(());
    let (updates, mut attendance) = tokio::sync::watch::channel(Arc::default());
    let follow = engine.watch_attendance(
        &target,
        crate::call::prejoin::RosterSource::Banner(owner.into(), permit),
        updates,
        |_| {},
    );
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(follow, async {
            attendance.changed().await.unwrap();
            assert_eq!(attendance.borrow().count, 1);
            drop(attendance);
        });
    })
    .await
    .unwrap();
    let requests = tab.requests.lock().unwrap();
    assert!(requests.iter().any(|r| r.contains(owner)));
    assert_eq!(requests.iter().filter(|r| r.contains("/epconv")).count(), 1);
}

#[tokio::test]
async fn prejoin_reconnect_refreshes_attendance_on_the_same_subscription() {
    let tab = Arc::new(MeetingTab {
        preview: true,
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
    let target = MeetingTarget {
        thread_id: "demo".into(),
        message_id: None,
        tenant_id: "tenant".into(),
        organizer_id: "organizer".into(),
        meeting_data: None,
    };
    let (updates, mut attendance) = tokio::sync::watch::channel(Arc::default());
    let follow = engine.watch_attendance(
        &target,
        crate::call::prejoin::RosterSource::Prejoin(None),
        updates,
        |_| {},
    );
    let check = async {
        attendance.changed().await.unwrap();
        assert_eq!(attendance.borrow().count, 1);
        engine.inner.announce_endpoint(endpoint("after"));
        attendance.changed().await.unwrap();
        assert_eq!(attendance.borrow().count, 3);
        assert_eq!(attendance.borrow().people[0].name, "Ana");
        drop(attendance);
    };
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(follow, check);
    })
    .await
    .unwrap();
    let requests = tab.requests.lock().unwrap();
    assert_eq!(requests.iter().filter(|r| r.contains("/epconv")).count(), 1);
    assert!(
        requests
            .iter()
            .any(|r| r.contains(NOTIFY) && r.contains("example.test/after/callAgent/"))
    );
    assert_eq!(requests.iter().filter(|r| r.contains(LEAVE)).count(), 1);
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
    drop(run_meeting_keeping_the_tap(outcome).await);
}

/// Returns the lock on the microphone tap, which no other test may touch before it is read.
async fn run_meeting_keeping_the_tap(outcome: Outcome) -> std::sync::RwLockWriteGuard<'static, ()> {
    let tap_lock = crate::transcript_tap::lock_microphone_tap_tests();
    let tab = Arc::new(MeetingTab {
        missed_mute: outcome == Outcome::MissedMute,
        ..Default::default()
    });
    let (engine, _events, _stop) = demo_engine(tab.clone()).await;
    let mut diagnostics = engine.subscribe_recovery();
    let mut options = demo_options();
    if outcome == Outcome::DirectStopShare {
        options.video = VideoMode::Pattern;
    }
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
        if outcome == Outcome::DirectStopShare {
            if !started {
                started = true;
                s.layout = Layout::OneToOne;
                s.remote_set = true;
                s.negotiator.answered_incoming(false);
                s.media_links
                    .insert("mediaRenegotiation".into(), OFFER.into());
                let source = crate::screen::ShareSource {
                    id: 1,
                    kind: crate::screen::ShareKind::Screen,
                    title: "Test screen".into(),
                };
                s.local_video.start_share(&source).unwrap();
                handle.commands.send(CallCommand::StopShare).unwrap();
                return;
            }
            if s.same_peer
                .as_ref()
                .is_some_and(|pending| pending.change == Change::Share(false))
            {
                assert!(!s.local_video.sharing());
                assert!(
                    tab.requests
                        .lock()
                        .unwrap()
                        .iter()
                        .any(|request| request.contains(OFFER))
                );
                finished = true;
                handle.commands.send(CallCommand::Hangup).unwrap();
            }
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
                s.current
                    .note_answer(Some("live".into()), None, &Ok(json!({})));
                s.current.note_answer(
                    Some("rejected".into()),
                    None,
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
                    s.current.pending_acks = vec![PendingAnswerAck::new("late")];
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
    let recording = Arc::default();
    let drive_future = drive(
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
    );
    assert!(
        std::mem::size_of_val(&drive_future) < 16 * 1024,
        "call::drive future grew too large for small Windows stacks: {} bytes",
        std::mem::size_of_val(&drive_future)
    );
    let result = timeout(Duration::from_secs(150), Box::pin(drive_future)).await;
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
    } else if matches!(
        outcome,
        Outcome::MissedMute | Outcome::ParkedShareSound | Outcome::DirectStopShare
    ) {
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
    tap_lock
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
    let _tap_lock = run_meeting_keeping_the_tap(Outcome::MissedMute).await;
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

#[test]
fn drive_direct_stop_share_fits_on_one_mib_stack() {
    std::thread::Builder::new()
        .name("drive-1mib-stack".into())
        .stack_size(1024 * 1024)
        .spawn(|| {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(run_meeting(Outcome::DirectStopShare));
        })
        .unwrap()
        .join()
        .expect("direct StopShare must not overflow a 1 MiB stack");
}

const UPDATE_MD: &str = "https://teams.microsoft.com/update-md";

fn update_md_bodies(requests: &[String]) -> Vec<Value> {
    requests
        .iter()
        // The page function ends in a line of its own, its argument follows as JSON. The order of
        // the fields in there depends on the features serde_json is built with.
        .filter_map(|script| script.rsplit_once("\n)(")?.1.strip_suffix(')'))
        .filter_map(|argument| serde_json::from_str::<Value>(argument).ok())
        .flat_map(|argument| argument["requests"].as_array().cloned().unwrap_or_default())
        .filter(|request| {
            request["url"]
                .as_str()
                .is_some_and(|url| url.contains(UPDATE_MD))
        })
        .filter_map(|request| serde_json::from_str(request["body"].as_str()?).ok())
        .collect()
}

fn share_source() -> ShareSource {
    ShareSource {
        id: 1,
        kind: ShareKind::Screen,
        title: "Synthetic screen".into(),
    }
}

fn roster_push(
    call_id: &str,
    request_id: i64,
    sequence: u64,
    participants: Value,
) -> TrouterCallback {
    TrouterCallback {
        request_id,
        content_encoding: None,
        path: format!("callAgent/{call_id}/roster/conversation/rosterUpdate/"),
        body: json!({
            "type": "Delta",
            "sequenceNumber": sequence,
            "participants": participants,
        })
        .to_string(),
    }
}

fn share_member(
    version: u64,
    endpoint_id: &str,
    participant_id: &str,
    direction: &str,
    source_id: u32,
    md_request_id: Option<u32>,
) -> Value {
    let mut stream = json!({
        "type": "applicationsharing-video",
        "direction": direction,
        "sourceId": source_id,
    });
    if let Some(id) = md_request_id {
        stream["mdRequestId"] = json!(id);
    }
    json!({
        "version": version,
        "state": "active",
        "details": {"displayName": "Participant"},
        "endpoints": {
            (endpoint_id): {
                "participantId": participant_id,
                "call": {"mediaStreams": [stream]},
            }
        }
    })
}

fn conference_answer_sdp(offered: &OfferedMedia) -> String {
    let mut sdp = String::new();
    let mut in_share = false;
    for line in offered.signaled.sdp.lines() {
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
            .replace("a=recvonly", "a=sendonly");
        sdp.push_str(&rewritten);
        sdp.push_str("\r\n");
        if in_share && line == "a=label:applicationsharing-video" {
            sdp.push_str("a=x-source-streamid:207\r\n");
        }
    }
    sdp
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
        if tab.address_changes.swap(false, Ordering::SeqCst) {
            engine.inner.announce_endpoint(endpoint("after"));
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
            let _ = commands.send(CallCommand::Hangup);
        }
    };
    let result = timeout(
        Duration::from_secs(60),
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

#[tokio::test]
async fn drive_meeting_share_takeover_sends_sendonly_with_replacement_context() {
    let mut phase = 0u8;
    let (updates, bodies) =
        run_meeting_share_scenario(false, |s, cb_tx, commands, updates, requests| {
            match phase {
                0 => {
                    cb_tx
                        .send(roster_push(
                            s.links.call_id(),
                            1,
                            2,
                            json!({
                                (s.own_mri.clone()): share_member(2, &s.participant.endpoint_id, &s.participant.participant_id, "recvonly", 101, Some(1)),
                                "8:orgid:ana": share_member(2, "ep-ana", "leg-ana", "sendonly", 301, Some(1)),
                            }),
                        ))
                        .unwrap();
                    phase = 1;
                }
                1 if s.roster.screen_share(&s.own_mri) == Some(("8:orgid:ana".into(), 301)) => {
                    commands.send(CallCommand::StartShare(share_source())).unwrap();
                    phase = 2;
                }
                2 if s.local_video.share_live() => {
                    // Race window: unrelated delta arrives while Ana is still in the roster
                    // and our own stream still carries old mdRequestId 1.
                    cb_tx
                        .send(roster_push(
                            s.links.call_id(),
                            2,
                            3,
                            json!({
                                "8:orgid:other": {
                                    "version": 3,
                                    "state": "active",
                                    "details": {"displayName": "Other"},
                                    "endpoints": {"ep-o": {"call": {}, "endpointState": {"state": {"isMuted": true}}}}
                                }
                            }),
                        ))
                        .unwrap();
                    phase = 3;
                }
                3 if s.roster.members().iter().any(|m| m.mri == "8:orgid:other") => {
                    assert!(
                        s.local_video.share_live(),
                        "outgoing presenter must not steal our takeover before the mixer switches"
                    );
                    // Mixer finishes takeover: Ana becomes recvonly and our request 2 echoes sendonly.
                    cb_tx
                        .send(roster_push(
                            s.links.call_id(),
                            3,
                            4,
                            json!({
                                (s.own_mri.clone()): share_member(4, &s.participant.endpoint_id, &s.participant.participant_id, "sendonly", 101, Some(2)),
                                "8:orgid:ana": share_member(4, "ep-ana", "leg-ana", "recvonly", 301, Some(1)),
                            }),
                        ))
                        .unwrap();
                    phase = 4;
                }
                4 if s.roster.screen_share(&s.own_mri).is_none()
                    && !update_md_bodies(&requests.lock().unwrap()).is_empty()
                    && updates.iter().any(|u| matches!(u, CallUpdate::ScreenShare(None))) =>
                {
                    assert!(s.local_video.share_live());
                    return true;
                }
                _ => {}
            }
            false
        })
        .await;

    assert!(
        updates
            .iter()
            .any(|u| matches!(u, CallUpdate::LocalShare(Some(_))))
    );
    let start_body = &bodies[0]["UpdateMediaDescriptions"]["mediaDescriptions"];
    assert_eq!(start_body["requestId"], 2);
    assert_eq!(
        start_body["descriptions"][0],
        json!({
            "mid": SHARE_MID,
            "direction": "sendonly",
            "label": "applicationsharing-video",
            "replacementContext": {"scope": "all"}
        })
    );
}

#[tokio::test]
async fn drive_meeting_remote_takeover_stops_local_share_and_routes_new_presenter() {
    let mut phase = 0u8;
    let (updates, bodies) =
        run_meeting_share_scenario(false, |s, cb_tx, commands, _, requests| {
            match phase {
                0 => {
                    commands.send(CallCommand::StartShare(share_source())).unwrap();
                    phase = 1;
                }
                1 if s.local_video.share_live()
                    && !update_md_bodies(&requests.lock().unwrap()).is_empty() =>
                {
                    // Bo takes over presentation in the roster while our stream downgrades.
                    cb_tx
                        .send(roster_push(
                            s.links.call_id(),
                            1,
                            2,
                            json!({
                                (s.own_mri.clone()): share_member(2, &s.participant.endpoint_id, &s.participant.participant_id, "recvonly", 101, Some(2)),
                                "8:orgid:bo": share_member(2, "ep-bo", "leg-bo", "sendonly", 405, Some(1)),
                            }),
                        ))
                        .unwrap();
                    phase = 2;
                }
                2 if !s.local_video.share_live()
                    && update_md_bodies(&requests.lock().unwrap()).len() >= 2 =>
                {
                    // Start sharing again (request 4) and verify own-stream-only downgrade
                    // (without a new remote presenter) also stops local sharing cleanly.
                    commands.send(CallCommand::StartShare(share_source())).unwrap();
                    phase = 3;
                }
                3 if s.local_video.share_live()
                    && update_md_bodies(&requests.lock().unwrap()).len() >= 3 =>
                {
                    cb_tx
                        .send(roster_push(
                            s.links.call_id(),
                            2,
                            3,
                            json!({
                                "8:orgid:bo": share_member(3, "ep-bo", "leg-bo", "recvonly", 405, Some(1)),
                                (s.own_mri.clone()): share_member(3, &s.participant.endpoint_id, &s.participant.participant_id, "recvonly", 101, Some(4)),
                            }),
                        ))
                        .unwrap();
                    phase = 4;
                }
                4 if !s.local_video.share_live()
                    && update_md_bodies(&requests.lock().unwrap()).len() >= 4 =>
                {
                    return true;
                }
                _ => {}
            }
            false
        })
        .await;

    // Fresh share (no remote presenter) omits replacementContext and uses sendonly.
    assert_eq!(
        bodies[0]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0],
        json!({
            "mid": SHARE_MID,
            "direction": "sendonly",
            "label": "applicationsharing-video"
        })
    );
    // Remote takeover stops local share with recvonly.
    assert_eq!(
        bodies[1]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0],
        json!({
            "mid": SHARE_MID,
            "direction": "recvonly"
        })
    );
    // Second share while Bo was presenting carried replacementContext; own downgrade stopped it.
    assert_eq!(
        bodies[2]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0],
        json!({
            "mid": SHARE_MID,
            "direction": "sendonly",
            "label": "applicationsharing-video",
            "replacementContext": {"scope": "all"}
        })
    );
    assert_eq!(
        bodies[3]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0],
        json!({
            "mid": SHARE_MID,
            "direction": "recvonly"
        })
    );

    let first_local_clear = updates
        .iter()
        .position(|u| matches!(u, CallUpdate::LocalShare(None)))
        .expect("LocalShare(None) after remote takeover");
    let bo_stage = updates
        .iter()
        .position(|u| matches!(u, CallUpdate::ScreenShare(Some(mri)) if mri == "8:orgid:bo"))
        .expect("ScreenShare(Some(bo)) after remote takeover");
    assert!(
        first_local_clear < bo_stage,
        "local share must clear before routing the new presenter"
    );
}

#[tokio::test]
async fn drive_meeting_remote_content_share_stops_local_share_and_preserves_listen_only() {
    let mut phase = 0u8;
    let (updates, bodies) = run_meeting_share_scenario(true, |s, cb_tx, commands, _, requests| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live()
                && !update_md_bodies(&requests.lock().unwrap()).is_empty() =>
            {
                let board = json!({
                    "type": "whiteboard",
                    "url": "https://app.whiteboard.microsoft.com/me/whiteboards/1",
                });
                cb_tx
                    .send(roster_push(
                        s.links.call_id(),
                        1,
                        2,
                        json!({"8:orgid:ana": content_presenter(2, "board", board)}),
                    ))
                    .unwrap();
                phase = 2;
            }
            2 if !s.local_video.share_live()
                && update_md_bodies(&requests.lock().unwrap()).len() >= 2 =>
            {
                assert!(s.software_audio.is_none());
                return true;
            }
            _ => {}
        }
        false
    })
    .await;

    assert!(
        updates
            .iter()
            .any(|u| matches!(u, CallUpdate::LocalShare(None)))
    );
    assert!(
        updates
            .iter()
            .any(|u| matches!(u, CallUpdate::Whiteboard(Some(_))))
    );
    assert_eq!(
        bodies[1]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0],
        json!({
            "mid": SHARE_MID,
            "direction": "recvonly"
        })
    );
}

/// Somebody who presents content, as the roster of Teams lists them.
fn content_presenter(version: u64, session: &str, content: Value) -> Value {
    use base64::Engine as _;
    let identifier = base64::engine::general_purpose::STANDARD.encode(content.to_string());
    json!({
        "version": version,
        "state": "active",
        "details": {"id": "8:orgid:ana", "displayName": "Ana"},
        "endpoints": {"ep-ana": {
            "participantId": "leg-ana",
            "call": {},
            "contentSharing": {"sessionInformation": {
                "role": "presenter",
                "contentSharingCorrelationId": format!("correlation-{session}"),
                "contentSharingSessionId": session,
                "contentSharingController": format!("{CONTENT_SHARE}/{session}"),
                "identifier": identifier,
                "subject": content["name"],
                "sessionState": null,
            }},
        }},
    })
}

fn deck() -> Value {
    json!({
        "type": "ppt",
        "name": "Roadmap.pptx",
        "webUrl": "https://contoso.sharepoint.com/:p:/r/Doc.aspx?sourcedoc=1",
    })
}

fn content_shares(updates: &[CallUpdate]) -> Vec<Option<(String, Option<String>)>> {
    updates
        .iter()
        .filter_map(|update| match update {
            CallUpdate::Whiteboard(share) => Some(
                share
                    .as_ref()
                    .map(|share| (share.subject.clone(), share.url.clone())),
            ),
            _ => None,
        })
        .collect()
}

fn shown_deck() -> Option<(String, Option<String>)> {
    Some((
        "Roadmap.pptx".into(),
        Some("https://contoso.sharepoint.com/:p:/r/Doc.aspx?sourcedoc=1".into()),
    ))
}

#[tokio::test]
async fn drive_meeting_shows_a_deck_the_roster_announces_until_it_ends() {
    let mut phase = 0u8;
    let (updates, _) = run_meeting_share_scenario(true, |s, cb_tx, _, updates, requests| {
        let push = |version, member| {
            cb_tx
                .send(roster_push(
                    s.links.call_id(),
                    1,
                    version,
                    json!({"8:orgid:ana": member}),
                ))
                .unwrap();
        };
        let joins = requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.contains(CONTENT_SHARE))
            .count();
        match phase {
            0 => {
                push(2, content_presenter(2, "deck", deck()));
                phase = 1;
            }
            1 if joins == 1 && !content_shares(updates).is_empty() => {
                // Something else about Ana changed: the same deck is not joined again.
                push(3, content_presenter(3, "deck", deck()));
                phase = 2;
            }
            2 if s
                .roster
                .members()
                .iter()
                .any(|member| member.mri == "8:orgid:ana") =>
            {
                push(
                    4,
                    json!({"version": 4, "state": "active", "endpoints": {"ep-ana": {"call": {}}}}),
                );
                phase = 3;
            }
            3 if s.content_share.is_none() => {
                assert_eq!(joins, 1);
                let requests = requests.lock().unwrap();
                let join = requests
                    .iter()
                    .find(|request| request.contains(CONTENT_SHARE))
                    .unwrap();
                assert!(join.contains("/content-share/deck"));
                assert!(join.contains("conversation/contentSharingUpdate/"));
                assert!(join.contains("conversation/contentSharingEnd/"));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;

    assert_eq!(content_shares(&updates), [shown_deck(), None]);
}

#[tokio::test]
async fn drive_meeting_tells_shared_content_a_new_callback_address() {
    let address_changes = Arc::new(AtomicBool::new(false));
    let tab = MeetingTab {
        present: [(
            "8:orgid:ana".to_owned(),
            content_presenter(1, "deck", deck()),
        )]
        .into_iter()
        .collect(),
        content_share: Some(json!({
            "sessionId": "deck",
            "links": {"notificationLinks": format!("{CONTENT_SHARE}/moved")},
        })),
        address_changes: address_changes.clone(),
        missed_roster: Some(Value::Null),
        ..Default::default()
    };
    let mut changed = false;
    let (updates, _) = run_meeting_share_scenario_with_tab(true, tab, |_, _, _, _, requests| {
        let sent = |link: &str, address: &str| {
            requests
                .lock()
                .unwrap()
                .iter()
                .any(|request| request.contains(link) && request.contains(address))
        };
        if !changed && sent("/content-share/deck", "example.test/before") {
            address_changes.store(true, Ordering::SeqCst);
            changed = true;
        }
        sent("/content-share/moved", "example.test/after")
    })
    .await;

    assert_eq!(content_shares(&updates), [shown_deck()]);
}

#[tokio::test]
async fn drive_meeting_goes_back_to_an_older_deck_without_stopping_the_own_share() {
    let deck_of = |who: &str, session: &str, version| {
        let mut presenter = content_presenter(
            version,
            session,
            json!({
                "type": "ppt", "name": session, "webUrl": "https://contoso.sharepoint.com/deck",
            }),
        );
        presenter["details"]["displayName"] = json!(who);
        presenter
    };
    let mut phase = 0u8;
    let (updates, _) = run_meeting_share_scenario(false, |s, cb_tx, commands, _, _| {
        let shown = s.content_share.as_ref().map(|share| share.subject.as_str());
        match phase {
            0 => {
                let both = json!({
                    "8:orgid:ana": deck_of("Ana", "older", 2),
                    "8:orgid:bo": deck_of("Bo", "newer", 3),
                });
                cb_tx
                    .send(roster_push(s.links.call_id(), 1, 3, both))
                    .unwrap();
                phase = 1;
            }
            1 if shown == Some("newer") => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 2;
            }
            2 if s.local_video.share_live() => {
                cb_tx
                    .send(TrouterCallback {
                        request_id: 2,
                        content_encoding: None,
                        path: format!(
                            "callAgent/{}/cs/conversation/contentSharingEnd/",
                            s.links.call_id()
                        ),
                        body: json!({"contentSharingEnd": {
                            "contentSharingCorrelationId": "correlation-newer",
                            "presenter": {"id": "8:orgid:bo"},
                        }})
                        .to_string(),
                    })
                    .unwrap();
                phase = 3;
            }
            3 if shown == Some("older") => {
                assert!(s.local_video.share_live(), "nobody took over");
                return true;
            }
            _ => {}
        }
        false
    })
    .await;

    let shown: Vec<_> = content_shares(&updates)
        .into_iter()
        .map(|share| share.unwrap().0)
        .collect();
    assert_eq!(shown, ["newer", "older"]);
}

#[tokio::test]
async fn drive_meeting_shows_a_board_that_was_shared_before_the_user_joined() {
    let board = |link: &str| format!("https://app.whiteboard.microsoft.com/meeting{link}");
    let tab = MeetingTab {
        present: [(
            "8:orgid:ana".to_owned(),
            content_presenter(1, "board", json!({"type": "whiteboard", "url": board("")})),
        )]
        .into_iter()
        .collect(),
        // Only the answer to the join has the link that lets a guest in.
        content_share: Some(json!({
            "sessionId": "board",
            "presenter": {"id": "8:orgid:ana"},
            "sessionState": json!({"url": board("?encodedShareLink=1")}).to_string(),
        })),
        ..Default::default()
    };
    let (updates, _) = run_meeting_share_scenario_with_tab(true, tab, |s, _, _, _, _| {
        s.content_share
            .as_ref()
            .and_then(|share| share.url.as_deref())
            .is_some_and(|url| url.contains("encodedShareLink"))
    })
    .await;

    let shown: Vec<_> = content_shares(&updates)
        .into_iter()
        .map(|share| share.unwrap().1.unwrap())
        .collect();
    assert_eq!(shown, [board(""), board("?encodedShareLink=1")]);
}

#[tokio::test]
async fn drive_meeting_companion_takeover_cancels_queued_share_and_routes_companion_screen() {
    let mut phase = 0u8;
    let mut extra_peer: Option<PeerConnection> = None;
    let (updates, bodies) =
        run_meeting_share_scenario(false, |s, cb_tx, commands, updates, requests| {
            match phase {
                0 => {
                    commands
                        .send(CallCommand::StartShare(share_source()))
                        .unwrap();
                    phase = 1;
                }
                1 if s.local_video.share_live()
                    && !update_md_bodies(&requests.lock().unwrap()).is_empty() =>
                {
                    // Hold a pending replacement peer so `StartShare` queues into
                    // `s.share_pending` (and `s.portal_pending` waits on it) instead
                    // of starting immediately before the takeover arrives.
                    let pending = open_peer(&s.factory, &s.grant, "127.0.0.1", false).unwrap();
                    extra_peer = Some(pending.peer.clone());
                    s.next = Some(NextPeer {
                        session: pending,
                        offered: None,
                        answered: None,
                        leg_links: BTreeMap::new(),
                        remote_audio: None,
                        reply_tags: Vec::new(),
                        deadline: None,
                        recovery: false,
                        recovery_answer: None,
                        connected: false,
                        retargeted: false,
                        remote_audio_inactive: false,
                    });
                    s.share_pending = Some(ShareSource {
                        id: 9,
                        kind: ShareKind::Window,
                        title: "Queued window".into(),
                    });
                    s.portal_pending = Some(ShareKind::Window);
                    cb_tx
                        .send(roster_push(
                            s.links.call_id(),
                            1,
                            2,
                            json!({
                                (s.own_mri.clone()): {
                                    "version": 2,
                                    "state": "active",
                                    "details": {"displayName": "Demo"},
                                    "endpoints": {
                                        (&s.participant.endpoint_id): {
                                            "participantId": &s.participant.participant_id,
                                            "call": {"mediaStreams": [{
                                                "type": "applicationsharing-video",
                                                "direction": "recvonly",
                                                "sourceId": 101,
                                                "mdRequestId": 2
                                            }]}
                                        },
                                        "ep-phone": {
                                            "participantId": "leg-phone",
                                            "call": {"mediaStreams": [{
                                                "type": "applicationsharing-video",
                                                "direction": "sendonly",
                                                "sourceId": 109,
                                                "mdRequestId": 1
                                            }]}
                                        }
                                    }
                                }
                            }),
                        ))
                        .unwrap();
                    phase = 2;
                }
                2 if !s.local_video.share_live()
                    && update_md_bodies(&requests.lock().unwrap()).len() >= 2 =>
                {
                    assert!(
                        s.share_pending.is_none(),
                        "takeover must cancel queued share source"
                    );
                    assert!(
                        s.portal_pending.is_none(),
                        "takeover must cancel queued portal share"
                    );
                    assert_eq!(s.video.router().key_for(SHARE_MID), Some(VideoKey::Screen));
                    assert!(
                        updates.iter().any(
                            |u| matches!(u, CallUpdate::ScreenShare(Some(mri)) if mri == &s.own_mri)
                        ),
                        "companion device share must be routed to the stage"
                    );
                    if let Some(pending) = s.next.take() {
                        pending.session.peer.close();
                    }
                    return true;
                }
                _ => {}
            }
            false
        })
        .await;
    if let Some(peer) = extra_peer {
        peer.close();
    }

    assert!(
        updates
            .iter()
            .any(|u| matches!(u, CallUpdate::LocalShare(None)))
    );
    assert_eq!(
        bodies[1]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0],
        json!({
            "mid": SHARE_MID,
            "direction": "recvonly"
        })
    );
}

#[tokio::test]
async fn drive_failed_share_switch_rechecks_roster_and_stops_downgraded_share() {
    for (status, failure_body) in [
        (500, json!({})),
        (
            491,
            json!({
                "operationFailure": {
                    "reason": "clientError",
                    "code": 491,
                    "subCode": 10027,
                    "phrase": "Escalation in progress."
                }
            }),
        ),
    ] {
        let release = Arc::new(tokio::sync::Notify::new());
        let tab = MeetingTab {
            gated_md: vec![Arc::new(GatedMd {
                request_id: 3,
                status,
                body: failure_body,
                release: release.clone(),
            })],
            ..Default::default()
        };
        let mut phase = 0u8;
        let (updates, bodies) =
            run_meeting_share_scenario_with_tab(false, tab, |s, cb_tx, commands, _, requests| {
                match phase {
                    0 => {
                        commands
                            .send(CallCommand::StartShare(share_source()))
                            .unwrap();
                        phase = 1;
                    }
                    1 if s.local_video.share_live()
                        && !update_md_bodies(&requests.lock().unwrap()).is_empty() =>
                    {
                        // Confirm request 2 in the roster, then start a source switch (request 3).
                        cb_tx
                            .send(roster_push(
                                s.links.call_id(),
                                1,
                                2,
                                json!({
                                    (s.own_mri.clone()): share_member(
                                        2,
                                        &s.participant.endpoint_id,
                                        &s.participant.participant_id,
                                        "sendonly",
                                        101,
                                        Some(2),
                                    ),
                                }),
                            ))
                            .unwrap();
                        phase = 2;
                    }
                    2 if s.roster.screen_source_of(&s.own_mri) == Some(101) => {
                        commands
                            .send(CallCommand::StartShare(ShareSource {
                                id: 2,
                                kind: ShareKind::Window,
                                title: "Second window".into(),
                            }))
                            .unwrap();
                        phase = 3;
                    }
                    3 if update_md_bodies(&requests.lock().unwrap()).len() >= 2 => {
                        // While request 3 is held in flight, roster downgrades request 2 to recvonly.
                        cb_tx
                            .send(roster_push(
                                s.links.call_id(),
                                2,
                                3,
                                json!({
                                    (s.own_mri.clone()): share_member(
                                        3,
                                        &s.participant.endpoint_id,
                                        &s.participant.participant_id,
                                        "recvonly",
                                        101,
                                        Some(2),
                                    ),
                                }),
                            ))
                            .unwrap();
                        phase = 4;
                    }
                    4 if s.roster.screen_source_of(&s.own_mri).is_none() => {
                        // Still sharing while request 3 is pending; now let request 3 fail/refuse.
                        assert!(s.local_video.share_live());
                        release.notify_one();
                        phase = 5;
                    }
                    5 if !s.local_video.share_live()
                        && update_md_bodies(&requests.lock().unwrap()).len() >= 3 =>
                    {
                        assert!(
                            s.description_resend.deadline().is_none(),
                            "superseded 491 refusal must not schedule a dead resend"
                        );
                        return true;
                    }
                    _ => {}
                }
                false
            })
            .await;

        assert!(
            updates
                .iter()
                .any(|u| matches!(u, CallUpdate::LocalShare(None))),
            "status {status}: local share must clear on rollback reconciliation"
        );
        assert_eq!(
            bodies[2]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0],
            json!({
                "mid": SHARE_MID,
                "direction": "recvonly"
            }),
            "status {status}: rollback reconciliation must send recvonly"
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum MicRule {
    On,
    Muted,
    QueuedMute,
    PendingHold,
    OnHold,
    MicrophoneStillOpening,
    ListenOnly,
}

/// Runs the sound cleanup of an ended share on a real call whose computer-sound bridge still
/// runs, with the microphone track switched on as if nothing had silenced it yet.
fn end_share_sound(s: &mut setup::DriveState, rule: MicRule) {
    let device = DeviceChoice::SystemDefault;
    let audio = AudioSetup::start(
        &s.factory,
        AudioMode::Silence,
        0.,
        &device,
        &device,
        s.mic_settings,
    );
    s.track = audio.track.clone();
    audio.set_track_enabled(true);
    let plan = SoftwareAudioPlan::wanted(s.mic_settings, true, false).unwrap();
    let bridge = SoftwareAudio::start(
        &s.factory,
        AudioMode::Silence,
        0.,
        &device,
        plan,
        false,
        None,
        Arc::new(AtomicBool::new(true)),
    )
    .unwrap();
    swap_audio_track(&s.current.peer, &bridge.track).unwrap();
    s.software_audio = Some(bridge);
    let live = Live {
        audio: Some(audio),
        ..Default::default()
    };
    let (mut handle, mut control) = crate::control::call_channel();
    let timeline = Timeline::new(false);
    // A meeting starts muted, which would hide what the other rules do.
    s.muted = false;
    match rule {
        MicRule::On => {}
        MicRule::Muted => s.muted = true,
        MicRule::QueuedMute => handle
            .commands
            .send(CallCommand::Mute(crate::MuteCommand::Mute))
            .unwrap(),
        MicRule::PendingHold => {
            s.glare_resend = Some(GlareResend {
                change: Change::hold(),
                reply_tags: Vec::new(),
                at: Instant::now() + Duration::from_secs(60),
            })
        }
        MicRule::OnHold => s.local_hold = true,
        MicRule::MicrophoneStillOpening => s.mic = mic_start::MicStart::released(),
        MicRule::ListenOnly => s.audio_disabled = true,
    }

    sync_share_software_audio(s, &CallOptions::default(), &live, &mut control, &timeline);

    assert!(
        s.software_audio.is_none(),
        "{rule:?}: computer sound runs on"
    );
    assert_eq!(
        handle.updates.try_recv().ok(),
        Some(CallUpdate::ShareSound(false)),
        "{rule:?}"
    );
    let enabled = live.audio.as_ref().unwrap().track.enabled();
    if matches!(
        rule,
        MicRule::Muted | MicRule::QueuedMute | MicRule::PendingHold
    ) {
        assert!(!enabled, "{rule:?}: the microphone track is open");
    }
    if rule == MicRule::On {
        assert!(enabled, "the others must hear the user again");
    }
    // Only the full restart records this line, and it switches WebRTC's recording on.
    let restarts = timeline
        .entries()
        .iter()
        .any(|entry| entry.label == "software audio");
    if matches!(
        rule,
        MicRule::OnHold | MicRule::MicrophoneStillOpening | MicRule::ListenOnly
    ) {
        assert!(!restarts, "{rule:?}: the microphone is opened");
    }

    s.muted = false;
    s.glare_resend = None;
    s.local_hold = false;
    s.mic = mic_start::MicStart::settled();
    s.audio_disabled = false;
}

async fn ended_share_sound_follows(rule: MicRule) {
    run_meeting_share_scenario(false, |s, _, _, _, _| {
        end_share_sound(s, rule);
        true
    })
    .await;
}

#[tokio::test]
async fn an_ended_share_gives_the_microphone_back() {
    ended_share_sound_follows(MicRule::On).await;
}

#[tokio::test]
async fn an_ended_share_keeps_a_muted_microphone_silent() {
    ended_share_sound_follows(MicRule::Muted).await;
}

#[tokio::test]
async fn an_ended_share_obeys_a_mute_that_still_waits() {
    ended_share_sound_follows(MicRule::QueuedMute).await;
}

#[tokio::test]
async fn an_ended_share_stays_silent_while_a_hold_is_asked() {
    ended_share_sound_follows(MicRule::PendingHold).await;
}

#[tokio::test]
async fn an_ended_share_does_not_open_the_microphone_on_hold() {
    ended_share_sound_follows(MicRule::OnHold).await;
}

#[tokio::test]
async fn an_ended_share_leaves_a_microphone_that_still_opens_alone() {
    ended_share_sound_follows(MicRule::MicrophoneStillOpening).await;
}

#[tokio::test]
async fn an_ended_share_does_not_open_the_microphone_in_a_listen_only_call() {
    ended_share_sound_follows(MicRule::ListenOnly).await;
}

/// Ends a live meeting share with `end` and checks that nothing of it stays behind.
async fn meeting_share_ends_clean(
    end: impl Fn(&mut setup::DriveState, &CallOptions, &Live, &mut CallControl, &Timeline) + Send + Sync,
    queued_pick_survives: bool,
) {
    let mut started = false;
    run_meeting_share_scenario(false, |s, _, commands, _, _| {
        if !started {
            started = true;
            commands
                .send(CallCommand::StartShare(share_source()))
                .unwrap();
            return false;
        }
        if !s.local_video.share_live() {
            return false;
        }
        assert!(s.share_takeover.tracks_local_share());
        s.share_pending = Some(share_source());
        let (_handle, mut control) = crate::control::call_channel();
        end(
            s,
            &CallOptions::default(),
            &Live::default(),
            &mut control,
            &Timeline::new(false),
        );
        assert!(!s.local_video.share_live());
        assert!(
            !s.share_takeover.tracks_local_share(),
            "the takeover detection still follows the ended share"
        );
        assert_eq!(s.share_pending.is_some(), queued_pick_survives);
        s.share_pending = None;
        true
    })
    .await;
}

#[tokio::test]
async fn a_stopped_share_leaves_nothing_behind() {
    meeting_share_ends_clean(
        |s, options, live, control, timeline| {
            commands::stop_mixer_share(s, options, live, control, timeline, ShareEnd::Stop);
        },
        false,
    )
    .await;
}

#[tokio::test]
async fn a_share_dropped_with_its_media_leaves_nothing_behind() {
    meeting_share_ends_clean(signaling_loop::drop_drive_local_media, true).await;
}

#[tokio::test]
async fn a_refused_share_leaves_nothing_behind() {
    meeting_share_ends_clean(
        |s, options, live, control, timeline| {
            signaling_loop::undo_drive_change(
                s,
                options,
                live,
                control,
                timeline,
                Change::Share(true),
            )
        },
        true,
    )
    .await;
}

#[tokio::test]
async fn ending_an_unanswered_share_drops_a_queued_pick() {
    meeting_share_ends_clean(
        |s, options, live, control, timeline| {
            stop_unanswered_share(&mut s.local_video);
            let end = ShareEnd::Takeover(ShareStolenReason::RemotePresenter);
            end_share(s, options, live, control, timeline, end);
        },
        false,
    )
    .await;
}

/// The server does not take the first request of a share. The user must not keep presenting to
/// nobody, and the next attempt works.
#[tokio::test]
async fn a_share_the_server_refuses_ends_and_can_be_started_again() {
    let release = Arc::new(tokio::sync::Notify::new());
    release.notify_one();
    let tab = MeetingTab {
        gated_md: vec![Arc::new(GatedMd {
            request_id: 2,
            status: 403,
            body: json!({}),
            release,
        })],
        ..Default::default()
    };
    let mut phase = 0u8;
    let (updates, bodies) =
        run_meeting_share_scenario_with_tab(false, tab, |s, _, commands, updates, requests| {
            let sent = update_md_bodies(&requests.lock().unwrap()).len();
            match phase {
                0 => {
                    commands
                        .send(CallCommand::StartShare(share_source()))
                        .unwrap();
                    phase = 1;
                }
                1 if sent >= 2 => {
                    assert!(!s.local_video.share_live());
                    assert!(!s.share_takeover.tracks_local_share());
                    assert!(
                        updates.contains(&CallUpdate::Notice(SHARE_REFUSED_NOTICE.into())),
                        "{updates:?}"
                    );
                    commands
                        .send(CallCommand::StartShare(share_source()))
                        .unwrap();
                    phase = 2;
                }
                2 if sent >= 3 && !s.share_takeover.awaits_answer() => {
                    assert!(s.local_video.share_live(), "the new attempt must stay");
                    return true;
                }
                _ => {}
            }
            false
        })
        .await;

    let directions: Vec<_> = bodies
        .iter()
        .map(|body| {
            body["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0]["direction"]
                .clone()
        })
        .collect();
    assert_eq!(directions[..3], ["sendonly", "recvonly", "sendonly"]);
    let shown: Vec<_> = updates
        .iter()
        .filter_map(|update| match update {
            CallUpdate::LocalShare(share) => Some(share.is_some()),
            _ => None,
        })
        .collect();
    assert_eq!(shown[..3], [true, false, true]);
}

/// The answer to our request got lost. The mixer may have the share, so it goes on.
#[tokio::test]
async fn a_lost_answer_does_not_end_the_share() {
    let release = Arc::new(tokio::sync::Notify::new());
    release.notify_one();
    let tab = MeetingTab {
        gated_md: vec![Arc::new(GatedMd {
            request_id: 2,
            status: 500,
            body: json!({}),
            release,
        })],
        ..Default::default()
    };
    let mut started = false;
    let (updates, bodies) =
        run_meeting_share_scenario_with_tab(false, tab, |s, _, commands, _, requests| {
            if !started {
                started = true;
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
            }
            let sent = update_md_bodies(&requests.lock().unwrap()).len();
            sent >= 2 && !s.share_takeover.awaits_answer()
        })
        .await;
    assert!(!updates.contains(&CallUpdate::Notice(SHARE_REFUSED_NOTICE.into())));
    assert_eq!(
        bodies[1]["UpdateMediaDescriptions"]["mediaDescriptions"]["descriptions"][0]["direction"],
        "sendonly"
    );
}

/// Every answer gets lost, but the others see the share: the roster shows the first request only
/// after the second one is out. The share must outlive the last resend.
#[tokio::test]
async fn a_share_the_roster_shows_late_outlives_lost_answers() {
    let tab = MeetingTab {
        lost_md_from: Some(2),
        ..Default::default()
    };
    let mut phase = 0u8;
    let mut all_sent = None;
    let (updates, _) =
        run_meeting_share_scenario_with_tab(false, tab, |s, cb_tx, commands, _, requests| {
            let sent = update_md_bodies(&requests.lock().unwrap()).len();
            match phase {
                0 => {
                    commands
                        .send(CallCommand::StartShare(share_source()))
                        .unwrap();
                    phase = 1;
                }
                1 if sent >= 2 => {
                    let own = share_member(
                        2,
                        &s.participant.endpoint_id,
                        &s.participant.participant_id,
                        "sendonly",
                        101,
                        Some(2),
                    );
                    let members = json!({ (s.own_mri.clone()): own });
                    cb_tx
                        .send(roster_push(s.links.call_id(), 1, 2, members))
                        .unwrap();
                    phase = 2;
                }
                2 if sent >= 4 => {
                    let since = *all_sent.get_or_insert_with(Instant::now);
                    if since.elapsed() > Duration::from_millis(500) {
                        assert!(s.local_video.share_live(), "the share ended");
                        return true;
                    }
                }
                _ => {}
            }
            false
        })
        .await;
    assert!(
        !updates.contains(&CallUpdate::Notice(SHARE_REFUSED_NOTICE.into())),
        "the user was told that nobody sees the share"
    );
}

/// When the roster shows a first request whose answer got lost, seen from the refusal of the next.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    BeforeTheRefusal,
    AfterTheRefusal,
    Never,
}

/// The user switches the source while the first request is open. Its answer gets lost and every
/// later request is refused.
async fn source_switch_after_a_lost_answer(shown: Shown) {
    let release = [2, 3].map(|_| Arc::new(tokio::sync::Notify::new()));
    let gate = |request_id: u32, status, release: &Arc<tokio::sync::Notify>| {
        Arc::new(GatedMd {
            request_id,
            status,
            body: json!({}),
            release: release.clone(),
        })
    };
    let open = || {
        let release = Arc::new(tokio::sync::Notify::new());
        release.notify_one();
        release
    };
    let mut gated_md = vec![gate(2, 500, &release[0]), gate(3, 403, &release[1])];
    gated_md.extend((4..=6).map(|request_id| gate(request_id, 403, &open())));
    let tab = MeetingTab {
        gated_md,
        ..Default::default()
    };
    let mut phase = 0u8;
    let mut since = None;
    let mut ended = false;
    let (updates, _) =
        run_meeting_share_scenario_with_tab(false, tab, |s, cb_tx, commands, _, requests| {
            let sent = update_md_bodies(&requests.lock().unwrap()).len();
            let show = |s: &setup::DriveState| {
                let own = share_member(
                    2,
                    &s.participant.endpoint_id,
                    &s.participant.participant_id,
                    "sendonly",
                    101,
                    Some(2),
                );
                let members = json!({ (s.own_mri.clone()): own });
                cb_tx
                    .send(roster_push(s.links.call_id(), 1, 2, members))
                    .unwrap();
            };
            match phase {
                0 => {
                    commands
                        .send(CallCommand::StartShare(share_source()))
                        .unwrap();
                    phase = 1;
                }
                1 if sent == 1 => {
                    commands
                        .send(CallCommand::StartShare(ShareSource {
                            id: 2,
                            kind: ShareKind::Window,
                            title: "Second window".into(),
                        }))
                        .unwrap();
                    phase = 2;
                }
                2 if s
                    .local_video
                    .share_mid()
                    .is_some_and(|mid| s.media_description_request.is_newest(&mid, 3)) =>
                {
                    release[0].notify_one();
                    phase = 3;
                }
                3 if sent == 2 => {
                    if shown == Shown::BeforeTheRefusal {
                        show(s);
                    }
                    phase = 4;
                }
                4 if shown != Shown::BeforeTheRefusal
                    || s.roster.screen_source_of(&s.own_mri) == Some(101) =>
                {
                    release[1].notify_one();
                    phase = 5;
                }
                5 if !s.share_takeover.awaits_answer() => {
                    assert!(s.local_video.share_live(), "the refusal ended the share");
                    if shown == Shown::AfterTheRefusal {
                        show(s);
                    }
                    phase = 6;
                }
                6 if shown == Shown::Never => {
                    ended = !s.local_video.share_live();
                    return ended;
                }
                // The refused request goes out once more when the roster came too late for it.
                6 if (shown == Shown::BeforeTheRefusal || sent == 3)
                    && !s.share_takeover.awaits_answer() =>
                {
                    let since = *since.get_or_insert_with(Instant::now);
                    if since.elapsed() > Duration::from_millis(500) {
                        assert!(s.local_video.share_live(), "the visible share ended");
                        return true;
                    }
                }
                _ => {}
            }
            false
        })
        .await;
    assert_eq!(ended, shown == Shown::Never);
    assert_eq!(
        updates.contains(&CallUpdate::Notice(SHARE_REFUSED_NOTICE.into())),
        shown == Shown::Never,
        "the notice that nobody sees the share"
    );
}

#[tokio::test]
async fn a_source_switch_does_not_forget_a_lost_answer() {
    source_switch_after_a_lost_answer(Shown::BeforeTheRefusal).await;
}

#[tokio::test]
async fn a_refusal_waits_for_the_roster_after_a_lost_answer() {
    source_switch_after_a_lost_answer(Shown::AfterTheRefusal).await;
}

#[tokio::test]
async fn a_share_nobody_confirms_ends_after_the_last_resend() {
    source_switch_after_a_lost_answer(Shown::Never).await;
}

/// Both start at once and Teams picks Bo. Our share ends and nothing starts it again.
#[tokio::test]
async fn a_lost_simultaneous_start_is_not_repeated() {
    let mut phase = 0u8;
    let (_, bodies) = run_meeting_share_scenario(false, |s, cb_tx, commands, _, requests| {
        let push = |s: &setup::DriveState, version: u64, more: Value| {
            let mut members = json!({
                "8:orgid:bo": share_member(version, "ep-bo", "leg-bo", "sendonly", 405, Some(1)),
            });
            members
                .as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            cb_tx
                .send(roster_push(
                    s.links.call_id(),
                    1,
                    version,
                    members,
                ))
                .unwrap();
        };
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live()
                && !update_md_bodies(&requests.lock().unwrap()).is_empty() =>
            {
                // Our own request is not in the roster yet.
                push(s, 2, json!({}));
                phase = 2;
            }
            2 if !s.local_video.share_live()
                && update_md_bodies(&requests.lock().unwrap()).len() >= 2 =>
            {
                push(
                    s,
                    3,
                    json!({"8:orgid:other": share_member(3, "ep-o", "leg-o", "recvonly", 500, Some(1))}),
                );
                phase = 3;
            }
            3 if s.roster.members().iter().any(|m| m.mri == "8:orgid:other") => {
                assert!(!s.local_video.share_live());
                assert!(!s.share_takeover.tracks_local_share());
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
    assert_eq!(bodies.len(), 2, "one start and one stop: {bodies:?}");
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

fn answered(requests: &Arc<std::sync::Mutex<Vec<String>>>) -> usize {
    requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.contains(MEDIA_ANSWER))
        .count()
}

fn shows_bo(updates: &[CallUpdate]) -> bool {
    updates.contains(&CallUpdate::ScreenShare(Some("8:orgid:bo".into())))
}

async fn direct_takeover(own_hold: bool) {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, offer, commands, updates, _| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                s.local_hold = own_hold;
                offer("sendonly");
                phase = 2;
            }
            2 if shows_bo(updates) => {
                assert!(!s.local_video.share_live());
                assert!(updates.contains(&CallUpdate::LocalShare(None)));
                s.local_hold = false;
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

#[tokio::test]
async fn a_direct_call_hands_the_presentation_over() {
    direct_takeover(false).await;
}

#[tokio::test]
async fn a_direct_call_hands_the_presentation_over_during_our_hold() {
    direct_takeover(true).await;
}

#[tokio::test]
async fn an_offer_that_mirrors_our_hold_keeps_the_direct_share() {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, offer, commands, updates, requests| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                s.local_hold = true;
                offer("inactive");
                phase = 2;
            }
            2 if answered(requests) == 1 => {
                assert!(s.local_video.share_live(), "Resume offers it again");
                assert!(!updates.contains(&CallUpdate::LocalShare(None)));
                s.local_hold = false;
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// Their offer mirrors our hold first, and then they start to present.
#[tokio::test]
async fn a_start_after_the_mirrored_hold_still_takes_over() {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, offer, commands, updates, requests| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if s.local_video.share_live() => {
                s.local_hold = true;
                offer("inactive");
                phase = 2;
            }
            2 if answered(requests) == 1 => {
                assert!(s.local_video.share_live());
                offer("sendonly");
                phase = 3;
            }
            3 if shows_bo(updates) => {
                assert!(!s.local_video.share_live(), "Resume must not take it back");
                assert!(updates.contains(&CallUpdate::LocalShare(None)));
                s.local_hold = false;
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// Starts a share in a direct call and lets an offer of the other side cross it.
async fn crossing_direct_start(
    crossing: &'static str,
    mut then: impl FnMut(
        &mut setup::DriveState,
        &mpsc::UnboundedSender<CallCommand>,
        &mut Vec<CallUpdate>,
    ) -> bool
    + Send,
) -> Vec<CallUpdate> {
    let mut phase = 0u8;
    run_direct_share_scenario(|s, offer, commands, updates, requests| {
        match phase {
            0 => {
                offer("inactive");
                phase = 1;
            }
            1 if answered(requests) == 1 && !s.local_video.share_sending() => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 2;
            }
            2 if s
                .same_peer
                .as_ref()
                .is_some_and(|pending| pending.change == Change::Share(true)) =>
            {
                offer(crossing);
                phase = 3;
            }
            3 if answered(requests) == 2 => {
                phase = 4;
                return then(s, commands, updates);
            }
            4 => return then(s, commands, updates),
            _ => {}
        }
        false
    })
    .await
}

#[tokio::test]
async fn a_lost_simultaneous_start_in_a_direct_call_is_not_repeated() {
    crossing_direct_start("sendonly", |s, _, updates| {
        if !shows_bo(updates) {
            return false;
        }
        assert!(!s.local_video.share_live());
        assert!(s.glare_resend.is_none(), "our start goes out again");
        true
    })
    .await;
}

#[tokio::test]
async fn stop_works_while_a_direct_start_waits_to_go_out_again() {
    let mut stopped = false;
    let updates = crossing_direct_start("inactive", |s, commands, _| {
        if !stopped {
            assert!(s.local_video.share_live());
            assert!(s.glare_resend.is_some());
            commands.send(CallCommand::StopShare).unwrap();
            stopped = true;
            return false;
        }
        if s.local_video.share_live() {
            return false;
        }
        assert!(s.glare_resend.is_none());
        true
    })
    .await;
    assert!(updates.contains(&CallUpdate::LocalShare(None)));
}

/// The capture can end while our own start still waits for its answer.
#[tokio::test]
async fn a_lost_capture_ends_a_direct_share_that_is_still_starting() {
    let mut phase = 0u8;
    let offers = |requests: &Arc<std::sync::Mutex<Vec<String>>>| {
        let requests = requests.lock().unwrap();
        requests.iter().filter(|line| line.contains(OFFER)).count()
    };
    let updates = run_direct_share_scenario(|s, offer, commands, updates, requests| {
        match phase {
            0 => {
                offer("inactive");
                phase = 1;
            }
            1 if answered(requests) == 1 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 2;
            }
            2 if s.same_peer.is_some() => {
                assert!(s.local_video.share_live());
                let generation = s.local_video.share_generation();
                commands.send(CallCommand::ShareLost(generation)).unwrap();
                phase = 3;
            }
            3 if !s.local_video.sharing() => {
                assert!(updates.contains(&CallUpdate::LocalShare(None)));
                assert_eq!(offers(requests), 1, "the start is still open");
                offer("inactive");
                phase = 4;
            }
            4 if offers(requests) == 2 => {
                assert!(!s.local_video.sharing());
                assert!(!s.deferred_changes.contains(&Change::Share(false)));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
    for notice in [CHANGE_RUNNING_NOTICE, SHARE_REFUSED_NOTICE] {
        assert!(!updates.contains(&CallUpdate::Notice(notice.into())));
    }
}

#[tokio::test]
async fn a_lost_capture_does_not_end_the_share_that_followed_it() {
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
                let earlier = s.local_video.share_generation().wrapping_sub(1);
                commands.send(CallCommand::ShareLost(earlier)).unwrap();
                commands.send(CallCommand::SetShareSound(true)).unwrap();
                s.share_sound_wanted = false;
                phase = 2;
            }
            2 if s.share_sound_wanted => {
                assert!(s.local_video.share_live());
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// Runs a share that the mixer accepted and hands it to `then`.
async fn accepted_share(
    mut then: impl FnMut(
        &mut setup::DriveState,
        &mpsc::UnboundedSender<TrouterCallback>,
        &mpsc::UnboundedSender<CallCommand>,
        &mut Vec<CallUpdate>,
        &Arc<std::sync::Mutex<Vec<String>>>,
    ) -> bool
    + Send,
) -> Vec<Value> {
    let mut phase = 0u8;
    run_meeting_share_scenario(false, |s, callbacks, commands, updates, requests| {
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if !update_md_bodies(&requests.lock().unwrap()).is_empty()
                && !s.share_takeover.awaits_answer()
                && s.local_video.share_sending() =>
            {
                phase = 2;
                return then(s, callbacks, commands, updates, requests);
            }
            2 => return then(s, callbacks, commands, updates, requests),
            _ => {}
        }
        false
    })
    .await
    .1
}

/// A direct call can move to the mixer with the answer that a stop waited for.
#[tokio::test]
async fn a_waiting_stop_reaches_the_mixer_after_its_answer() {
    let mut stopped = false;
    let bodies = accepted_share(|s, _, _, _, requests| {
        if !stopped {
            s.local_video.stop_share();
            s.deferred_changes.push(Change::Share(false));
            stopped = true;
            return false;
        }
        if update_md_bodies(&requests.lock().unwrap()).len() < 2 {
            return false;
        }
        assert!(!s.deferred_changes.contains(&Change::Share(false)));
        true
    })
    .await;
    assert!(bodies[1].to_string().contains("recvonly"), "{}", bodies[1]);
}

#[tokio::test]
async fn a_new_share_waits_while_the_lost_one_is_withdrawn() {
    let mut lost = false;
    accepted_share(|s, _, commands, updates, _| {
        if !lost {
            s.layout = Layout::OneToOne;
            s.negotiator.answered_incoming(false);
            s.glare_resend = Some(GlareResend {
                change: Change::Camera(false),
                reply_tags: Vec::new(),
                at: Instant::now() + Duration::from_secs(300),
            });
            let generation = s.local_video.share_generation();
            commands.send(CallCommand::ShareLost(generation)).unwrap();
            commands
                .send(CallCommand::StartShare(share_source()))
                .unwrap();
            lost = true;
            return false;
        }
        if !updates.contains(&CallUpdate::Notice(CHANGE_RUNNING_NOTICE.into())) {
            return false;
        }
        assert!(!s.local_video.sharing());
        s.glare_resend = None;
        true
    })
    .await;
}

/// The direct peer keeps our line when the server's move to the mixer fails.
#[tokio::test]
async fn a_capture_lost_during_a_server_escalation_keeps_the_stop_for_the_direct_peer() {
    let mut phase = 0u8;
    let mut answer = None;
    accepted_share(|s, callbacks, commands, _, _| {
        let answer: &mut String = answer
            .get_or_insert_with(|| conference_answer_sdp(s.offered.as_ref().expect("our offer")));
        match phase {
            0 => {
                s.layout = Layout::OneToOne;
                s.is_meeting = false;
                s.negotiator.answered_incoming(false);
                let mut callback = direct_offer(answer, "inactive");
                let mut body: Value = serde_json::from_str(&callback.body).unwrap();
                body["mediaRenegotiation"]["mediaContent"]["newOffer"] = json!(true);
                body["mediaRenegotiation"]["mediaContent"]["escalationOccurring"] = json!(true);
                callback.body = body.to_string();
                callback.path =
                    format!("callAgent/{}/1/call/mediaRenegotiation/", s.links.call_id());
                callbacks.send(callback).unwrap();
                phase = 1;
            }
            1 if s.next.is_some() => {
                let generation = s.local_video.share_generation();
                commands.send(CallCommand::ShareLost(generation)).unwrap();
                phase = 2;
            }
            2 if !s.local_video.sharing() => {
                assert!(s.next.is_some());
                assert!(s.deferred_changes.contains(&Change::Share(false)));
                return true;
            }
            _ => {}
        }
        false
    })
    .await;
}

/// A new link of the mixer must not swallow a stop it has not accepted yet.
#[tokio::test]
async fn a_stop_survives_a_new_link_of_the_mixer() {
    const NEW_LINK: &str = "https://teams.microsoft.com/new-md";
    let release = Arc::new(tokio::sync::Notify::new());
    let tab = MeetingTab {
        gated_md: vec![Arc::new(GatedMd {
            request_id: 3,
            status: 200,
            body: json!({}),
            release,
        })],
        ..Default::default()
    };
    let mut phase = 0u8;
    run_meeting_share_scenario_with_tab(false, tab, |s, callbacks, commands, _, requests| {
        let sent = update_md_bodies(&requests.lock().unwrap()).len();
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if sent == 1 && !s.share_takeover.awaits_answer() => {
                commands.send(CallCommand::StopShare).unwrap();
                phase = 2;
            }
            2 if sent == 2 => {
                s.current.pending_acks = vec![PendingAnswerAck::new("1")];
                callbacks
                    .send(TrouterCallback {
                        request_id: 0,
                        content_encoding: None,
                        path: format!(
                            "callAgent/{}/1/call/mediaAcknowledgement/",
                            s.links.call_id()
                        ),
                        body: json!({"mediaAcknowledgement": {
                            "links": {"updateMediaDescriptions": NEW_LINK}
                        }})
                        .to_string(),
                    })
                    .unwrap();
                phase = 3;
            }
            3 => {
                return requests
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|request| request.contains(NEW_LINK) && request.contains("recvonly"));
            }
            _ => {}
        }
        false
    })
    .await;
}

/// The response to our answer can name a new link too. A start that is still under way goes there.
#[tokio::test]
async fn a_start_survives_a_new_link_after_our_answer() {
    const NEW_LINK: &str = "https://teams.microsoft.com/new-md";
    let release = Arc::new(tokio::sync::Notify::new());
    let tab = MeetingTab {
        gated_md: vec![Arc::new(GatedMd {
            request_id: 2,
            status: 200,
            body: json!({}),
            release: release.clone(),
        })],
        answer_md_link: Some(NEW_LINK),
        ..Default::default()
    };
    let mut phase = 0u8;
    run_meeting_share_scenario_with_tab(false, tab, |s, callbacks, commands, _, requests| {
        let requests = requests.lock().unwrap();
        match phase {
            0 => {
                commands
                    .send(CallCommand::StartShare(share_source()))
                    .unwrap();
                phase = 1;
            }
            1 if !update_md_bodies(&requests).is_empty() => {
                let answer = conference_answer_sdp(s.offered.as_ref().expect("meeting offer"));
                let mut offer = direct_offer(&answer, "sendrecv");
                offer.path = format!("callAgent/{}/1/call/mediaRenegotiation/", s.links.call_id());
                // The page sends one request at a time, so the answer waits for the start. The
                // start must stay open until the offer is being handled: accepted before, it has
                // nothing left to send to the new link.
                let peer = s.current.peer.clone();
                let remote = move || {
                    peer.current_remote_description()
                        .map(|description| description.to_string())
                };
                let before = remote();
                callbacks.send(offer).unwrap();
                let release = release.clone();
                tokio::spawn(async move {
                    while remote() == before {
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                    release.notify_one();
                });
                phase = 2;
            }
            2 => {
                return requests
                    .iter()
                    .any(|request| request.contains(NEW_LINK) && request.contains("sendonly"));
            }
            _ => {}
        }
        false
    })
    .await;
}

/// The requests of one prepared join, without the escapes of the page script.
async fn prepared_join(click: bool) -> Vec<String> {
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
        concurrent: true,
        ..Default::default()
    };
    let plan = Plan::Outgoing(CallSpec::Meeting(MeetingTarget {
        thread_id: "demo".into(),
        message_id: None,
        tenant_id: "tenant".into(),
        organizer_id: "organizer".into(),
        meeting_data: None,
    }));
    let requests = || -> Vec<String> {
        let sent = tab.requests.lock().unwrap();
        sent.iter().map(|r| r.replace('\\', "")).collect()
    };
    let (prepared, control) = PreparedCall::new();
    let runner = engine.clone();
    let run = tokio::spawn(async move { Box::pin(runner.run(plan, options, control)).await });
    let user = async {
        let joined = |r: &String| r.contains("\"preheatProperties\":1");
        while !requests().iter().any(joined) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(
            !requests()
                .iter()
                .any(|r| r.contains(ENDPOINT_STATE) || r.contains(LEAVE)),
            "nothing goes out before the click"
        );
        if !click {
            return drop(prepared);
        }
        let (handle, click) = prepared
            .join(crate::camera::CameraStart::Off, DeviceChoice::SystemDefault)
            .expect("waits for the click");
        click.send();
        while !requests().iter().any(|r| r.contains(ENDPOINT_STATE)) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        handle.commands.send(CallCommand::Hangup).unwrap();
    };
    let (ended, ()) = timeout(Duration::from_secs(60), async { tokio::join!(run, user) })
        .await
        .expect("the call ends");
    ended.unwrap().unwrap();
    requests()
}

#[tokio::test]
async fn a_prepared_join_enters_the_meeting_only_with_the_click() {
    let requests = prepared_join(true).await;
    let entered: Vec<_> = requests
        .iter()
        .filter(|r| r.contains(ENDPOINT_STATE))
        .collect();
    assert_eq!(entered.len(), 1);
    assert!(entered[0].contains("\"preheatProperties\":0"));
    assert!(entered[0].contains("\"isMuted\":true"));
}

#[tokio::test]
async fn a_cancelled_preview_leaves_without_ever_entering() {
    let requests = prepared_join(false).await;
    assert!(!requests.iter().any(|r| r.contains(ENDPOINT_STATE)));
    assert_eq!(requests.iter().filter(|r| r.contains(LEAVE)).count(), 1);
}
