//! Org Conversation thread: latest messages, send, mark-read via chatsvc.
//! No browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_teams::org_chat::{latest_org_messages, mark_org_read, send_org_text};

struct Canned {
    answers: Mutex<VecDeque<Value>>,
    requests: Mutex<Vec<Request>>,
}

impl MessageTransport for &Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
        Ok(ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn loads_latest_org_messages_from_chatsvc_without_browser() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [
                    {
                        "id": "2000",
                        "content": "newest line",
                        "messagetype": "RichText/Html"
                    },
                    {
                        "id": "1000",
                        "content": "older line",
                        "messagetype": "Text"
                    }
                ],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages should succeed on a fake MessageTransport");

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].id, "1000");
    assert_eq!(lines[0].body, "older line");
    assert_eq!(lines[1].id, "2000");
    assert_eq!(lines[1].body, "newest line");
}

#[tokio::test]
async fn sends_plain_text_on_org_conversation_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({ "OriginalArrivalTime": "3000" })].into()),
        requests: Mutex::new(Vec::new()),
    };

    send_org_text(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "hello <Ada>",
        "Arbeit",
        "emea",
    )
    .await
    .expect("plain-text Org send should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Post);
    assert_eq!(
        requests[0].url,
        "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/conversations/19%3Aada_me%40unq.gbl.spaces/messages"
    );
    let body = requests[0].body.as_ref().expect("post body");
    assert_eq!(body["messagetype"], "RichText/Html");
    assert_eq!(body["imdisplayname"], "Arbeit");
    assert_eq!(body["content"], "hello &lt;Ada&gt;");
}

#[tokio::test]
async fn marks_org_conversation_read_via_chatsvc_horizon() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    mark_org_read(&transport, "19:ada_me@unq.gbl.spaces", 2000, "emea")
        .await
        .expect("Org mark-read should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Put);
    assert_eq!(
        requests[0].url,
        "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/conversations/19%3Aada_me%40unq.gbl.spaces/properties?name=consumptionhorizon"
    );
    let body = requests[0].body.as_ref().expect("horizon body");
    let horizon = body["consumptionhorizon"].as_str().expect("horizon string");
    assert!(
        horizon.starts_with("2000;"),
        "horizon should start with last arrival ms, got {horizon}"
    );
}

#[tokio::test]
async fn load_conversation_with_transport_fills_chat_provider_latest_page() {
    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [
                    { "id": "2000", "content": "newest line", "messagetype": "Text" },
                    { "id": "1000", "content": "older line", "messagetype": "Text" }
                ],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };
    let mut provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new());
    let lines = provider
        .load_conversation_with_transport(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("load thread");
    assert_eq!(lines[0].body, "older line");
    assert_eq!(lines[1].body, "newest line");
    assert_eq!(
        provider
            .latest_messages("19:ada_me@unq.gbl.spaces")
            .unwrap(),
        lines
    );
    assert_eq!(
        provider.last_arrival_ms("19:ada_me@unq.gbl.spaces"),
        Some(2000)
    );
}

#[tokio::test]
async fn org_library_chat_provider_opens_thread_send_and_mark_read() {
    use xbabel_core::{AccountId, ContextKind};
    use xbabel_core::{ChatLine, ChatProvider, ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut provider = TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 2,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    )
    .with_display_name("Arbeit")
    .with_conversation_messages(
        "19:ada_me@unq.gbl.spaces",
        vec![ChatLine {
            id: "1000".into(),
            body: "Ship the hub".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
        }],
        1000,
    );

    let lines = provider
        .latest_messages("19:ada_me@unq.gbl.spaces")
        .expect("latest messages");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].body, "Ship the hub");

    provider
        .mark_read("19:ada_me@unq.gbl.spaces")
        .expect("mark read");
    assert_eq!(
        provider.marked_read(),
        &["19:ada_me@unq.gbl.spaces".to_string()]
    );

    provider
        .send_text("19:ada_me@unq.gbl.spaces", "ping")
        .expect("send");
    assert_eq!(
        provider.sent_texts(),
        &[("19:ada_me@unq.gbl.spaces".into(), "ping".into())]
    );
}

