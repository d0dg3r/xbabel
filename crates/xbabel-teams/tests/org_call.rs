//! Org Call from Conversation via library CallProvider + fake calling transport.
//! No browser, no real media, no tokens on disk.

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallProvider, CallState, ProviderError};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

#[test]
fn places_one_to_one_org_call_from_conversation_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);

    call.place_call("19:ada_me@unq.gbl.spaces")
        .expect("1:1 Org Call should place on fake transport");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(
        log.borrow().as_slice(),
        &["place:19:ada_me@unq.gbl.spaces".to_string()]
    );
}

#[test]
fn places_group_org_call_from_conversation_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);

    call.place_call("19:group_thread@thread.v2")
        .expect("group Org Call should place on fake transport");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(
        log.borrow().as_slice(),
        &["place:19:group_thread@thread.v2".to_string()]
    );
}

#[test]
fn answers_an_incoming_org_call() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();

    assert_eq!(call.call_state(), Some(CallState::RingingIncoming));
    call.answer().expect("answer");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(log.borrow().as_slice(), &["answer".to_string()]);
}

#[test]
fn mutes_a_connected_org_call() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();
    call.answer().expect("answer");

    call.set_muted(true).expect("mute");

    assert!(call.muted());
    assert_eq!(
        log.borrow().as_slice(),
        &["answer".to_string(), "mute:true".to_string()]
    );
}

#[test]
fn hangs_up_a_connected_org_call() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();
    call.answer().expect("answer");

    call.hangup().expect("hangup");

    assert_eq!(call.call_state(), Some(CallState::Ended));
    assert_eq!(
        log.borrow().as_slice(),
        &["answer".to_string(), "hangup".to_string()]
    );
}

#[test]
fn rejecting_incoming_org_call_ends_without_connect() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();

    call.reject().expect("reject");

    assert_eq!(call.call_state(), Some(CallState::Ended));
    assert_eq!(log.borrow().as_slice(), &["reject".to_string()]);
}

#[test]
fn place_while_connected_refuses_second_call_on_same_account() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.place_call("19:ada_me@unq.gbl.spaces").expect("first");

    let err = call
        .place_call("19:group_thread@thread.v2")
        .expect_err("second place on the same Account must fail");

    assert_eq!(
        err,
        ProviderError::new(xbabel_core::call_messages::ALREADY_ACTIVE)
    );
    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(
        log.borrow().as_slice(),
        &["place:19:ada_me@unq.gbl.spaces".to_string()]
    );
}

#[test]
fn joins_scheduled_org_teams_meeting_as_call_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    let url = "https://teams.microsoft.com/l/meetup-join/org-room";

    call.join_meeting(url)
        .expect("Org scheduled meeting joins as a Call");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(log.borrow().as_slice(), &[format!("join:{url}")]);
}

#[test]
fn connected_org_call_exposes_tiles_and_shared_screen_without_real_media() {
    use xbabel_core::{CallScreenShare, CallTile, Participant};

    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport)
        .with_media_fixture(
            vec![CallTile {
                participant: Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                },
            }],
            Some(CallScreenShare {
                participant: Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                },
            }),
        );

    call.place_call("19:ada_me@unq.gbl.spaces").expect("place");

    let media = call
        .call_media()
        .expect("connected Call exposes Hub media surface");
    assert_eq!(media.tiles.len(), 1);
    assert_eq!(media.tiles[0].participant.display_name, "Ada");
    assert_eq!(
        media
            .shared_screen
            .as_ref()
            .map(|share| share.participant.display_name.as_str()),
        Some("Ada")
    );
    assert_eq!(call.call_state(), Some(CallState::Connected));
}

#[test]
fn command_dial_audio_and_video_emit_progress_and_calling_specs() {
    use xbabel_core::{
        CallCommand, CallEvent, CallProgress, CallStartMedia, CallTarget, Participant,
    };
    use xbabel_teams::org_call::to_calling_spec;
    use xbabel_teams::teams_engine::calling::CallSpec;

    let log = Rc::new(RefCell::new(Vec::new()));
    let mut audio_call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    let target = CallTarget::People {
        conversation_id: "19:ada_me@unq.gbl.spaces".into(),
        callees: vec![Participant {
            id: "ada-oid".into(),
            display_name: "Ada Lovelace".into(),
            email: None,
        }],
    };
    audio_call
        .dispatch_call_command(CallCommand::Dial {
            target: target.clone(),
            media: CallStartMedia::Audio,
        })
        .expect("audio dial");
    assert!(!audio_call.active_camera());
    let events = audio_call.drain_call_events();
    assert!(events.contains(&CallEvent::Progress(CallProgress::Calling)));
    assert!(events.contains(&CallEvent::Progress(CallProgress::Ringing)));
    assert!(events.contains(&CallEvent::Camera(false)));
    assert!(events.contains(&CallEvent::State(CallState::Connected)));

    let mut video_call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    video_call
        .dispatch_call_command(CallCommand::Dial {
            target: target.clone(),
            media: CallStartMedia::Video,
        })
        .expect("video dial");
    assert!(video_call.active_camera());
    let video_events = video_call.drain_call_events();
    assert!(video_events.contains(&CallEvent::Camera(true)));

    let spec = to_calling_spec(&target).expect("people spec");
    match spec {
        CallSpec::People { callees, thread_id } => {
            assert_eq!(thread_id, "19:ada_me@unq.gbl.spaces");
            assert_eq!(callees.len(), 1);
            assert_eq!(callees[0].mri, "8:orgid:ada-oid");
            assert_eq!(callees[0].display_name, "Ada Lovelace");
        }
        other => panic!("expected CallSpec::People, got {other:?}"),
    }

    let meeting_target = CallTarget::Meeting {
        url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/0?context=%7B%22Tid%22%3A%22tenant-1%22%2C%22Oid%22%3A%22org-1%22%7D".into(),
        conversation_id: None,
        tenant_id: None,
        organizer_id: None,
        meeting_data_json: None, message_id: None,
    };
    match to_calling_spec(&meeting_target).expect("meeting spec") {
        CallSpec::Meeting(target) => {
            assert_eq!(target.thread_id, "19:meeting_abc@thread.v2");
            assert_eq!(target.tenant_id, "tenant-1");
            assert_eq!(target.organizer_id, "org-1");
        }
        other => panic!("expected CallSpec::Meeting, got {other:?}"),
    }
}

