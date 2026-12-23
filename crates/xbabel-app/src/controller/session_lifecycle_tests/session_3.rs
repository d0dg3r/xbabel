use super::*;

#[test]
fn an_incoming_call_during_a_borrowed_meeting_stage_stays_on_that_stage() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let personal = personal_account_id(&hub);
    hub.cached_events.push(teams_meeting(personal.clone()));
    hub.join_event_meeting("meet", 11).expect("borrow");
    let launches_while_borrowed = spawn.commands().len();

    hub.receive_incoming_call(&personal, 12);

    assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
    assert!(hub.incoming_call_on_meeting_stage());
    assert!(hub.call_banner().is_none());
    assert_eq!(
        hub.active_stage().map(|stage| stage.event_id.as_str()),
        Some("meet")
    );
    assert_eq!(
        spawn.commands().len(),
        launches_while_borrowed,
        "an incoming Call does not replace the MeetingStage"
    );
    let latest = spawn.commands().pop().expect("meeting launch");
    assert!(
        latest
            .args
            .iter()
            .any(|arg| { arg == "--app=https://teams.microsoft.com/l/meetup-join/abc" })
    );
}

#[test]
fn the_other_account_keeps_its_session_through_a_call_and_a_meeting_stage() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    let personal = hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.kind == TeamsAccountKind::Personal)
        .expect("personal account")
        .account_id;
    let personal_before: Vec<_> = spawn
        .commands()
        .into_iter()
        .filter(|command| {
            command
                .args
                .iter()
                .any(|arg| arg.contains("teams.live.com"))
        })
        .collect();
    let personal_port = hub.live_ports.get(&personal).copied();
    hub.cached_conversations.push(direct_chat(org.clone()));
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: org.clone(),
        state: None,
    }));

    hub.place_call("ada").expect("call");
    hub.hangup_call(&org).expect("hangup");
    hub.cached_events.push(teams_meeting(org.clone()));
    hub.join_event_meeting("meet", 11).expect("borrow");
    hub.leave_stage().expect("leave");

    let personal_after: Vec<_> = spawn
        .commands()
        .into_iter()
        .filter(|command| {
            command
                .args
                .iter()
                .any(|arg| arg.contains("teams.live.com"))
        })
        .collect();
    assert_eq!(
        personal_after, personal_before,
        "the other Account keeps the same Session"
    );
    assert_eq!(hub.live_ports.get(&personal).copied(), personal_port);
    assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
}

#[test]
fn attaching_live_org_and_personal_sessions_brings_both_online_concurrently() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use xbabel_teams::teams_engine::session::{
        App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, TabChannel, Transport,
    };

    struct FakeSessionTransport {
        checks: Arc<AtomicUsize>,
    }

    impl Transport for FakeSessionTransport {
        fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
            self.checks.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Ok(()) })
        }

        fn open(
            &self,
            _app: App,
            _with_events: bool,
        ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
            let mut channel = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(cmd) = channel.commands.recv().await {
                    let answer = if cmd.method == "Storage.getCookies" {
                        Ok(serde_json::json!({
                            "cookies": [{
                                "name": "msal.cache.encryption",
                                "value": "{\"id\":\"k\",\"key\":\"s\"}",
                                "domain": "teams.cloud.microsoft",
                                "path": "/",
                                "expires": -1,
                                "httpOnly": false,
                                "secure": true,
                                "sameSite": "None",
                                "priority": "Medium",
                                "sourceScheme": "Secure",
                                "sourcePort": 443
                            }]
                        }))
                    } else {
                        Ok(serde_json::json!({}))
                    };
                    cmd.respond(answer);
                }
            });
            Box::pin(async move { Ok(Some((channel.control, channel.events))) })
        }

        fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }

        fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, SessionResult<Diagnosis>> {
            Box::pin(async { Ok(Diagnosis::default()) })
        }
    }

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    let checks = Arc::new(AtomicUsize::new(0));
    let checks_ref = Arc::clone(&checks);
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            let checks = Arc::clone(&checks_ref);
            Box::pin(async move {
                let t: Arc<dyn Transport> = Arc::new(FakeSessionTransport { checks });
                match spec.kind {
                    TeamsAccountKind::Org => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            t,
                        )
                        .await
                    }
                }
            })
        }),
    );
    hub.attach_live_teams_bridge(Box::new(bridge), rx);

    hub.open_hub(HubOpenMode::Interactive);

    hub.finish_teams_session_starts();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let mut applied = 0usize;
    while applied < 2 && std::time::Instant::now() < deadline {
        applied += hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        applied, 2,
        "both Org and Personal attach events should arrive"
    );

    let org = org_account_id(&hub);
    let personal = personal_account_id(&hub);
    assert_eq!(
        hub.chat_provider_health(&org),
        Some(SessionHealth::Connected)
    );
    assert_eq!(
        hub.chat_provider_health(&personal),
        Some(SessionHealth::Connected)
    );
    assert!(hub.teams_msal_persisted(&org));
    assert_eq!(
        checks.load(Ordering::SeqCst),
        3,
        "2 Org + 1 Personal handles"
    );
    assert_eq!(spawn.commands().len(), 2, "neither Account restarted");
}