#[tokio::test]
async fn org_library_chat_send_and_mark_read_with_transport_use_chatsvc() {
    use xbabel_core::ContextKind;
    use xbabel_core::{AccountId, ChatLine, ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let transport = Canned {
        answers: Mutex::new(vec![json!({ "OriginalArrivalTime": "3000" }), json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };
    let mut provider = TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 1,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    )
    .with_display_name("Arbeit")
    .with_conversation_messages(
        "19:ada_me@unq.gbl.spaces",
        vec![ChatLine {
            id: "2000".into(),
            body: "hi".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
        }],
        2000,
    );

    provider
        .send_text_with_transport(&transport, "19:ada_me@unq.gbl.spaces", "ping", "emea")
        .await
        .expect("send via chatsvc");
    provider
        .mark_read_with_transport(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("mark read via chatsvc");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests[0].method, Method::Post);
    assert!(requests[0].url.contains("/messages"));
    assert_eq!(requests[1].method, Method::Put);
    assert!(requests[1].url.contains("consumptionhorizon"));
    assert_eq!(
        provider.sent_texts(),
        &[("19:ada_me@unq.gbl.spaces".into(), "ping".into())]
    );
    assert_eq!(
        provider.marked_read(),
        &["19:ada_me@unq.gbl.spaces".to_string()]
    );
}

#[test]
fn org_library_reports_the_stored_latest_arrival_as_epoch_seconds() {
    use xbabel_core::{
        AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    };
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let provider = TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 2,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    )
    .with_conversation_messages(
        "19:ada_me@unq.gbl.spaces",
        vec![ChatLine {
            id: "1000".into(),
            body: "Ship the hub".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
        }],
        1000,
    );

    assert_eq!(
        provider.latest_message_epoch_secs("19:ada_me@unq.gbl.spaces"),
        Some(1)
    );
}

#[tokio::test]
async fn org_live_send_posts_the_message() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "properties": { "alerts": "0" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({"value": []}),
                json!({ "OriginalArrivalTime": "3000" }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));

    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("live org page");

    provider
        .send_text("19:ada_me@unq.gbl.spaces", "ping an gb")
        .expect("send");

    let urls: Vec<String> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.url.clone())
        .collect();
    assert!(
        urls.iter().any(|url| url.contains("/messages")),
        "live send must post the message, got {urls:?}"
    );
}

#[tokio::test]
async fn org_live_mark_read_posts_the_horizon() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                    "properties": { "alerts": "0" },
                    "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                }]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));

    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("live org page");

    provider
        .mark_read("19:ada_me@unq.gbl.spaces")
        .expect("mark read");

    let urls: Vec<String> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.url.clone())
        .collect();
    assert!(
        urls.iter().any(|url| url.contains("consumptionhorizon")),
        "live mark-read must write the horizon, got {urls:?}"
    );
}

#[tokio::test]
async fn org_live_edit_posts_the_change() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                    "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                }]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    provider
        .edit_message("19:ada_me@unq.gbl.spaces", "9", "changed")
        .expect("edit");
    let urls: Vec<String> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.url.clone())
        .collect();
    assert!(
        urls.iter().any(|url| url.contains("/messages/9")),
        "live edit must put the message, got {urls:?}"
    );
}

#[tokio::test]
async fn org_live_send_with_mention_posts_the_mention_property() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({ "value": [] }),
                json!({ "OriginalArrivalTime": "1000" }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    provider
        .send_mention("19:ada_me@unq.gbl.spaces", "hi Ada", "8:orgid:ada", "Ada")
        .expect("mention");
    let bodies: Vec<Value> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter_map(|request| request.body.clone())
        .collect();
    let mentions = bodies
        .iter()
        .find_map(|body| body.pointer("/properties/mentions").and_then(Value::as_str))
        .unwrap_or("");
    assert!(
        mentions.contains("8:orgid:ada") && mentions.contains("Ada"),
        "mention post must carry the mention property, got {bodies:?}"
    );
}

