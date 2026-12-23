use super::*;

#[test]
fn the_hub_passes_the_rail_icon_and_the_context_to_the_stream() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Groups);
    hub.set_chat_filter_query("fam");
    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(hub.conversation_stream().filter(), "fam");
    assert_eq!(hub.conversation_stream().context(), ContextFilter::Personal);
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.conversation_stream().filter(), "");
    hub.set_chat_filter_query("ops");
    hub.set_section(HubSection::Groups);
    assert_eq!(hub.conversation_stream().filter(), "fam");
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.conversation_stream().filter(), "ops");
}

#[test]
fn realtime_org_prefix_paints_the_bare_participant_row() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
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
            direct_participant_id: Some("ada-guid".into()),
        }],
    ));
    hub.refresh_live_inbox();
    hub.set_context_filter(ContextFilter::Work);
    hub.apply_org_presence(
        &org,
        vec![xbabel_teams::org_realtime::OrgPresenceUpdate {
            participant_id: "8:orgid:ada-guid".into(),
            status: Some(PresenceStatus::InCall),
            device_unstated: false,
        }],
    );
    let row = hub
        .chat_list_rows()
        .into_iter()
        .find(|row| row.title == "Ada")
        .expect("ada");
    assert_eq!(row.presence, Some(PresenceStatus::InCall));
}

#[test]
fn personal_listing_polls_every_eight_seconds() {
    assert!(!HubController::personal_listing_poll_due(0));
    assert!(!HubController::personal_listing_poll_due(7));
    assert!(HubController::personal_listing_poll_due(8));
    assert!(HubController::personal_listing_poll_due(16));
}

#[test]
fn personal_unread_growth_raises_a_desktop_alert() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
    let row = |unread: u32| ConversationSummary {
        id: conversation_id.into(),
        account_id: personal.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Mia Keller".into(),
        unread_count: unread,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    let chat = TeamsPersonalLibraryChat::connected(personal.clone(), vec![row(0)]);
    hub.attach_personal_library_chat(chat.clone());
    hub.refresh_live_inbox();
    let _ = hub.take_message_alerts();
    chat.stage_background_listing(vec![row(1)]);
    hub.apply_background_inbox_refresh(12);
    assert!(
        hub.take_message_alerts().iter().any(|alert| alert.desktop),
        "a Personal unread increase raises a desktop notice"
    );
}

#[test]
fn muted_conversation_growth_raises_no_sound() {
    let org = AccountId("teams-org".into());
    let row = |unread: u32| ConversationSummary {
        id: "19:ada_me@unq.gbl.spaces".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: unread,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let flags = vec![("19:ada_me@unq.gbl.spaces".into(), false, true, false)];
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), vec![row(0)]).with_list_flags(flags.clone()),
    );
    hub.refresh_live_inbox();
    let _ = hub.take_message_alerts();
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), vec![row(1)]).with_list_flags(flags),
    );
    hub.refresh_live_inbox();
    let alerts = hub.take_message_alerts();
    assert!(alerts.iter().any(|alert| alert.desktop && !alert.sound));
}

#[test]
fn rejected_org_send_stays_in_the_conversation_marked_not_sent() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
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
            }],
        )
        .with_conversation_messages("19:ada_me@unq.gbl.spaces", Vec::new(), 0)
        .with_send_error("post failed"),
    );
    hub.refresh_live_inbox();
    hub.note_live_session(org, 9222);
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");
    let draft = "ping an gb";
    hub.send_conversation_text("19:ada_me@unq.gbl.spaces", draft)
        .expect("the send starts through the action pair");

    hub.poll_chat_actions();

    let shown: Vec<_> = hub
        .prepared_stream()
        .expect("open stream")
        .messages
        .into_iter()
        .map(|message| (message.body, message.pending))
        .collect();
    assert_eq!(
        shown,
        vec![(
            draft.to_string(),
            Some(crate::controller::chats::PendingMark::NotSent)
        )]
    );
}