#[test]
fn context_filter_switches_between_all_work_and_personal_without_restarting_live_sessions() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let org = org_account_id(&hub);
    let personal = personal_account_id(&hub);
    let org_port = hub.live_ports.get(&org).copied();
    let personal_port = hub.live_ports.get(&personal).copied();
    let launches_before = spawn.commands().len();

    hub.apply_live_teams_event(LiveTeamsEvent::SessionConnected {
        account_id: org.clone(),
        kind: TeamsAccountKind::Org,
        port: org_port.expect("org port"),
        msal_persisted: true,
    });
    hub.apply_live_teams_event(LiveTeamsEvent::SessionConnected {
        account_id: personal.clone(),
        kind: TeamsAccountKind::Personal,
        port: personal_port.expect("personal port"),
        msal_persisted: false,
    });
    hub.apply_org_library_chat(TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:org_chat@unq.gbl.spaces".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Work Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.apply_personal_library_chat(TeamsPersonalLibraryChat::connected(
        personal.clone(),
        vec![ConversationSummary {
            id: "19:personal_chat@unq.gbl.spaces".into(),
            account_id: personal.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Personal Grace".into(),
            unread_count: 0,
            latest_line: "hey".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.refresh_live_inbox();

    hub.set_context_filter(ContextFilter::Work);
    let work_titles: Vec<&str> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(work_titles, vec!["Work Ada"]);
    assert_eq!(
        hub.chat_provider_health(&org),
        Some(SessionHealth::Connected)
    );
    assert_eq!(
        hub.chat_provider_health(&personal),
        Some(SessionHealth::Connected)
    );

    hub.set_context_filter(ContextFilter::Personal);
    let personal_titles: Vec<&str> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(personal_titles, vec!["Personal Grace"]);
    assert_eq!(
        hub.chat_provider_health(&org),
        Some(SessionHealth::Connected)
    );
    assert_eq!(
        hub.chat_provider_health(&personal),
        Some(SessionHealth::Connected)
    );

    hub.set_context_filter(ContextFilter::All);
    assert_eq!(hub.visible_conversations().len(), 2);
    assert_eq!(hub.live_ports.get(&org).copied(), org_port);
    assert_eq!(hub.live_ports.get(&personal).copied(), personal_port);
    assert_eq!(spawn.commands().len(), launches_before);
}

#[test]
fn live_session_failure_surfaces_in_hub_without_wiping_cached_conversations_or_page_bridge() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::teams_engine::session::{
        App, BoxFuture, Diagnosis, Error as SessionError, OpenedTab, Result as SessionResult,
        Transport,
    };

    struct FailingTransport;
    impl Transport for FailingTransport {
        fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Err(SessionError::Cdp("cdp socket closed".into())) })
        }
        fn open(
            &self,
            _app: App,
            _with_events: bool,
        ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
            Box::pin(async { Ok(None) })
        }
        fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }
        fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, SessionResult<Diagnosis>> {
            Box::pin(async { Ok(Diagnosis::default()) })
        }
    }

    struct OkTransport;
    impl Transport for OkTransport {
        fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }
        fn open(
            &self,
            _app: App,
            _with_events: bool,
        ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
            Box::pin(async { Ok(None) })
        }
        fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }
        fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, SessionResult<Diagnosis>> {
            Box::pin(async { Ok(Diagnosis::default()) })
        }
    }

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let org = org_account_id(&hub);
    let personal = personal_account_id(&hub);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:cached_org@unq.gbl.spaces".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Cached Ada".into(),
        unread_count: 1,
        latest_line: "prior message".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "19:cached_personal@unq.gbl.spaces".into(),
        account_id: personal.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Cached Grace".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            Box::pin(async move {
                match spec.kind {
                    TeamsAccountKind::Org => {
                        let t: Arc<dyn Transport> = Arc::new(FailingTransport);
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            Arc::new(OkTransport),
                        )
                        .await
                    }
                }
            })
        }),
    );
    hub.attach_live_teams_bridge(Box::new(bridge), rx);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let mut applied = 0usize;
    while applied < 2 && std::time::Instant::now() < deadline {
        applied += hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(applied, 2);

    hub.refresh_live_inbox();

    assert!(
        hub.chat_error()
            .is_some_and(|err| err.contains("cdp socket closed")),
        "live transport error must stay visible across inbox refresh: {:?}",
        hub.chat_error()
    );
    assert!(
        hub.teams_start_status(&org)
            .is_some_and(|err| err.contains("cdp socket closed"))
    );
    assert_eq!(hub.chat_provider_health(&org), Some(SessionHealth::Offline));
    assert_eq!(
        hub.chat_provider_health(&personal),
        Some(SessionHealth::Connected)
    );
    let titles: Vec<&str> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Cached Ada", "Cached Grace"]);
}