#[tokio::test]
async fn org_live_send_gif_posts_the_gif_body() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({ "value": [] }),
                json!({ "OriginalArrivalTime": "1000" }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    provider
        .send_gif(
            "19:ada_me@unq.gbl.spaces",
            "https://media0.giphy.com/media/a/giphy.gif",
            "Wave",
        )
        .expect("gif");
    let bodies: Vec<Value> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter_map(|request| request.body.clone())
        .collect();
    let posted = bodies.iter().any(|body| {
        body["content"]
            .as_str()
            .unwrap_or("")
            .contains("schema.skype.com/Giphy")
    });
    assert!(
        posted,
        "live GIF send must post the GIF body, got {bodies:?}"
    );
}

#[tokio::test]
async fn org_profile_photo_fetch_is_the_conversation_image() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({ "value": [] }),
                json!({ "contentBase64": "abc" }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    provider
        .load_profile_photo("19:ada_me@unq.gbl.spaces", "ada-guid")
        .expect("photo");
    assert_eq!(
        provider.supplied_conversation_image("19:ada_me@unq.gbl.spaces"),
        Some("data:image/jpeg;base64,abc".to_string())
    );
    let urls: Vec<String> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.url.clone())
        .collect();
    assert!(
        urls.iter()
            .any(|url| url.contains("/users/ada-guid/photos/240x240/$value")),
        "profile photo must fetch the Graph photo, got {urls:?}"
    );
}

#[tokio::test]
async fn org_listing_marks_pinned_muted_and_hidden() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let row = |id: &str, extra: Value| {
        let mut conversation = json!({
            "id": id,
            "threadProperties": { "productThreadType": "OneToOneChat", "topic": id },
            "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
        });
        if let (Some(map), Some(Value::Object(extra))) = (conversation.as_object_mut(), Some(extra))
        {
            for (key, value) in extra {
                map.insert(key, value);
            }
        }
        conversation
    };
    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [
                    row("19:pin_me@unq.gbl.spaces", json!({"properties": {"favorite": "true"}})),
                    row("19:mute_me@unq.gbl.spaces", json!({"properties": {"alerts": "off"}})),
                    row("19:hide_me@unq.gbl.spaces", json!({"isHidden": true}))
                ]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    assert!(provider.conversation_pinned("19:pin_me@unq.gbl.spaces"));
    assert!(provider.conversation_muted("19:mute_me@unq.gbl.spaces"));
    assert!(provider.conversation_hidden("19:hide_me@unq.gbl.spaces"));
    assert!(!provider.conversation_pinned("19:mute_me@unq.gbl.spaces"));
}

#[tokio::test]
async fn org_listing_hides_a_chat_teams_marked_hidden() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let row = |id: &str, extra: Value| {
        let mut conversation = json!({
            "id": id,
            "threadProperties": { "productThreadType": "OneToOneChat", "topic": id },
            "lastMessage": { "content": "hi", "imdisplayname": "Ada", "originalarrivaltime": "1970-01-01T00:00:05Z" }
        });
        if let (Some(map), Some(Value::Object(extra))) = (conversation.as_object_mut(), Some(extra))
        {
            for (key, value) in extra {
                map.insert(key, value);
            }
        }
        conversation
    };
    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [
                    row("19:flag@unq.gbl.spaces", json!({"threadProperties": {"productThreadType": "OneToOneChat", "topic": "flag", "hidden": "true"}})),
                    row("19:stale@unq.gbl.spaces", json!({"properties": {"unpinnedTime": 9_000}})),
                    row("19:revived@unq.gbl.spaces", json!({"properties": {"unpinnedTime": 1_000}}))
                ]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    assert!(provider.conversation_hidden("19:flag@unq.gbl.spaces"));
    assert!(provider.conversation_hidden("19:stale@unq.gbl.spaces"));
    assert!(!provider.conversation_hidden("19:revived@unq.gbl.spaces"));
}