#[test]
fn incoming_live_message_event_appends_to_matching_conversation() {
    use chrono::Utc;
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");
    hub.settle_open_history();

    let event = MessageEvent {
        resource_type: "NewMessage".into(),
        kind: EventKind::NewMessage,
        conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
        message_id: Some("1700000002000".into()),
        received_at: Utc::now(),
    };
    let incoming = ChatLine::plain("1700000002000", "incoming ping");
    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: org.clone(),
        event: event.clone(),
        line: Some(incoming.clone()),
    });
    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: org,
        event,
        line: Some(incoming),
    });

    let lines = &hub.open_thread().expect("open").lines;
    assert_eq!(
        lines.len(),
        2,
        "duplicate MessageEvent id must not duplicate"
    );
    assert_eq!(lines[1].body, "incoming ping");

    let ada = hub
        .visible_conversations()
        .into_iter()
        .find(|c| c.id == "19:ada_me@unq.gbl.spaces")
        .expect("ada summary");
    assert_eq!(ada.latest_line, "incoming ping");
}

#[test]
fn return_sends_the_trimmed_draft_and_shift_return_does_not() {
    assert_eq!(
        composer_text_on_enter(false, "  hello  ").as_deref(),
        Some("hello")
    );
    assert!(composer_text_on_enter(false, "   ").is_none());
    assert!(composer_text_on_enter(true, "hello").is_none());
}

#[test]
fn visible_directs_take_the_participant_status_not_the_account_offline() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.presence_by_account
        .insert(org.clone(), PresenceStatus::Offline);
    let chat = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@contoso.example".into()),
            direct_participant_id: Some("ada-guid".into()),
        }],
    )
    .with_canned_direct_presence("ada-guid", PresenceStatus::Available);
    hub.attach_org_library_chat(chat);
    hub.refresh_live_inbox();

    hub.request_missing_direct_presence();
    assert!(hub.apply_background_direct_presence());

    let row = hub
        .chat_list_rows()
        .into_iter()
        .find(|row| row.conversation_id == "19:ada_me@unq.gbl.spaces")
        .expect("ada row");
    assert_eq!(row.presence, Some(PresenceStatus::Available));
}

#[test]
fn chat_row_names_away_and_available() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    let ada = ConversationSummary {
        id: "19:ada_me@unq.gbl.spaces".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@contoso.example".into()),
        direct_participant_id: Some("ada-guid".into()),
    };
    let ben = ConversationSummary {
        id: "19:ben_me@unq.gbl.spaces".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ben".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ben@contoso.example".into()),
        direct_participant_id: Some("ben-guid".into()),
    };
    let chat = TeamsOrgLibraryChat::connected(org, vec![ada, ben])
        .with_canned_direct_presence("ada-guid", PresenceStatus::Away)
        .with_canned_direct_presence("ben-guid", PresenceStatus::Available);
    hub.attach_org_library_chat(chat);
    hub.refresh_live_inbox();
    hub.request_missing_direct_presence();
    assert!(hub.apply_background_direct_presence());

    let rows = hub.chat_list_rows();
    let ada = rows
        .iter()
        .find(|row| row.conversation_id == "19:ada_me@unq.gbl.spaces")
        .expect("ada row");
    let ben = rows
        .iter()
        .find(|row| row.conversation_id == "19:ben_me@unq.gbl.spaces")
        .expect("ben row");
    assert_eq!(ada.presence_label, Some("Abwesend"));
    assert_eq!(ben.presence_label, Some("Verfügbar"));
}