#[test]
fn maps_calling_engine_events_updates_and_server_mute() {
    use xbabel_core::{CallCommand, CallEndKind, CallEvent, CallProgress, CallRenegotiationKind};
    use xbabel_teams::org_call::{map_call_update, map_engine_event, to_calling_command};
    use xbabel_teams::teams_engine::calling::{
        self, CallUpdate, Caller, EndKind, EngineEvent, IncomingRing, MuteCommand, Progress,
    };

    let incoming = map_engine_event(EngineEvent::Incoming(IncomingRing {
        call_type: Default::default(),
        message_id: None,
        ring_id: 7,
        caller: Caller {
            mri: "8:orgid:ada".into(),
            display_name: "Ada Lovelace".into(),
        },
        thread_id: Some("19:ada_me@unq.gbl.spaces".into()),
        video: true,
        is_group: false,
        subject: None,
    }));
    match incoming {
        CallEvent::IncomingRing(offer) => {
            assert_eq!(offer.ring_id, 7);
            assert_eq!(offer.caller.display_name, "Ada Lovelace");
            assert_eq!(
                offer.conversation_id.as_deref(),
                Some("19:ada_me@unq.gbl.spaces")
            );
            assert!(offer.video);
        }
        other => panic!("expected IncomingRing, got {other:?}"),
    }

    let ring_ended = map_engine_event(EngineEvent::RingEnded {
        ring_id: 7,
        kind: EndKind::AnsweredElsewhere,
        answered_by: Some("Desktop".into()),
    });
    assert_eq!(
        ring_ended,
        CallEvent::RingEnded {
            ring_id: 7,
            kind: CallEndKind::AnsweredElsewhere,
            answered_by: Some("Desktop".into()),
        }
    );

    assert_eq!(
        map_call_update(CallUpdate::Progress(Progress::Ringing)),
        vec![CallEvent::Progress(CallProgress::Ringing)]
    );
    assert_eq!(
        map_call_update(CallUpdate::Muted(true)),
        vec![CallEvent::Muted(true)]
    );
    assert_eq!(
        map_call_update(CallUpdate::Muted(false)),
        vec![CallEvent::Muted(false)]
    );
    assert_eq!(
        map_call_update(CallUpdate::Camera(true)),
        vec![
            CallEvent::Camera(true),
            CallEvent::Renegotiating {
                kind: CallRenegotiationKind::Camera,
                active: true,
            },
        ]
    );
    assert_eq!(
        map_call_update(CallUpdate::ScreenShare(Some("8:orgid:ada".into()))),
        vec![
            CallEvent::ScreenShare(Some("8:orgid:ada".into())),
            CallEvent::Renegotiating {
                kind: CallRenegotiationKind::ScreenShare,
                active: true,
            },
        ]
    );

    assert_eq!(
        to_calling_command(&CallCommand::ToggleMute),
        Some(calling::CallCommand::Mute(MuteCommand::Toggle))
    );
    assert_eq!(
        to_calling_command(&CallCommand::SetMuted(false)),
        Some(calling::CallCommand::Mute(MuteCommand::Unmute))
    );
    assert_eq!(
        to_calling_command(&CallCommand::SetCamera(true)),
        Some(calling::CallCommand::SetCamera(true))
    );
    assert_eq!(
        to_calling_command(&CallCommand::Hangup),
        Some(calling::CallCommand::Hangup)
    );
}

#[test]
fn local_share_update_maps_share_source_to_hub_label() {
    use xbabel_core::{CallEvent, CallRenegotiationKind};
    use xbabel_teams::org_call::map_call_update;
    use xbabel_teams::teams_engine::calling::{self, CallUpdate};

    assert_eq!(
        map_call_update(CallUpdate::LocalShare(Some(calling::ShareSource {
            id: 7,
            kind: calling::ShareKind::Screen,
            title: String::new(),
        }))),
        vec![
            CallEvent::LocalShare(Some("Entire screen".into())),
            CallEvent::Renegotiating {
                kind: CallRenegotiationKind::ScreenShare,
                active: true,
            },
        ]
    );
    assert_eq!(
        map_call_update(CallUpdate::LocalShare(None)),
        vec![
            CallEvent::LocalShare(None),
            CallEvent::Renegotiating {
                kind: CallRenegotiationKind::ScreenShare,
                active: false,
            },
        ]
    );
}