#[tokio::test]
async fn org_listing_omits_an_empty_meeting_and_a_left_chat() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [
                    {
                        "id": "19:empty-meeting@thread.v2",
                        "threadProperties": { "productThreadType": "Meeting", "topic": "Daily Meeting" },
                        "properties": { "isemptyconversation": "True" },
                        "lastMessage": { "content": "", "originalarrivaltime": "1970-01-01T00:00:05Z" }
                    },
                    {
                        "id": "19:kept-meeting@thread.v2",
                        "threadProperties": { "productThreadType": "Meeting", "topic": "Abstimmung" },
                        "properties": { "isemptyconversation": "False" },
                        "lastMessage": { "content": "hi", "originalarrivaltime": "1970-01-01T00:00:05Z" }
                    },
                    {
                        "id": "19:left@unq.gbl.spaces",
                        "threadProperties": {
                            "productThreadType": "OneToOneChat",
                            "topic": "Ada",
                            "lastleaveat": "1700000000000"
                        },
                        "lastMessage": { "content": "hi", "originalarrivaltime": "1970-01-01T00:00:05Z" }
                    }
                ]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    let ids: Vec<_> = provider
        .list_conversations()
        .expect("list")
        .into_iter()
        .map(|chat| chat.id)
        .collect();
    assert_eq!(ids, ["19:kept-meeting@thread.v2"]);
}

#[tokio::test]
async fn org_live_read_receipts_read_the_horizons() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({ "value": [] }),
                json!({
                    "consumptionhorizons": [{
                        "id": "8:orgid:ada",
                        "consumptionhorizon": "1000;2000;9"
                    }]
                }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    let receipts = provider
        .read_receipts("19:ada_me@unq.gbl.spaces")
        .expect("receipts");
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].reader_id, "ada");
    assert_eq!(receipts[0].message_id, "9");
    let urls: Vec<String> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.url.clone())
        .collect();
    assert!(
        urls.iter().any(|url| url.contains("consumptionhorizons")),
        "live receipts must read the horizons, got {urls:?}"
    );
}

#[tokio::test]
async fn org_live_reply_posts_the_message_reference() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({ "value": [] }),
                json!({ "OriginalArrivalTime": "1000" }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    provider
        .send_reply("19:ada_me@unq.gbl.spaces", "yes", "9", "earlier")
        .expect("reply");
    let bodies: Vec<Value> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter_map(|request| request.body.clone())
        .collect();
    let quoted = bodies.iter().any(|body| {
        body["attachments"].as_array().is_some_and(|items| {
            items.iter().any(|item| {
                item["contentType"].as_str() == Some("messageReference")
                    && item["id"].as_str() == Some("9")
            })
        })
    });
    assert!(quoted, "reply must post a messageReference, got {bodies:?}");
}

#[tokio::test]
async fn org_live_link_preview_reads_the_title() {
    use std::sync::Arc;

    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            self.0.requests.lock().unwrap().push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: self
                    .0
                    .answers
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or(json!({})),
                retry_after: None,
            })
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({ "value": [] }),
                json!({
                    "target_url": "https://example.test/a",
                    "title": "Example"
                }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");
    let title = provider
        .preview_link("https://example.test/a")
        .expect("preview");
    assert_eq!(title, "Example");
    let urls: Vec<String> = transport
        .0
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.url.clone())
        .collect();
    assert!(
        urls.iter().any(|url| url.contains("/urlp/v1/url/info")),
        "link preview must call urlp, got {urls:?}"
    );
}

#[tokio::test]
async fn org_send_fenced_code_posts_pre_code_html() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({ "OriginalArrivalTime": "3000" })].into()),
        requests: Mutex::new(Vec::new()),
    };

    send_org_text(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "Look\n```python\nprint(1 < 2)\n```",
        "Arbeit",
        "emea",
    )
    .await
    .expect("fenced code send");

    let requests = transport.requests.lock().unwrap().clone();
    let content = requests[0]
        .body
        .as_ref()
        .and_then(|b| b["content"].as_str())
        .unwrap_or("");
    assert!(
        content.contains("<pre class=\"language-python\"><code>print(1 &lt; 2)</code></pre>"),
        "expected native Teams pre/code HTML, got {content:?}"
    );
    assert!(
        content.contains("Look") && !content.contains("```"),
        "surrounding text should remain without raw fences, got {content:?}"
    );
}