#[test]
fn open_teams_direct_header_names_the_peer_mail_and_status() {
    use xbabel_teams::org_realtime::OrgPresenceUpdate;

    let (mut hub, org) = hub_with_org_call_and_chats();
    for chat in &mut hub.cached_conversations {
        if chat.id == "19:ada_me@unq.gbl.spaces" {
            chat.direct_participant_id = Some("ada-guid".into());
            chat.direct_participant_email = Some("joe@example.net".into());
        }
    }
    hub.apply_live_teams_event(LiveTeamsEvent::OrgPresence {
        account_id: org,
        updates: vec![OrgPresenceUpdate {
            participant_id: "ada-guid".into(),
            status: Some(PresenceStatus::InCall),
            device_unstated: false,
        }],
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:ada_me@unq.gbl.spaces".into(),
        lines: Vec::new(),
    });

    let peer = hub.open_chat_peer().expect("open direct peer");
    assert_eq!(peer.email.as_deref(), Some("joe@example.net"));
    assert_eq!(peer.presence, Some(PresenceStatus::InCall));
}

#[test]
fn tokio_live_teams_bridge_forwards_org_realtime_events_to_hub_controller() {
    use serde_json::{Value, json};
    use std::sync::Arc;
    use std::time::Duration;
    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_teams::org_realtime::org_chat_realtime_config;
    use xbabel_teams::session::TeamsSessionManager;
    use xbabel_teams::teams_engine::chatsvc::RealtimeConfig;
    use xbabel_teams::teams_engine::session::{
        App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, TabChannel, TabEvent,
        Transport,
    };

    struct RealtimeHubFakeTransport;

    impl Transport for RealtimeHubFakeTransport {
        fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }

        fn open(
            &self,
            _app: App,
            with_events: bool,
        ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
            Box::pin(async move {
                let mut channel = TabChannel::new(with_events);
                let sink = channel.event_sink.clone();
                tokio::spawn(async move {
                    while let Some(cmd) = channel.commands.recv().await {
                        let answer = match cmd.method.as_str() {
                            "Runtime.evaluate" => {
                                let expr = cmd
                                    .params
                                    .get("expression")
                                    .and_then(Value::as_str)
                                    .unwrap_or("");
                                if expr.contains("__xbabelChatTrouter") {
                                    json!({"result": {"type": "string", "value": "ready"}})
                                } else {
                                    json!({
                                        "result": {
                                            "type": "object",
                                            "value": {
                                                "results": [{
                                                    "status": 200,
                                                    "body": {
                                                        "id": "m-rt-1",
                                                        "content": "live from bridge",
                                                        "messagetype": "RichText/Html"
                                                    }
                                                }]
                                            }
                                        }
                                    })
                                }
                            }
                            "Page.addScriptToEvaluateOnNewDocument" => {
                                json!({"identifier": "1"})
                            }
                            "Runtime.addBinding" => {
                                if let (Some(name), Some(sink)) =
                                    (cmd.params.get("name").and_then(Value::as_str), &sink)
                                {
                                    let payloads = [
                                        json!({
                                            "channel": "event",
                                            "resourceType": "NewMessage",
                                            "eventKind": "new_message",
                                            "conversationId": "19:ada_me@unq.gbl.spaces",
                                            "messageId": "m-rt-1",
                                            "receivedAt": 1700000005000i64
                                        }),
                                        json!({
                                            "channel": "event",
                                            "resourceType": "NewMessage",
                                            "eventKind": "typing",
                                            "conversationId": "19:ada_me@unq.gbl.spaces",
                                            "messageId": null,
                                            "receivedAt": 1700000005100i64,
                                            "typing": "start",
                                            "senderId": "ada-guid",
                                            "senderName": "Ada"
                                        }),
                                        json!({
                                            "channel": "presence",
                                            "entries": [{
                                                "mri": "8:orgid:ada-guid",
                                                "availability": "Busy",
                                                "activity": "InACall"
                                            }]
                                        }),
                                    ];
                                    for payload in payloads {
                                        let _ = sink.send(TabEvent {
                                            method: "Runtime.bindingCalled".into(),
                                            params: json!({
                                                "name": name,
                                                "payload": payload.to_string(),
                                            }),
                                        });
                                    }
                                }
                                json!({})
                            }
                            _ => json!({}),
                        };
                        cmd.respond(Ok(answer));
                    }
                });
                Ok(Some((channel.control, channel.events)))
            })
        }

        fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
            Box::pin(async { Ok(()) })
        }

        fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, SessionResult<Diagnosis>> {
            Box::pin(async { Ok(Diagnosis::default()) })
        }
    }

    let (mut hub, org) = hub_with_org_call_and_chats();
    let dir = tempfile::tempdir().expect("tempdir");
    let runtime_mgr = TeamsSessionManager::with_runtime(
        dir.path().to_path_buf(),
        Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default())),
        Box::new(RecordingProcessSpawner::with_binary("chromium-test")),
        // The recording spawner never starts Chromium; any startup wait is spent idle.
        Duration::ZERO,
    );
    hub.attach_teams_runtime(runtime_mgr);

    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio"),
    );
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let bridge = session_lifecycle::TokioLiveTeamsBridge::with_connector(
        rt.handle().clone(),
        tx,
        Arc::new(|spec, _port| {
            Box::pin(async move {
                let t: Arc<dyn Transport> = Arc::new(RealtimeHubFakeTransport);
                xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                    spec.account_id,
                    Arc::clone(&t),
                    t,
                )
                .await
            })
        }),
    )
    .with_realtime_config(RealtimeConfig {
        ensure_interval: Duration::from_secs(3600),
        native: false,
        discover_host: false,
        ..org_chat_realtime_config()
    });
    hub.attach_live_teams_bridge(Box::new(bridge), rx);

    hub.open_hub(session_lifecycle::HubOpenMode::Interactive);

    hub.finish_teams_session_starts();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    hub.collapse_call_chat();

    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        hub.pump_live_teams_events();
        if hub.participant_presence(&org, "ada-guid") == Some(PresenceStatus::InCall)
            && hub.call_chat_unread_count() >= 1
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }

    assert_eq!(
        hub.participant_presence(&org, "ada-guid"),
        Some(PresenceStatus::InCall)
    );
    assert_eq!(hub.call_chat_unread_count(), 1);
    assert_eq!(
        hub.call_chat_lines().last().map(|l| l.body.as_str()),
        Some("live from bridge")
    );
    assert_eq!(
        hub.open_typing_hints("19:ada_me@unq.gbl.spaces")
            .expect("hints")
            .len(),
        1
    );
}