#[test]
fn live_teams_bridge_attaches_org_call_engine_and_pumps_call_events() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;
    use xbabel_core::{CallCommand, CallEvent, ConversationKind, ConversationSummary};
    use xbabel_teams::teams_engine::session::{
        App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, Transport,
    };

    struct OkTransport;
    impl Transport for OkTransport {
        fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }
        fn open(
            &self,
            _app: App,
            _with_events: bool,
        ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
            Box::pin(async { Ok(None) })
        }
        fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }
        fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, SessionResult<Diagnosis>> {
            Box::pin(async { Ok(Diagnosis::default()) })
        }
    }

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let org = org_account_id(&hub);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada_me@unq.gbl.spaces".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let started_engines = Arc::new(AtomicUsize::new(0));
    let started_ref = Arc::clone(&started_engines);
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<CallCommand>();
    let (call_ev_tx, call_ev_rx) = tokio::sync::mpsc::unbounded_channel::<CallEvent>();
    let cmd_tx_holder = Arc::new(std::sync::Mutex::new(Some((cmd_tx, call_ev_rx))));

    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            Box::pin(async move {
                let t: Arc<dyn Transport> = Arc::new(OkTransport);
                match spec.kind {
                    TeamsAccountKind::Org => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            t,
                        )
                        .await
                    }
                }
            })
        }),
    )
    .with_call_starter(Arc::new(move |_lib_session| {
        let started = Arc::clone(&started_ref);
        let holder = Arc::clone(&cmd_tx_holder);
        Box::pin(async move {
            started.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(holder.lock().unwrap().take().expect("call bridge pair"))
        })
    }));

    hub.attach_live_teams_bridge(Box::new(bridge), rx);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while !hub.has_call_provider(&org) && std::time::Instant::now() < deadline {
        hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(started_engines.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(hub.has_call_provider(&org));

    hub.place_call("19:ada_me@unq.gbl.spaces")
        .expect("dial via attached live call provider");
    assert!(matches!(
        cmd_rx.try_recv().expect("forwarded Dial"),
        CallCommand::Dial { .. }
    ));

    call_ev_tx
        .send(CallEvent::State(CallState::Connected))
        .unwrap();
    call_ev_tx.send(CallEvent::Muted(true)).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while !hub.is_call_muted() && std::time::Instant::now() < deadline {
        hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(hub.is_call_muted());
    assert_eq!(
        hub.call_banner().map(|b| b.state),
        Some(CallState::Connected)
    );
}

#[test]
fn live_personal_session_wires_page_fetch_chat_provider_in_hub() {
    use std::sync::{Arc, Mutex};
    use xbabel_teams::teams_engine::session::Transport;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let evals = Arc::new(Mutex::new(Vec::new()));
    let evals_ref = Arc::clone(&evals);
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            let evals = Arc::clone(&evals_ref);
            Box::pin(async move {
                let t: Arc<dyn Transport> = Arc::new(PersonalPageFetchFakeTransport { evals });
                match spec.kind {
                    TeamsAccountKind::Org => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            t,
                        )
                        .await
                    }
                }
            })
        }),
    )
    .with_live_chat_sessions();
    hub.attach_live_teams_bridge(Box::new(bridge), rx);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let mut applied = 0usize;
    while applied < 2 && std::time::Instant::now() < deadline {
        applied += hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(applied, 2);

    let personal = personal_account_id(&hub);
    hub.refresh_live_inbox();
    assert!(
        hub.visible_conversations()
            .iter()
            .any(|c| c.id == "19:mia_me@unq.gbl.spaces" && c.title == "Mia Keller"),
        "Personal live page-fetch must populate visible Conversations"
    );

    let hits = hub
        .search_directory_people(&personal, "mia@example.test")
        .expect("Personal live page-fetch directory search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].directory_person.display_name, "Mia Keller");
}

#[test]
fn live_org_session_shows_an_error_when_its_identity_cannot_be_resolved() {
    use std::sync::{Arc, Mutex};
    use xbabel_teams::teams_engine::session::Transport;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let evals = Arc::new(Mutex::new(Vec::new()));
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            let evals = Arc::clone(&evals);
            Box::pin(async move {
                match spec.kind {
                    TeamsAccountKind::Org => {
                        let t: Arc<dyn Transport> = Arc::new(UngrantedOrgTransport);
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        let t: Arc<dyn Transport> =
                            Arc::new(PersonalPageFetchFakeTransport { evals });
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            t,
                        )
                        .await
                    }
                }
            })
        }),
    )
    .with_live_chat_sessions();
    hub.attach_live_teams_bridge(Box::new(bridge), rx);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while hub.chat_error().is_none() && std::time::Instant::now() < deadline {
        hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }

    assert!(hub.chat_error().is_some());
}

