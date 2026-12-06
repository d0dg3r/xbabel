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
                body: self.0.answers.lock().unwrap().pop_front().unwrap_or(json!({})),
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