#[test]
fn personal_direct_anrufen_shows_dialing_and_places_the_call_on_the_page() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallState, ConversationKind, ConversationSummary};
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct RecordingPage {
        calls: Rc<RefCell<Vec<String>>>,
    }
    impl PersonalPageExchange for RecordingPage {
        fn exchange(
            &mut self,
            method: &str,
            url: &str,
            body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            self.calls
                .borrow_mut()
                .push(format!("{method} {url} {body}"));
            Ok(serde_json::json!({}))
        }

        fn place_on_page(
            &mut self,
            conversation_id: &str,
            _media: xbabel_core::CallStartMedia,
        ) -> Result<(), ProviderError> {
            self.calls
                .borrow_mut()
                .push(format!("page:place {conversation_id}"));
            Ok(())
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me-personal_ada@unq.gbl.spaces";
    hub.cached_conversations = vec![ConversationSummary {
        id: conversation_id.into(),
        account_id: personal.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: Some("8:live:ada".into()),
    }];
    let calls = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal,
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })))),
    ));

    hub.place_call(conversation_id)
        .expect("Anrufen on the Personal 1:1");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert_eq!(
        calls.borrow().clone(),
        vec![format!("page:place {conversation_id}")],
        "Hub Anrufen places the Call on the page and posts nothing"
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn personal_incoming_progress_shows_the_hub_banner() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct QuietPage;
    impl PersonalPageExchange for QuietPage {
        fn exchange(
            &mut self,
            _method: &str,
            _url: &str,
            _body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            Ok(serde_json::json!({}))
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let mut call = TeamsPersonalLibraryCall::with_transport(
        personal,
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(QuietPage)))),
    );
    call.ingest_incoming_progress(&serde_json::json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        }
    }))
    .expect("progress rings");
    hub.attach_personal_library_call(call);
    hub.poll_calls(9);
    let banner = hub
        .incoming_call_banner()
        .expect("incoming progress uses the Hub banner");
    assert_eq!(banner.caller_name, "Ada");
    assert!(hub.active_stage().is_none());
}