#[tokio::test]
async fn calling_engine_bridge_places_answers_declines_and_forwards_events() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEndKind, CallEvent, CallProgress, CallStartMedia, CallTarget, Participant,
    };
    use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge};
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, Caller, EndKind,
        EngineEvent, IncomingRing, MuteCommand, Progress, call_channel,
    };

    #[derive(Clone)]
    struct FakeEngine {
        log: Arc<Mutex<Vec<String>>>,
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakeEngine {
        fn start_call(&self, spec: CallSpec, start_camera: bool) -> CallHandle {
            self.log
                .lock()
                .unwrap()
                .push(format!("start_call:camera={start_camera}:{spec:?}"));
            let (handle, control) = call_channel();
            control.send(CallUpdate::Progress(Progress::Calling));
            control.send(CallUpdate::Progress(Progress::Ringing));
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            ring_id: u64,
            mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            self.log
                .lock()
                .unwrap()
                .push(format!("accept_ring:{ring_id}:{mode:?}"));
            let active_control = Arc::clone(&self.active_control);
            Box::pin(async move {
                let (handle, control) = call_channel();
                control.send(CallUpdate::Camera(mode == AcceptMode::Video));
                control.send(CallUpdate::State(calling::CallState::Connected {
                    since: std::time::Instant::now(),
                }));
                *active_control.lock().unwrap() = Some(control);
                Some(handle)
            })
        }

        fn decline_ring(&self, ring_id: u64) {
            self.log
                .lock()
                .unwrap()
                .push(format!("decline_ring:{ring_id}"));
        }

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }
    }

    let log = Arc::new(Mutex::new(Vec::new()));
    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeEngine {
        log: Arc::clone(&log),
        active_control: Arc::clone(&active_control),
    };
    let (engine_tx, engine_rx) = mpsc::unbounded_channel();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    // Outgoing audio People call
    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada-oid".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();

    let mut seen = Vec::new();
    for _ in 0..3 {
        if let Some(ev) = event_rx.recv().await {
            seen.push(ev);
        }
    }
    assert!(seen.contains(&CallEvent::Progress(CallProgress::Calling)));
    assert!(seen.contains(&CallEvent::Progress(CallProgress::Ringing)));
    assert!(seen.contains(&CallEvent::State(CallState::Connected)));

    // Server-forced mute update arrives and toggles in reverse
    let mut control = active_control.lock().unwrap().take().unwrap();
    control.send(CallUpdate::Muted(true));
    assert_eq!(event_rx.recv().await, Some(CallEvent::Muted(true)));

    cmd_tx.send(CallCommand::ToggleMute).unwrap();
    let forwarded = control.recv().await.expect("forwarded ToggleMute");
    assert_eq!(forwarded, calling::CallCommand::Mute(MuteCommand::Toggle));

    // Incoming ring + accept Video + decline another ring
    engine_tx
        .send(EngineEvent::Incoming(IncomingRing {
            call_type: Default::default(),
            message_id: None,
            ring_id: 99,
            caller: Caller {
                mri: "8:orgid:grace".into(),
                display_name: "Grace".into(),
            },
            thread_id: Some("19:grace@unq.gbl.spaces".into()),
            video: true,
            is_group: false,
            subject: None,
        }))
        .unwrap();
    let ring_ev = event_rx.recv().await.expect("incoming ring");
    assert!(matches!(ring_ev, CallEvent::IncomingRing(ref o) if o.ring_id == 99));

    cmd_tx
        .send(CallCommand::Answer {
            ring_id: 99,
            media: CallStartMedia::Video,
        })
        .unwrap();
    let mut after_accept = Vec::new();
    for _ in 0..3 {
        if let Some(ev) = event_rx.recv().await {
            after_accept.push(ev);
        }
    }
    assert!(after_accept.contains(&CallEvent::Camera(true)));
    assert!(after_accept.contains(&CallEvent::State(CallState::Connected)));

    cmd_tx.send(CallCommand::Decline { ring_id: 100 }).unwrap();
    engine_tx
        .send(EngineEvent::RingEnded {
            ring_id: 100,
            kind: EndKind::Declined,
            answered_by: None,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::RingEnded {
            ring_id: 100,
            kind: CallEndKind::Declined,
            answered_by: None,
        })
    );

    let recorded = log.lock().unwrap().clone();
    assert!(
        recorded
            .iter()
            .any(|entry| entry.contains("start_call:camera=false"))
    );
    assert!(recorded.iter().any(|entry| entry == "accept_ring:99:Video"));
    assert!(recorded.iter().any(|entry| entry == "decline_ring:100"));
}

#[test]
fn live_call_provider_dispatches_commands_and_tracks_state() {
    use tokio::sync::mpsc;
    use xbabel_core::{CallCommand, CallEvent, CallStartMedia, IncomingCallOffer, Participant};
    use xbabel_teams::org_call::TeamsOrgLiveCallProvider;

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel();
    let (ev_tx, ev_rx) = mpsc::unbounded_channel();
    let mut provider =
        TeamsOrgLiveCallProvider::new(AccountId("teams:org:1".into()), cmd_tx, ev_rx);

    provider
        .place_call_with_media("19:ada_me@unq.gbl.spaces", CallStartMedia::Video)
        .expect("place video");
    assert_eq!(provider.call_state(), Some(CallState::Dialing));
    assert!(provider.active_camera());
    let dial = cmd_rx.try_recv().expect("dial cmd");
    assert!(matches!(
        dial,
        CallCommand::Dial {
            media: CallStartMedia::Video,
            ..
        }
    ));

    ev_tx.send(CallEvent::State(CallState::Connected)).unwrap();
    ev_tx.send(CallEvent::Muted(true)).unwrap();
    let drained = provider.drain_call_events();
    assert_eq!(drained.len(), 2);
    assert_eq!(provider.call_state(), Some(CallState::Connected));
    assert!(provider.is_muted());

    provider.set_muted(false).expect("unmute");
    assert!(!provider.is_muted());
    assert_eq!(cmd_rx.try_recv().unwrap(), CallCommand::SetMuted(false));

    provider.hangup().expect("hangup");
    assert_eq!(provider.call_state(), Some(CallState::Ended));
    assert_eq!(cmd_rx.try_recv().unwrap(), CallCommand::Hangup);

    // Incoming ring offer records ring_id so answer_with_media targets that ring.
    ev_tx
        .send(CallEvent::IncomingRing(IncomingCallOffer {
            ring_id: 55,
            caller: Participant {
                id: "8:orgid:grace".into(),
                display_name: "Grace".into(),
                email: None,
            },
            conversation_id: Some("19:grace@unq.gbl.spaces".into()),
            video: false,
            is_group: false,
            subject: None,
        }))
        .unwrap();
    let _ = provider.drain_call_events();
    assert_eq!(provider.call_state(), Some(CallState::RingingIncoming));

    provider
        .answer_with_media(CallStartMedia::Audio)
        .expect("answer audio");
    assert_eq!(
        cmd_rx.try_recv().unwrap(),
        CallCommand::Answer {
            ring_id: 55,
            media: CallStartMedia::Audio,
        }
    );
}

fn engine_camera(key: &str, name: &str) -> xbabel_teams::teams_engine::calling::CameraDevice {
    xbabel_teams::teams_engine::calling::CameraDevice {
        key: key.into(),
        name: name.into(),
        dshow_alias: None,
    }
}

