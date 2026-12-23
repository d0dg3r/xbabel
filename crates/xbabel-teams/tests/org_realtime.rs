//! Org realtime chat (`chatsvc::Realtime`) tests on fake `session::Transport` (no browser).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{
    ApiResponse, App, BoxFuture, Diagnosis, OpenedTab, Request, Result as SessionResult, Session,
    SessionConfig, TabChannel, TabEvent, Transport,
};
use tokio::sync::mpsc;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    PresenceProvider, PresenceStatus,
};
use xbabel_teams::org_chat::{TeamsOrgLibraryChat, fetch_org_message};
use xbabel_teams::org_presence::TeamsOrgLibraryPresence;
use xbabel_teams::org_realtime::{
    OrgChatRealtime, OrgPresenceUpdate, OrgRealtimeEvent, org_chat_instance_names,
    org_chat_realtime_config,
};
use xbabel_teams::teams_engine::calling::engine::calling_instance_names;
use xbabel_teams::teams_engine::chatsvc::{EventKind, RealtimeConfig};

struct RealtimeFakeTransport {
    bindings: Arc<Mutex<Vec<String>>>,
    events_tx: Arc<Mutex<Option<mpsc::UnboundedSender<TabEvent>>>>,
    initial_payloads: Vec<Value>,
}

impl RealtimeFakeTransport {
    fn with_payloads(initial_payloads: Vec<Value>) -> (Self, Arc<Mutex<Vec<String>>>) {
        let bindings = Arc::new(Mutex::new(Vec::new()));
        let transport = Self {
            bindings: Arc::clone(&bindings),
            events_tx: Arc::new(Mutex::new(None)),
            initial_payloads,
        };
        (transport, bindings)
    }
}