#[test]
fn personal_group_anrufen_does_not_start_a_1to1() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    struct RecordingPage {
        calls: Rc<RefCell<Vec<String>>>,
    }
    impl PersonalPageExchange for RecordingPage {
        fn exchange(
            &mut self,
            method: &str,
            url: &str,
            body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            self.calls
                .borrow_mut()
                .push(format!("{method} {url} {body}"));
            Ok(serde_json::json!({}))
        }

        fn place_on_page(
            &mut self,
            conversation_id: &str,
            _media: xbabel_core::CallStartMedia,
        ) -> Result<(), ProviderError> {
            self.calls
                .borrow_mut()
                .push(format!("page:place {conversation_id}"));
            Ok(())
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:personal-group@thread.v2";
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Group,
                title: "Familie".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: Some("8:live:ada".into()),
            }],
        )
        .with_my_user_id("me-personal"),
    );
    let calls = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal,
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
        })))),
    ));
    hub.refresh_live_inbox();

    let placed = hub.place_call(conversation_id);
    assert!(placed.is_err(), "a Personal group must not start a 1:1");
    assert!(hub.call_banner().is_none());
    assert!(
        calls.borrow().is_empty(),
        "a Personal group must not place a 1:1 on the page, got {:?}",
        calls.borrow()
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn personal_anrufen_keeps_wave2_notice_until_live_commands_succeed() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::CallStartMedia;
    use xbabel_teams::personal_call::{LivePersonalCallTransport, TeamsPersonalLibraryCall};

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    hub.set_context_filter(ContextFilter::Personal);
    let rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");
    let blocked = rows[0]
        .call_actions
        .expect("Anrufen without live signalling");
    assert!(blocked.wave2_unavailable);
    assert!(hub.active_stage().is_none());

    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal,
        LivePersonalCallTransport::recording(Rc::clone(&log)),
    ));
    let rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search after a URL-only transport");
    let actions = rows[0]
        .call_actions
        .expect("Anrufen stays visible while live commands cannot succeed");
    assert!(
        actions.wave2_unavailable,
        "Wave-2 notice stays until place, answer, reject, hang up, and mute succeed"
    );
    assert!(!actions.can_dial);
    let err = hub
        .call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
        .expect_err("URL logging is not a Personal place");
    assert!(
        err.message.contains("noch nicht bereit"),
        "Wave-2 notice expected, got {}",
        err.message
    );
    assert!(hub.call_banner().is_none());
    assert!(hub.active_stage().is_none());
    assert!(
        log.borrow().is_empty(),
        "a URL log must not stand in for signalling, got {:?}",
        log.borrow()
    );
}

#[test]
fn opening_a_personal_chat_shows_its_messages_when_org_has_the_same_id() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, org, personal) = hub_with_org_and_personal_directory();
    let notes = |account_id: &AccountId, context| ConversationSummary {
        id: "48:notes".into(),
        account_id: account_id.clone(),
        context,
        kind: ConversationKind::Direct,
        title: "Notizen".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), vec![notes(&org, ContextKind::Work)])
            .with_conversation_messages(
                "48:notes",
                vec![ChatLine::plain("m-org", "Arbeit-Notiz")],
                1,
            ),
    );
    // A Personal snapshot loads nothing in the background; the test gives it the pair.
    hub.attach_chat_provider(Box::new(
        crate::controller::tests::instant_pair::InstantPair::new(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![notes(&personal, ContextKind::Personal)],
            )
            .with_messages(
                "48:notes",
                vec![ChatLine::plain("m-personal", "Privat-Notiz")],
            ),
        ),
    ));
    hub.refresh_live_inbox();

    hub.open_account_conversation(&personal, "48:notes")
        .expect("open personal notes");
    hub.settle_open_history();

    let bodies: Vec<&str> = hub
        .open_thread()
        .expect("open thread")
        .lines
        .iter()
        .map(|line| line.body.as_str())
        .collect();
    assert_eq!(bodies, vec!["Privat-Notiz"]);
}