#[test]
fn maps_camera_devices_and_video_stopped_across_core_seam() {
    use xbabel_core::{CallCommand, CallEvent, CameraDevice, DeviceChoice, VideoKey};
    use xbabel_teams::org_call::{map_call_update, to_calling_command};
    use xbabel_teams::teams_engine::calling::{self, CallUpdate};

    let webcam = engine_camera("0", "Integrated Webcam");
    assert_eq!(
        map_call_update(CallUpdate::Cameras(vec![webcam])),
        vec![CallEvent::Cameras(vec![CameraDevice {
            key: "0".into(),
            name: "Integrated Webcam".into(),
        }])]
    );

    assert_eq!(
        map_call_update(CallUpdate::VideoStopped(calling::VideoKey::Person(
            "8:orgid:ada".into(),
        ))),
        vec![CallEvent::VideoStopped(VideoKey::Participant(
            "8:orgid:ada".into(),
        ))]
    );
    assert_eq!(
        map_call_update(CallUpdate::VideoStopped(calling::VideoKey::Screen)),
        vec![CallEvent::VideoStopped(VideoKey::Screen)]
    );
    assert_eq!(
        map_call_update(CallUpdate::VideoStopped(calling::VideoKey::LocalCamera)),
        vec![CallEvent::VideoStopped(VideoKey::LocalCamera)]
    );

    assert_eq!(
        to_calling_command(&CallCommand::SelectCamera(
            DeviceChoice::Device("0".into(),)
        )),
        Some(calling::CallCommand::SelectCamera(
            calling::DeviceChoice::Device("0".into()),
        ))
    );
    assert_eq!(
        to_calling_command(&CallCommand::SelectCamera(DeviceChoice::SystemDefault)),
        Some(calling::CallCommand::SelectCamera(
            calling::DeviceChoice::SystemDefault,
        ))
    );
}

#[tokio::test]
async fn calling_engine_bridge_streams_bgra_video_frames_and_video_stopped() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEvent, CallStartMedia, CallTarget, Participant, VideoKey, VideoPicture,
    };
    use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge};
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, call_channel,
    };

    #[derive(Clone)]
    struct FakeVideoEngine {
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakeVideoEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }
    }

    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeVideoEngine {
        active_control: Arc::clone(&active_control),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Video,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );

    let control = active_control
        .lock()
        .unwrap()
        .take()
        .expect("active control");
    let remote_pic = calling::VideoPicture::solid(4, 2, 10, 20, 30);
    let screen_pic = calling::VideoPicture::solid(2, 2, 40, 50, 60);
    let local_pic = calling::VideoPicture::solid(2, 2, 70, 80, 90);
    control.video.publish(
        calling::VideoKey::Person("8:orgid:ada".into()),
        remote_pic.clone(),
    );
    control
        .video
        .publish(calling::VideoKey::Screen, screen_pic.clone());
    control
        .video
        .publish(calling::VideoKey::LocalCamera, local_pic.clone());

    let ready = tokio::time::timeout(std::time::Duration::from_millis(250), event_rx.recv())
        .await
        .expect("timed out waiting for CallEvent::VideoReady")
        .expect("video ready event");
    match ready {
        CallEvent::VideoReady(frames) => {
            assert_eq!(frames.len(), 3);
            assert!(frames.contains(&(
                VideoKey::Participant("8:orgid:ada".into()),
                VideoPicture {
                    width: 4,
                    height: 2,
                    bgra: remote_pic.bgra,
                }
            )));
            assert!(frames.contains(&(
                VideoKey::Screen,
                VideoPicture {
                    width: 2,
                    height: 2,
                    bgra: screen_pic.bgra,
                }
            )));
            assert!(frames.contains(&(
                VideoKey::LocalCamera,
                VideoPicture {
                    width: 2,
                    height: 2,
                    bgra: local_pic.bgra,
                }
            )));
        }
        other => panic!("expected CallEvent::VideoReady, got {other:?}"),
    }

    control.send(CallUpdate::VideoStopped(calling::VideoKey::Person(
        "8:orgid:ada".into(),
    )));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::VideoStopped(VideoKey::Participant(
            "8:orgid:ada".into(),
        )))
    );
}

#[tokio::test]
async fn calling_engine_bridge_lists_and_selects_cameras_and_renegotiates() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEvent, CallRenegotiationKind, CallStartMedia, CallTarget, CameraDevice,
        DeviceChoice, Participant,
    };
    use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge};
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, call_channel,
    };

    #[derive(Clone)]
    struct FakeCameraEngine {
        log: Arc<Mutex<Vec<String>>>,
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakeCameraEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }

        fn list_cameras(
            &self,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = Vec<calling::CameraDevice>> + Send + '_>,
        > {
            Box::pin(async {
                vec![
                    engine_camera("cam-1", "Built-in Camera"),
                    engine_camera("cam-2", "Logitech Brio"),
                ]
            })
        }

        fn set_default_camera(&self, camera: calling::DeviceChoice) {
            self.log
                .lock()
                .unwrap()
                .push(format!("default_camera:{camera:?}"));
        }
    }

    let log = Arc::new(Mutex::new(Vec::new()));
    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeCameraEngine {
        log: Arc::clone(&log),
        active_control: Arc::clone(&active_control),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    // Enumerate cameras before/during call.
    cmd_tx.send(CallCommand::ListCameras).unwrap();
    let cams = tokio::time::timeout(std::time::Duration::from_millis(250), event_rx.recv())
        .await
        .expect("timed out waiting for CallEvent::Cameras")
        .expect("cameras event");
    assert_eq!(
        cams,
        CallEvent::Cameras(vec![
            CameraDevice {
                key: "cam-1".into(),
                name: "Built-in Camera".into(),
            },
            CameraDevice {
                key: "cam-2".into(),
                name: "Logitech Brio".into(),
            },
        ])
    );

    // Place audio call, select camera, and toggle camera on (renegotiation).
    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );

    let mut control = active_control.lock().unwrap().take().expect("control");
    cmd_tx
        .send(CallCommand::SelectCamera(DeviceChoice::Device(
            "cam-2".into(),
        )))
        .unwrap();
    let forwarded_select =
        tokio::time::timeout(std::time::Duration::from_millis(250), control.recv())
            .await
            .expect("timed out waiting for SelectCamera")
            .expect("select camera cmd");
    assert_eq!(
        forwarded_select,
        calling::CallCommand::SelectCamera(calling::DeviceChoice::Device("cam-2".into()))
    );
    assert!(
        log.lock()
            .unwrap()
            .iter()
            .any(|entry| entry.contains("default_camera:Device(\"cam-2\")"))
    );

    cmd_tx.send(CallCommand::SetCamera(true)).unwrap();
    let forwarded_toggle =
        tokio::time::timeout(std::time::Duration::from_millis(250), control.recv())
            .await
            .expect("timed out waiting for SetCamera(true)")
            .expect("set camera cmd");
    assert_eq!(forwarded_toggle, calling::CallCommand::SetCamera(true));

    control.send(CallUpdate::Camera(true));
    assert_eq!(event_rx.recv().await, Some(CallEvent::Camera(true)));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Renegotiating {
            kind: CallRenegotiationKind::Camera,
            active: true,
        })
    );
}