impl Transport for RealtimeFakeTransport {
    fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        _app: App,
        with_events: bool,
    ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
        let bindings = Arc::clone(&self.bindings);
        let events_tx_slot = Arc::clone(&self.events_tx);
        let payloads = self.initial_payloads.clone();
        Box::pin(async move {
            let mut channel = TabChannel::new(with_events);
            if let Some(sink) = channel.event_sink.clone() {
                *events_tx_slot.lock().unwrap() = Some(sink);
            }
            let event_sink = channel.event_sink.clone();
            tokio::spawn(async move {
                while let Some(cmd) = channel.commands.recv().await {
                    let answer = match cmd.method.as_str() {
                        "Runtime.evaluate" => {
                            json!({"result": {"type": "string", "value": "ready"}})
                        }
                        "Page.addScriptToEvaluateOnNewDocument" => json!({"identifier": "1"}),
                        "Runtime.addBinding" => {
                            if let Some(name) = cmd.params.get("name").and_then(Value::as_str) {
                                bindings.lock().unwrap().push(name.to_owned());
                                if let Some(sink) = &event_sink {
                                    for payload in &payloads {
                                        let _ = sink.send(TabEvent {
                                            method: "Runtime.bindingCalled".into(),
                                            params: json!({
                                                "name": name,
                                                "payload": payload.to_string(),
                                            }),
                                        });
                                    }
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

fn page_realtime_config() -> RealtimeConfig {
    RealtimeConfig {
        ensure_interval: Duration::from_secs(3600),
        native: false,
        discover_host: false,
        ..org_chat_realtime_config()
    }
}

#[test]
fn org_chat_realtime_uses_distinct_instance_names_from_calling() {
    let chat_names = org_chat_instance_names();
    let calling_names = calling_instance_names();

    assert_ne!(chat_names.global, calling_names.global);
    assert_ne!(chat_names.binding, calling_names.binding);
    assert_ne!(
        chat_names.endpoint_storage_key,
        calling_names.endpoint_storage_key
    );

    let config = org_chat_realtime_config();
    assert_eq!(config.instance, chat_names);
    assert!(!config.ringable);
    assert!(!config.forward_callbacks);
}

#[tokio::test]
async fn org_realtime_forwards_live_message_event() {
    let (transport, bindings) = RealtimeFakeTransport::with_payloads(vec![json!({
        "channel": "event",
        "resourceType": "NewMessage",
        "eventKind": "new_message",
        "conversationId": "19:ada_me@unq.gbl.spaces",
        "messageId": "1700000001234",
        "receivedAt": 1700000001234i64
    })]);
    let session = Session::with_transport(Arc::new(transport), SessionConfig::for_app())
        .await
        .expect("session");

    let mut realtime = OrgChatRealtime::start_with_config(&session, page_realtime_config())
        .await
        .expect("org chat realtime should start on fake transport");

    let event = realtime.recv().await.expect("message event");
    assert_eq!(
        bindings.lock().unwrap().as_slice(),
        [org_chat_instance_names().binding]
    );
    match event {
        OrgRealtimeEvent::Message(msg) => {
            assert_eq!(msg.kind, EventKind::NewMessage);
            assert_eq!(
                msg.conversation_id.as_deref(),
                Some("19:ada_me@unq.gbl.spaces")
            );
            assert_eq!(msg.message_id.as_deref(), Some("1700000001234"));
        }
        other => panic!("expected Message event, got {other:?}"),
    }

    realtime.stop().await;
}

#[tokio::test]
async fn org_realtime_forwards_typing_event_as_typing_hint() {
    let (transport, _bindings) = RealtimeFakeTransport::with_payloads(vec![
        json!({
            "channel": "event",
            "resourceType": "NewMessage",
            "eventKind": "typing",
            "conversationId": "19:ada_me@unq.gbl.spaces",
            "messageId": null,
            "receivedAt": 1700000002000i64,
            "typing": "start",
            "senderId": "ada-guid",
            "senderName": "Ada"
        }),
        json!({
            "channel": "event",
            "resourceType": "NewMessage",
            "eventKind": "typing",
            "conversationId": "19:ada_me@unq.gbl.spaces",
            "messageId": null,
            "receivedAt": 1700000003000i64,
            "typing": "clear",
            "senderId": "ada-guid",
            "senderName": "Ada"
        }),
    ]);
    let session = Session::with_transport(Arc::new(transport), SessionConfig::for_app())
        .await
        .expect("session");

    let mut realtime = OrgChatRealtime::start_with_config(&session, page_realtime_config())
        .await
        .expect("org chat realtime");

    let start = realtime.recv().await.expect("typing start");
    match start {
        OrgRealtimeEvent::Typing { hint, active } => {
            assert!(active);
            assert_eq!(hint.conversation_or_channel_id, "19:ada_me@unq.gbl.spaces");
            assert_eq!(hint.participant_id, "ada-guid");
            assert_eq!(hint.display_name, "Ada");
        }
        other => panic!("expected Typing start, got {other:?}"),
    }

    let clear = realtime.recv().await.expect("typing clear");
    match clear {
        OrgRealtimeEvent::Typing { hint, active } => {
            assert!(!active);
            assert_eq!(hint.participant_id, "ada-guid");
        }
        other => panic!("expected Typing clear, got {other:?}"),
    }

    realtime.stop().await;
}

#[tokio::test]
async fn org_realtime_forwards_presence_update_into_library_presence() {
    let (transport, _bindings) = RealtimeFakeTransport::with_payloads(vec![json!({
        "channel": "presence",
        "entries": [{
            "mri": "8:orgid:ada-guid",
            "availability": "Busy",
            "activity": "InACall"
        }]
    })]);
    let session = Session::with_transport(Arc::new(transport), SessionConfig::for_app())
        .await
        .expect("session");

    let mut realtime = OrgChatRealtime::start_with_config(&session, page_realtime_config())
        .await
        .expect("org chat realtime");

    let event = realtime.recv().await.expect("presence event");
    let OrgRealtimeEvent::Presence(updates) = event else {
        panic!("expected Presence event, got {event:?}");
    };
    assert_eq!(
        updates,
        vec![OrgPresenceUpdate {
            participant_id: "ada-guid".into(),
            status: Some(PresenceStatus::InCall),
            device_unstated: false,
        }]
    );

    let mut presence = TeamsOrgLibraryPresence::connected(
        AccountId("teams-org".into()),
        PresenceStatus::Available,
    );
    for update in &updates {
        presence.apply_presence_update(&update.participant_id, update.status);
    }
    assert_eq!(
        presence
            .presence_for_participant("ada-guid")
            .expect("cached"),
        PresenceStatus::InCall
    );

    realtime.stop().await;
}

struct CannedMessageTransport {
    body: Value,
}

impl MessageTransport for &CannedMessageTransport {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.body.clone(),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn fetch_org_message_maps_and_appends_to_library_chat_without_duplicates() {
    let transport = CannedMessageTransport {
        body: json!({
            "id": "1700000001234",
            "content": "live hello",
            "messagetype": "RichText/Html"
        }),
    };

    let line = fetch_org_message(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "1700000001234",
        "emea",
        "",
    )
    .await
    .expect("fetch_org_message")
    .expect("ChatLine");
    assert_eq!(line, ChatLine::plain("1700000001234", "live hello"));

    let mut chat = TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "old".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    );
    chat.apply_live_message("19:ada_me@unq.gbl.spaces", line.clone());
    chat.apply_live_message("19:ada_me@unq.gbl.spaces", line);

    let lines = chat
        .latest_messages("19:ada_me@unq.gbl.spaces")
        .expect("history");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].body, "live hello");
    assert_eq!(
        chat.list_conversations().unwrap()[0].latest_line,
        "live hello"
    );
}

#[tokio::test]
async fn a_live_message_from_the_signed_in_user_is_their_own_line() {
    let transport = CannedMessageTransport {
        body: json!({
            "id": "1700000009000",
            "content": "der call läuft noch",
            "messagetype": "RichText/Html",
            "from": "https://emea.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:signed-in-guid",
            "imdisplayname": "Jo Example"
        }),
    };

    let line = fetch_org_message(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "1700000009000",
        "emea",
        "signed-in-guid",
    )
    .await
    .expect("fetch_org_message")
    .expect("ChatLine");

    assert!(line.from_self);
}

/// One Org **Presence** push with `entries`, as the Provider hands it on.
async fn pushed_presence(entries: Value) -> Vec<OrgPresenceUpdate> {
    let (transport, _bindings) = RealtimeFakeTransport::with_payloads(vec![
        json!({"channel": "presence", "entries": entries}),
    ]);
    let session = Session::with_transport(Arc::new(transport), SessionConfig::for_app())
        .await
        .expect("session");
    let mut realtime = OrgChatRealtime::start_with_config(&session, page_realtime_config())
        .await
        .expect("org chat realtime");
    let event = realtime.recv().await.expect("presence event");
    realtime.stop().await;
    let OrgRealtimeEvent::Presence(updates) = event else {
        panic!("expected Presence event, got {event:?}");
    };
    updates
}

/// Nobody has seen a push with a device type yet, so an Offline without one only says that the
/// device is not stated. The Hub asks the lookup before it takes a mark away.
#[tokio::test]
async fn an_org_push_offline_without_a_device_leaves_the_device_open() {
    let updates = pushed_presence(json!([
        {"mri": "8:orgid:ada", "availability": "Offline", "activity": "Offline"},
        {"mri": "8:orgid:ben", "availability": "Offline", "activity": "Offline", "deviceType": "Mobile"},
        {"mri": "8:orgid:cleo", "availability": "Away", "activity": "Away"},
        {"mri": "8:orgid:dan", "availability": "Offline", "outOfOffice": true},
        {"mri": "8:orgid:eva", "availability": "PresenceUnknown"},
    ]))
    .await;

    let read: Vec<_> = updates
        .iter()
        .map(|update| {
            (
                update.participant_id.as_str(),
                update.status,
                update.device_unstated,
            )
        })
        .collect();
    assert_eq!(
        read,
        vec![
            ("ada", Some(PresenceStatus::Offline), true),
            ("ben", Some(PresenceStatus::Offline), false),
            ("cleo", Some(PresenceStatus::Away), false),
            ("dan", Some(PresenceStatus::Away), false),
            ("eva", None, false),
        ]
    );
}