#[test]
fn sending_in_an_open_personal_chat_uses_personal_when_org_has_the_same_id() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, org, personal) = hub_with_org_and_personal_directory();
    let notes = |account_id: &AccountId, context| ConversationSummary {
        id: "48:notes".into(),
        account_id: account_id.clone(),
        context,
        kind: ConversationKind::Direct,
        title: "Notizen".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), vec![notes(&org, ContextKind::Work)])
            .with_conversation_messages("48:notes", Vec::new(), 1)
            .with_send_error("Org darf nicht senden"),
    );
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![notes(&personal, ContextKind::Personal)],
        )
        .with_messages("48:notes", Vec::new()),
    );
    hub.refresh_live_inbox();
    hub.open_account_conversation(&personal, "48:notes")
        .expect("open personal notes");

    let sent = hub.send_conversation_text("48:notes", "Hoi");

    assert_eq!(sent.map_err(|err| err.message), Ok(()));
}

#[test]
fn personal_direct_conversation_header_keeps_wave2_notice_while_the_path_is_down() {
    use xbabel_core::{CallStartMedia, ConversationKind, ConversationSummary};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: personal,
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Mia Keller".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_my_user_id("me-personal"),
    );
    hub.refresh_live_inbox();

    let actions = hub
        .conversation_header_call_actions(conversation_id)
        .expect("1:1 header keeps Anrufen visible while the path is down");
    assert!(actions.wave2_unavailable);
    assert!(!actions.can_dial);
    let err = hub
        .place_call_with_media(conversation_id, CallStartMedia::Audio)
        .expect_err("header Anrufen keeps the Wave-2 notice");
    assert!(
        err.message.contains("noch nicht bereit") && err.message.contains("Mia Keller"),
        "Wave-2 notice expected, got {}",
        err.message
    );
    assert!(hub.active_stage().is_none());
    assert!(hub.call_banner().is_none());
}

/// The user's own message comes back from Teams as a NewMessage with its server id.
#[test]
fn the_server_echo_of_a_sent_message_replaces_its_local_line() {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");
    hub.send_conversation_text("19:ada_me@unq.gbl.spaces", "der call läuft noch")
        .expect("send");

    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: org,
        event: MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
            message_id: Some("1700000009000".into()),
            received_at: chrono::DateTime::from_timestamp(1_700_000_009, 0).expect("time"),
        },
        line: Some(ChatLine::plain("1700000009000", "der call läuft noch").with_from_self(true)),
    });

    let shown = hub
        .open_thread()
        .expect("open")
        .lines
        .iter()
        .filter(|line| line.body == "der call läuft noch")
        .count();
    assert_eq!(shown, 1);
}

/// Ada's Org 1:1 is open; the lookup answers `reading` for her.
fn hub_with_open_ada_looked_up_as(reading: Option<PresenceStatus>) -> (HubController, AccountId) {
    let (mut hub, org) = hub_with_org_call_and_chats();
    let ada = ConversationSummary {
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
        direct_participant_id: Some("ada-guid".into()),
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), vec![ada])
            .with_canned_direct_presence("ada-guid", reading),
    );
    hub.refresh_live_inbox();
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:ada_me@unq.gbl.spaces".into(),
        lines: Vec::new(),
    });
    hub.set_presence_clock(1_000);
    (hub, org)
}