#[test]
fn org_library_call_lists_selects_and_toggles_camera() {
    use xbabel_core::{CallCommand, CallEvent, CameraDevice, DeviceChoice};

    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    )
    .with_cameras_fixture(vec![CameraDevice {
        key: "0".into(),
        name: "USB Camera".into(),
    }]);

    call.dispatch_call_command(CallCommand::ListCameras)
        .expect("list cameras");
    let events = call.drain_call_events();
    assert_eq!(
        events,
        vec![CallEvent::Cameras(vec![CameraDevice {
            key: "0".into(),
            name: "USB Camera".into(),
        }])]
    );

    call.dispatch_call_command(CallCommand::SelectCamera(DeviceChoice::Device("0".into())))
        .expect("select camera");
    call.dispatch_call_command(CallCommand::SetCamera(true))
        .expect("enable camera");
    assert!(call.active_camera());
    call.dispatch_call_command(CallCommand::SetCamera(false))
        .expect("disable camera");
    assert!(!call.active_camera());

    assert_eq!(
        log.borrow().as_slice(),
        &[
            "list_cameras".to_string(),
            "select_camera:0".to_string(),
            "camera:true".to_string(),
            "camera:false".to_string(),
        ]
    );
}

#[tokio::test]
async fn wayland_share_picker_uses_portal_without_listing_sources() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEvent, CallStartMedia, CallTarget, Participant, ShareKind, SharePicker,
    };
    use xbabel_teams::org_call::{
        OrgCallEnginePort, share_picker_for_wayland, spawn_org_call_bridge,
    };
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, call_channel,
    };

    assert_eq!(
        share_picker_for_wayland(Some("wayland-0")),
        SharePicker::Portal
    );

    #[derive(Clone)]
    struct FakePortalEngine {
        listed_sources: Arc<AtomicBool>,
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakePortalEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }

        fn share_picker(&self) -> calling::SharePicker {
            calling::SharePicker::Portal
        }

        fn list_share_sources(&self) -> Vec<calling::ShareSource> {
            self.listed_sources.store(true, Ordering::SeqCst);
            Vec::new()
        }
    }

    let listed_sources = Arc::new(AtomicBool::new(false));
    let active_control = Arc::new(Mutex::new(None));
    let engine = FakePortalEngine {
        listed_sources: Arc::clone(&listed_sources),
        active_control: Arc::clone(&active_control),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );
    let mut control = active_control.lock().unwrap().take().expect("control");

    cmd_tx.send(CallCommand::RefreshShareSources).unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::SharePicker(SharePicker::Portal))
    );
    assert_eq!(event_rx.recv().await, Some(CallEvent::ShareSources(vec![])));
    assert!(
        !listed_sources.load(Ordering::SeqCst),
        "Wayland Portal must not invoke list_share_sources()"
    );

    cmd_tx
        .send(CallCommand::StartPortalShare(ShareKind::Screen))
        .unwrap();
    let forwarded = tokio::time::timeout(std::time::Duration::from_millis(250), control.recv())
        .await
        .expect("timed out waiting for StartPortalShare")
        .expect("start portal share cmd");
    assert_eq!(
        forwarded,
        calling::CallCommand::StartPortalShare(calling::ShareKind::Screen)
    );
}

#[tokio::test]
async fn x11_share_picker_lists_sources_and_starts_selected_share() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEvent, CallStartMedia, CallTarget, Participant, ShareKind, SharePicker,
        ShareSource,
    };
    use xbabel_teams::org_call::{
        OrgCallEnginePort, map_call_update, share_picker_for_wayland, spawn_org_call_bridge,
    };
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, call_channel,
    };

    assert_eq!(share_picker_for_wayland(None), SharePicker::List);
    assert_eq!(share_picker_for_wayland(Some("")), SharePicker::List);
    assert_eq!(
        map_call_update(CallUpdate::SharePicker(calling::SharePicker::List)),
        vec![CallEvent::SharePicker(SharePicker::List)]
    );

    #[derive(Clone)]
    struct FakeX11Engine {
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakeX11Engine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }

        fn share_picker(&self) -> calling::SharePicker {
            calling::SharePicker::List
        }

        fn list_share_sources(&self) -> Vec<calling::ShareSource> {
            vec![
                calling::ShareSource {
                    id: 10,
                    kind: calling::ShareKind::Screen,
                    title: "Display 1".into(),
                },
                calling::ShareSource {
                    id: 42,
                    kind: calling::ShareKind::Window,
                    title: "Terminal".into(),
                },
            ]
        }
    }

    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeX11Engine {
        active_control: Arc::clone(&active_control),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );
    let mut control = active_control.lock().unwrap().take().expect("control");

    cmd_tx.send(CallCommand::RefreshShareSources).unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::SharePicker(SharePicker::List))
    );
    let expected_source = ShareSource {
        id: 42,
        kind: ShareKind::Window,
        title: "Terminal".into(),
    };
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::ShareSources(vec![
            ShareSource {
                id: 10,
                kind: ShareKind::Screen,
                title: "Display 1".into(),
            },
            expected_source.clone(),
        ]))
    );

    cmd_tx
        .send(CallCommand::StartShare(expected_source))
        .unwrap();
    let forwarded = tokio::time::timeout(std::time::Duration::from_millis(250), control.recv())
        .await
        .expect("timed out waiting for StartShare")
        .expect("start share cmd");
    assert_eq!(
        forwarded,
        calling::CallCommand::StartShare(calling::ShareSource {
            id: 42,
            kind: calling::ShareKind::Window,
            title: "Terminal".into(),
        })
    );
}