#[test]
fn live_personal_session_place_shows_the_page_error_without_dialing() {
    use std::sync::{Arc, Mutex};
    use xbabel_core::CallStartMedia;
    use xbabel_teams::teams_engine::session::Transport;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let evals = Arc::new(Mutex::new(Vec::new()));
    let evals_ref = Arc::clone(&evals);
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            let evals = Arc::clone(&evals_ref);
            Box::pin(async move {
                let t: Arc<dyn Transport> = Arc::new(PersonalPageFetchFakeTransport { evals });
                match spec.kind {
                    TeamsAccountKind::Org => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            t,
                        )
                        .await
                    }
                }
            })
        }),
    )
    .with_live_chat_sessions();
    hub.attach_live_teams_bridge(Box::new(bridge), rx);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let mut applied = 0usize;
    while applied < 2 && std::time::Instant::now() < deadline {
        applied += hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(applied, 2);

    let personal = personal_account_id(&hub);
    let hits = hub
        .search_directory_people(&personal, "mia@example.test")
        .expect("Personal directory search");
    let err = hub
        .call_directory_person(&hits[0].directory_person, CallStartMedia::Audio)
        .expect_err("a page without the call button is not Dialing");
    assert!(
        err.message.contains("no call button"),
        "the Hub must show the page error, got {}",
        err.message
    );
    assert!(hub.call_banner().is_none());
    assert!(hub.active_stage().is_none());
}