fn push_ada(
    hub: &mut HubController,
    org: &AccountId,
    status: Option<PresenceStatus>,
    device_unstated: bool,
) {
    hub.apply_live_teams_event(LiveTeamsEvent::OrgPresence {
        account_id: org.clone(),
        updates: vec![xbabel_teams::org_realtime::OrgPresenceUpdate {
            participant_id: "ada-guid".into(),
            status,
            device_unstated,
        }],
    });
}

/// What list, header and inspector show for Ada: the status, and the label where one exists.
fn ada_marks(hub: &HubController) -> [Option<PresenceStatus>; 3] {
    let row = hub
        .chat_list_rows()
        .into_iter()
        .find(|row| row.conversation_id == "19:ada_me@unq.gbl.spaces")
        .expect("ada row");
    let inspector = hub.open_context_inspector(1_000).expect("inspector");
    assert_eq!(row.presence.is_none(), row.presence_label.is_none());
    assert_eq!(
        inspector.presence.is_none(),
        inspector.presence_label.is_empty()
    );
    [
        row.presence,
        hub.open_chat_peer().expect("open direct peer").presence,
        inspector.presence,
    ]
}

#[test]
fn an_unknown_reading_takes_the_mark_from_list_header_and_inspector() {
    let (mut hub, org) = hub_with_open_ada_looked_up_as(None);
    push_ada(&mut hub, &org, Some(PresenceStatus::Available), false);
    assert_eq!(ada_marks(&hub), [Some(PresenceStatus::Available); 3]);

    hub.set_presence_clock(1_301);
    hub.request_missing_direct_presence();
    assert!(hub.apply_background_direct_presence());

    assert_eq!(ada_marks(&hub), [None; 3]);
    assert_eq!(hub.participant_presence(&org, "ada-guid"), None);
}

#[test]
fn an_unknown_push_takes_the_mark_too() {
    let (mut hub, org) = hub_with_open_ada_looked_up_as(None);
    push_ada(&mut hub, &org, Some(PresenceStatus::Available), false);

    push_ada(&mut hub, &org, None, false);

    assert_eq!(ada_marks(&hub), [None; 3]);
}

#[test]
fn a_pushed_offline_without_a_device_stays_until_the_next_lookup_answers() {
    let (mut hub, org) = hub_with_open_ada_looked_up_as(None);
    push_ada(&mut hub, &org, Some(PresenceStatus::Available), false);

    push_ada(&mut hub, &org, Some(PresenceStatus::Offline), true);
    assert_eq!(ada_marks(&hub), [Some(PresenceStatus::Offline); 3]);

    hub.request_missing_direct_presence();
    assert!(
        hub.apply_background_direct_presence(),
        "the lookup is due at once, not after five minutes"
    );
    assert_eq!(ada_marks(&hub), [None; 3]);
}

#[test]
fn a_pushed_offline_without_a_device_brings_no_mark_back_for_an_unknown_person() {
    let (mut hub, org) = hub_with_open_ada_looked_up_as(None);
    hub.request_missing_direct_presence();
    assert!(hub.apply_background_direct_presence());

    push_ada(&mut hub, &org, Some(PresenceStatus::Offline), true);
    assert_eq!(ada_marks(&hub), [None; 3]);

    push_ada(&mut hub, &org, Some(PresenceStatus::Offline), false);
    assert_eq!(ada_marks(&hub), [Some(PresenceStatus::Offline); 3]);
}

#[test]
fn after_an_unknown_push_an_offline_without_a_device_asks_the_lookup() {
    let (mut hub, org) = hub_with_open_ada_looked_up_as(Some(PresenceStatus::Offline));
    push_ada(&mut hub, &org, None, false);

    push_ada(&mut hub, &org, Some(PresenceStatus::Offline), true);

    hub.request_missing_direct_presence();
    assert!(hub.apply_background_direct_presence(), "no lookup went out");
    assert_eq!(ada_marks(&hub), [Some(PresenceStatus::Offline); 3]);
}