#[tokio::test]
async fn mid_call_screen_share_start_stop_renegotiates_and_separates_screen_video_key() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEvent, CallMediaSurface, CallRenegotiationKind, CallScreenShare,
        CallStartMedia, CallTarget, CallTile, Participant, ShareKind, ShareSource, VideoKey,
        VideoPicture,
    };
    use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge};
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, RosterEntry,
        call_channel,
    };

    #[derive(Clone)]
    struct FakeShareEngine {
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakeShareEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }
    }

    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeShareEngine {
        active_control: Arc::clone(&active_control),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );
    let mut control = active_control.lock().unwrap().take().expect("control");

    // Mid-call local share start -> renegotiation + LocalShare + LocalScreen frames.
    cmd_tx
        .send(CallCommand::StartShare(ShareSource {
            id: 1,
            kind: ShareKind::Screen,
            title: "Entire screen".into(),
        }))
        .unwrap();
    assert_eq!(
        control.recv().await,
        Some(calling::CallCommand::StartShare(calling::ShareSource {
            id: 1,
            kind: calling::ShareKind::Screen,
            title: "Entire screen".into(),
        }))
    );
    control.send(CallUpdate::LocalShare(Some(calling::ShareSource {
        id: 1,
        kind: calling::ShareKind::Screen,
        title: "Entire screen".into(),
    })));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::LocalShare(Some("Entire screen".into())))
    );
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Renegotiating {
            kind: CallRenegotiationKind::ScreenShare,
            active: true,
        })
    );

    // Mid-call local share stop -> StopShare command + LocalShare(None) + Renegotiating(false).
    cmd_tx.send(CallCommand::StopShare).unwrap();
    assert_eq!(control.recv().await, Some(calling::CallCommand::StopShare));
    control.send(CallUpdate::LocalShare(None));
    assert_eq!(event_rx.recv().await, Some(CallEvent::LocalShare(None)));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Renegotiating {
            kind: CallRenegotiationKind::ScreenShare,
            active: false,
        })
    );

    // Remote ScreenShare + VideoKey::Screen stay separate from Participant camera tiles.
    control.send(CallUpdate::Roster(vec![RosterEntry {
        mri: "8:orgid:ada".into(),
        display_name: "Ada Lovelace".into(),
        role: Some(calling::MeetingRole::Presenter),
        sharing: true,
        has_video: true,
        ..Default::default()
    }]));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Media(CallMediaSurface {
            tiles: vec![CallTile {
                participant: Participant {
                    id: "8:orgid:ada".into(),
                    display_name: "Ada Lovelace".into(),
                    email: None,
                },
            }],
            shared_screen: Some(CallScreenShare {
                participant: Participant {
                    id: "8:orgid:ada".into(),
                    display_name: "Ada Lovelace".into(),
                    email: None,
                },
            }),
        }))
    );
    assert_eq!(event_rx.recv().await, Some(CallEvent::Lobby(Vec::new())));
    control.send(CallUpdate::ScreenShare(Some("8:orgid:ada".into())));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::ScreenShare(Some("8:orgid:ada".into())))
    );
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Renegotiating {
            kind: CallRenegotiationKind::ScreenShare,
            active: true,
        })
    );

    let cam_pic = calling::VideoPicture::solid(2, 2, 10, 20, 30);
    let screen_pic = calling::VideoPicture::solid(4, 2, 40, 50, 60);
    control.video.publish(
        calling::VideoKey::Person("8:orgid:ada".into()),
        cam_pic.clone(),
    );
    control
        .video
        .publish(calling::VideoKey::Screen, screen_pic.clone());
    let ready = event_rx.recv().await.expect("video ready");
    match ready {
        CallEvent::VideoReady(frames) => {
            assert!(frames.contains(&(
                VideoKey::Participant("8:orgid:ada".into()),
                VideoPicture {
                    width: 2,
                    height: 2,
                    bgra: cam_pic.bgra,
                }
            )));
            assert!(frames.contains(&(
                VideoKey::Screen,
                VideoPicture {
                    width: 4,
                    height: 2,
                    bgra: screen_pic.bgra,
                }
            )));
        }
        other => panic!("expected VideoReady, got {other:?}"),
    }
}

#[tokio::test]
async fn linux_set_share_sound_stays_disabled_in_v1() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{CallCommand, CallEvent, CallStartMedia, CallTarget, Participant};
    use xbabel_teams::org_call::{
        OrgCallEnginePort, TeamsOrgLiveCallProvider, spawn_org_call_bridge, to_calling_command,
    };
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, call_channel,
    };

    if cfg!(target_os = "linux") {
        assert_eq!(to_calling_command(&CallCommand::SetShareSound(true)), None);
    }
    assert_eq!(
        to_calling_command(&CallCommand::SetShareSound(false)),
        Some(calling::CallCommand::SetShareSound(false))
    );

    let log = Rc::new(RefCell::new(Vec::new()));
    let mut lib_call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    if cfg!(target_os = "linux") {
        assert!(
            lib_call
                .dispatch_call_command(CallCommand::SetShareSound(true))
                .is_err()
        );
    }

    let (tx, mut rx) = mpsc::unbounded_channel();
    let (_ev_tx, ev_rx) = mpsc::unbounded_channel();
    let mut live = TeamsOrgLiveCallProvider::new(AccountId("teams-org".into()), tx, ev_rx);
    if cfg!(target_os = "linux") {
        assert!(
            live.dispatch_call_command(CallCommand::SetShareSound(true))
                .is_err()
        );
        assert!(rx.try_recv().is_err());
    }

    #[derive(Clone)]
    struct FakeAudioShareEngine {
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakeAudioShareEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }
    }

    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeAudioShareEngine {
        active_control: Arc::clone(&active_control),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );
    let mut control = active_control.lock().unwrap().take().expect("control");

    if cfg!(target_os = "linux") {
        cmd_tx.send(CallCommand::SetShareSound(true)).unwrap();
        let ev = event_rx.recv().await.expect("notice event");
        assert!(matches!(ev, CallEvent::Notice(_)));
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(50), control.recv())
                .await
                .is_err(),
            "Linux SetShareSound(true) must never reach calling::CallControl"
        );
    }
}