#[test]
fn opening_and_sending_personal_conversation_uses_live_page_fetch() {
    use std::sync::{Arc, Mutex};
    use xbabel_teams::teams_engine::session::Transport;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let evals = Arc::new(Mutex::new(Vec::new()));
    let evals_ref = Arc::clone(&evals);
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            let evals = Arc::clone(&evals_ref);
            Box::pin(async move {
                let t: Arc<dyn Transport> = Arc::new(PersonalPageFetchFakeTransport { evals });
                match spec.kind {
                    TeamsAccountKind::Org => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            t,
                        )
                        .await
                    }
                }
            })
        }),
    )
    .with_live_chat_sessions();
    hub.attach_live_teams_bridge(Box::new(bridge), rx);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let mut applied = 0usize;
    while applied < 2 && std::time::Instant::now() < deadline {
        applied += hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(applied, 2);

    hub.refresh_live_inbox();
    hub.open_conversation("19:mia_me@unq.gbl.spaces").expect(
        "opening Personal Conversation must load history despite unresearched read_receipts",
    );
    hub.settle_open_history();
    let thread = hub.open_thread().expect("open Personal thread");
    assert_eq!(thread.lines.len(), 1);
    assert_eq!(thread.lines[0].body, "Hoi Joe!");

    hub.send_conversation_text("19:mia_me@unq.gbl.spaces", "Bis bald!")
        .expect("sending Personal text must execute live page-fetch");
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while !hub.poll_chat_actions() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        evals
            .lock()
            .unwrap()
            .iter()
            .any(|expr| expr.contains("/messages") && expr.contains("\"method\":\"POST\"")),
        "Personal send must POST to teams.live.com via page-fetch"
    );
}

#[test]
fn attaching_a_personal_session_keeps_parking_its_page_while_no_notes_shows() {
    use std::sync::{Arc, Mutex};
    use xbabel_teams::teams_engine::session::Transport;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let evals = Arc::new(Mutex::new(Vec::new()));
    let evals_ref = Arc::clone(&evals);
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = TokioLiveTeamsBridge::with_connector(
        runtime.handle().clone(),
        tx,
        Arc::new(move |spec, _port| {
            let evals = Arc::clone(&evals_ref);
            Box::pin(async move {
                let t: Arc<dyn Transport> = Arc::new(PersonalPageFetchFakeTransport { evals });
                match spec.kind {
                    TeamsAccountKind::Org => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                            spec.account_id,
                            Arc::clone(&t),
                            t,
                        )
                        .await
                    }
                    TeamsAccountKind::Personal => {
                        xbabel_teams::library_sessions::TeamsLibrarySession::connect_personal_with_transport(
                            spec.account_id,
                            t,
                        )
                        .await
                    }
                }
            })
        }),
    )
    .with_live_chat_sessions();
    hub.attach_live_teams_bridge(Box::new(bridge), rx);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    // The fake page never answers `open: "notes"`. Live 2026-12-10 Teams reopened the last
    // chat after a one-shot park, so the attach checks again, ~2 s apart, until «Notes» shows.
    let parks = || {
        evals
            .lock()
            .unwrap()
            .iter()
            .filter(|expr| expr.contains("\"48:notes\""))
            .count()
    };
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut applied = 0usize;
    while (applied < 2 || parks() < 2) && std::time::Instant::now() < deadline {
        applied += hub.pump_live_teams_events();
        std::thread::sleep(Duration::from_millis(5));
    }

    assert!(
        parks() >= 2,
        "the attach parks again while «Notes» does not show"
    );
    assert_eq!(applied, 2, "a failed park sends no Session failure");
    let personal = personal_account_id(&hub);
    assert_eq!(
        hub.observed_health.get(&personal),
        Some(&SessionHealth::Connected)
    );
}