#[tokio::test]
async fn mic_settings_default_to_auto_deepfilternet_and_map_low_and_off_music_mode() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEvent, CallStartMedia, CallTarget, MicSettings, NoiseSuppression,
        Participant,
    };
    use xbabel_teams::org_call::{
        OrgCallEnginePort, map_mic_settings, spawn_org_call_bridge, to_calling_command,
        to_calling_mic_settings,
    };
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, call_channel,
    };

    // Default MicSettings uses Auto (DeepFilterNet3) with device track + automatic WebRTC-NS fallback.
    let default_mic = MicSettings::default();
    assert_eq!(default_mic.noise_suppression, NoiseSuppression::Auto);
    assert!(!default_mic.music_mode);
    let calling_auto = to_calling_mic_settings(default_mic);
    assert!(calling_auto.uses_device_track());
    assert!(calling_auto.ml_noise_suppression());
    assert_eq!(map_mic_settings(calling_auto), default_mic);

    // Low has no engine level of its own any more: noise suppression stays on, on the device track.
    let low_mic = MicSettings {
        noise_suppression: NoiseSuppression::Low,
        music_mode: false,
    };
    let calling_low = to_calling_mic_settings(low_mic);
    assert!(calling_low.uses_device_track() && calling_low.noise_suppression);

    // Off / music mode disables noise suppression and switches to the software chain.
    let music_mic = MicSettings {
        noise_suppression: NoiseSuppression::Off,
        music_mode: true,
    };
    let calling_music = to_calling_mic_settings(music_mic);
    assert!(!calling_music.uses_device_track());
    assert!(!calling_music.ml_noise_suppression());
    assert!(calling_music.music_mode);
    assert_eq!(map_mic_settings(calling_music), music_mic);
    assert_eq!(
        to_calling_command(&CallCommand::SetMicSettings(music_mic)),
        Some(calling::CallCommand::SetMicSettings(calling_music))
    );

    #[derive(Clone)]
    struct FakeMicEngine {
        active_control: Arc<Mutex<Option<CallControl>>>,
        default_mics: Arc<Mutex<Vec<calling::MicSettings>>>,
    }

    impl OrgCallEnginePort for FakeMicEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }

        fn set_default_mic(&self, mic: calling::MicSettings) {
            self.default_mics.lock().unwrap().push(mic);
        }
    }

    let active_control = Arc::new(Mutex::new(None));
    let default_mics = Arc::new(Mutex::new(Vec::new()));
    let engine = FakeMicEngine {
        active_control: Arc::clone(&active_control),
        default_mics: Arc::clone(&default_mics),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );
    let mut control = active_control.lock().unwrap().take().expect("control");

    cmd_tx.send(CallCommand::SetMicSettings(low_mic)).unwrap();
    assert_eq!(
        control.recv().await,
        Some(calling::CallCommand::SetMicSettings(calling_low))
    );
    assert_eq!(event_rx.recv().await, Some(CallEvent::MicSettings(low_mic)));

    cmd_tx.send(CallCommand::SetMicSettings(music_mic)).unwrap();
    assert_eq!(
        control.recv().await,
        Some(calling::CallCommand::SetMicSettings(calling_music))
    );
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::MicSettings(music_mic))
    );
    assert_eq!(
        default_mics.lock().unwrap().as_slice(),
        &[calling_low, calling_music]
    );
}

#[tokio::test]
async fn audio_devices_refresh_and_input_output_selection_bridge_across_core_seam() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        AudioDevice, CallCommand, CallEvent, CallStartMedia, CallTarget, DeviceChoice, DeviceLists,
        Participant,
    };
    use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge, to_calling_command};
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, call_channel,
    };

    assert_eq!(
        to_calling_command(&CallCommand::SelectInput(DeviceChoice::Device(
            "mic-1".into()
        ))),
        Some(calling::CallCommand::SelectInput(
            calling::DeviceChoice::Device("mic-1".into())
        ))
    );
    assert_eq!(
        to_calling_command(&CallCommand::SelectOutput(DeviceChoice::Device(
            "spk-2".into()
        ))),
        Some(calling::CallCommand::SelectOutput(
            calling::DeviceChoice::Device("spk-2".into())
        ))
    );
    assert_eq!(
        to_calling_command(&CallCommand::RefreshDevices),
        Some(calling::CallCommand::RefreshDevices)
    );

    #[derive(Clone)]
    struct FakeAudioDeviceEngine {
        active_control: Arc<Mutex<Option<CallControl>>>,
        idle_devices: calling::DeviceLists,
    }

    impl OrgCallEnginePort for FakeAudioDeviceEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }

        fn list_audio_devices(
            &self,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = calling::DeviceLists> + Send + '_>>
        {
            let lists = self.idle_devices.clone();
            Box::pin(async move { lists })
        }
    }

    let idle_devices = calling::DeviceLists {
        inputs: vec![calling::AudioDevice {
            index: 1,
            guid: "usb-mic-1".into(),
            name: "Shure MV7".into(),
        }],
        outputs: vec![calling::AudioDevice {
            index: 2,
            guid: "".into(),
            name: "USB Headset".into(),
        }],
    };
    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeAudioDeviceEngine {
        active_control: Arc::clone(&active_control),
        idle_devices,
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    // RefreshDevices before an active call queries engine.list_audio_devices().
    cmd_tx.send(CallCommand::RefreshDevices).unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Devices(DeviceLists {
            inputs: vec![AudioDevice {
                index: 1,
                key: "usb-mic-1".into(),
                name: "Shure MV7".into(),
            }],
            outputs: vec![AudioDevice {
                index: 2,
                key: "USB Headset".into(),
                name: "USB Headset".into(),
            }],
        }))
    );

    // Dial an active call; RefreshDevices, SelectInput, SelectOutput forward to CallControl.
    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );
    let mut control = active_control.lock().unwrap().take().expect("control");

    cmd_tx.send(CallCommand::RefreshDevices).unwrap();
    assert_eq!(
        control.recv().await,
        Some(calling::CallCommand::RefreshDevices)
    );

    control.send(CallUpdate::Devices(calling::DeviceLists {
        inputs: vec![calling::AudioDevice {
            index: 3,
            guid: "bt-mic".into(),
            name: "Jabra Evolve2".into(),
        }],
        outputs: vec![calling::AudioDevice {
            index: 4,
            guid: "bt-spk".into(),
            name: "Jabra Evolve2 Speakers".into(),
        }],
    }));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Devices(DeviceLists {
            inputs: vec![AudioDevice {
                index: 3,
                key: "bt-mic".into(),
                name: "Jabra Evolve2".into(),
            }],
            outputs: vec![AudioDevice {
                index: 4,
                key: "bt-spk".into(),
                name: "Jabra Evolve2 Speakers".into(),
            }],
        }))
    );

    cmd_tx
        .send(CallCommand::SelectInput(DeviceChoice::Device(
            "bt-mic".into(),
        )))
        .unwrap();
    assert_eq!(
        control.recv().await,
        Some(calling::CallCommand::SelectInput(
            calling::DeviceChoice::Device("bt-mic".into())
        ))
    );

    cmd_tx
        .send(CallCommand::SelectOutput(DeviceChoice::Device(
            "bt-spk".into(),
        )))
        .unwrap();
    assert_eq!(
        control.recv().await,
        Some(calling::CallCommand::SelectOutput(
            calling::DeviceChoice::Device("bt-spk".into())
        ))
    );

    control.send(CallUpdate::Selected {
        input: calling::DeviceChoice::Device("bt-mic".into()),
        output: calling::DeviceChoice::Device("bt-spk".into()),
    });
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::SelectedAudioDevices {
            input: DeviceChoice::Device("bt-mic".into()),
            output: DeviceChoice::Device("bt-spk".into()),
        })
    );
}

#[tokio::test]
async fn call_health_update_maps_network_level_rtt_packet_loss_and_limitation() {
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;
    use xbabel_core::{
        CallCommand, CallEvent, CallHealth, CallHealthLimitation, CallStartMedia, CallTarget,
        NetworkLevel, Participant,
    };
    use xbabel_teams::org_call::{OrgCallEnginePort, map_call_health, spawn_org_call_bridge};
    use xbabel_teams::teams_engine::calling::{
        self, AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, EngineEvent, HealthSample,
        Limitation, MediaPath, TransportDetails, call_channel,
    };

    let good_calling = calling::CallHealth {
        level: calling::NetworkLevel::Good,
        cpu_limited: false,
        sample: HealthSample {
            loss_percent: 0.4,
            round_trip_ms: 28.4,
            jitter_ms: 4.2,
            sent_kbps: 120.0,
            received_kbps: 130.0,
            limitation: Limitation::None,
        },
        transport: TransportDetails::default(),
        path: MediaPath::Direct,
    };
    assert_eq!(
        map_call_health(&good_calling),
        CallHealth {
            level: NetworkLevel::Good,
            round_trip_ms: 28,
            packet_loss_tenths_percent: 4,
            jitter_ms: 4,
            cpu_limited: false,
            limitation: CallHealthLimitation::None,
        }
    );

    #[derive(Clone)]
    struct FakeHealthEngine {
        active_control: Arc<Mutex<Option<CallControl>>>,
    }

    impl OrgCallEnginePort for FakeHealthEngine {
        fn start_call(&self, _spec: CallSpec, _start_camera: bool) -> CallHandle {
            let (handle, control) = call_channel();
            control.send(CallUpdate::State(calling::CallState::Connected {
                since: std::time::Instant::now(),
            }));
            *self.active_control.lock().unwrap() = Some(control);
            handle
        }

        fn accept_ring(
            &self,
            _ring_id: u64,
            _mode: AcceptMode,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>>
        {
            Box::pin(async { None })
        }

        fn decline_ring(&self, _ring_id: u64) {}

        fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
            Box::pin(async {})
        }
    }

    let active_control = Arc::new(Mutex::new(None));
    let engine = FakeHealthEngine {
        active_control: Arc::clone(&active_control),
    };
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel::<EngineEvent>();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let cmd_tx = spawn_org_call_bridge(engine, engine_rx, event_tx);

    cmd_tx
        .send(CallCommand::Dial {
            target: CallTarget::People {
                conversation_id: "19:ada_me@unq.gbl.spaces".into(),
                callees: vec![Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                }],
            },
            media: CallStartMedia::Audio,
        })
        .unwrap();
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::State(CallState::Connected))
    );
    let control = active_control.lock().unwrap().take().expect("control");

    control.send(CallUpdate::Health(calling::CallHealth {
        level: calling::NetworkLevel::Poor,
        cpu_limited: false,
        sample: HealthSample {
            loss_percent: 6.5,
            round_trip_ms: 412.6,
            jitter_ms: 35.1,
            sent_kbps: 64.0,
            received_kbps: 64.0,
            limitation: Limitation::Bandwidth,
        },
        transport: TransportDetails::default(),
        path: MediaPath::Mixer,
    }));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Health(CallHealth {
            level: NetworkLevel::Poor,
            round_trip_ms: 413,
            packet_loss_tenths_percent: 65,
            jitter_ms: 35,
            cpu_limited: false,
            limitation: CallHealthLimitation::Bandwidth,
        }))
    );

    control.send(CallUpdate::Health(calling::CallHealth {
        level: calling::NetworkLevel::Bad,
        cpu_limited: true,
        sample: HealthSample {
            loss_percent: 12.8,
            round_trip_ms: 610.0,
            jitter_ms: 52.0,
            sent_kbps: 32.0,
            received_kbps: 32.0,
            limitation: Limitation::Cpu,
        },
        transport: TransportDetails::default(),
        path: MediaPath::Direct,
    }));
    assert_eq!(
        event_rx.recv().await,
        Some(CallEvent::Health(CallHealth {
            level: NetworkLevel::Bad,
            round_trip_ms: 610,
            packet_loss_tenths_percent: 128,
            jitter_ms: 52,
            cpu_limited: true,
            limitation: CallHealthLimitation::Cpu,
        }))
    );
}

struct BareTransport;

impl xbabel_teams::org_call::OrgCallTransport for BareTransport {
    fn place(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn optional_transport_capabilities_default_to_unsupported_not_silent_ok() {
    use xbabel_core::{DeviceChoice, MicSettings, ProviderErrorKind, ShareKind, ShareSource};
    use xbabel_teams::org_call::OrgCallTransport;

    let mut t = BareTransport;
    let kinds = [
        t.set_mic_settings(&MicSettings::default()).err(),
        t.select_input(&DeviceChoice::SystemDefault).err(),
        t.select_output(&DeviceChoice::SystemDefault).err(),
        t.refresh_devices().err(),
        t.set_camera(true).err(),
        t.select_camera(&DeviceChoice::SystemDefault).err(),
        t.list_cameras().err(),
        t.list_share_sources().err(),
        t.start_portal_share(ShareKind::Screen).err(),
        t.start_share(&ShareSource {
            id: 0,
            kind: ShareKind::Screen,
            title: String::new(),
        })
        .err(),
        t.stop_share().err(),
        t.set_share_sound(true).err(),
    ];
    for err in kinds {
        let err = err.expect("optional capability must not silently succeed");
        assert_eq!(err.kind, ProviderErrorKind::Unsupported);
    }
}
