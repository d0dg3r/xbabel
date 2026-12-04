//! Org Channel list from chatsvc — own list beside Conversations; no browser, no tokens.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::AccountId;
use xbabel_teams::org_chat::{latest_org_messages, list_org_channels, send_org_channel_text};

struct Canned {
    answers: Mutex<VecDeque<Value>>,
    requests: Mutex<Vec<String>>,
}

impl MessageTransport for &Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.url.clone());
        Ok(ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        })
    }
}

#[derive(Clone)]
struct SharedCanned(Arc<Canned>);

impl MessageTransport for SharedCanned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let canned = &*self.0;
        MessageTransport::send(&canned, request).await
    }
}

#[tokio::test]
async fn lists_org_channel_summaries_from_chatsvc_without_browser() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [{
                    "id": "19:channel-general@thread.tacv2",
                    "threadProperties": {
                        "threadType": "topic",
                        "topic": "General"
                    },
                    "properties": { "alerts": "3" },
                    "lastMessage": { "content": "stand-up notes" }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let channels = list_org_channels(&transport, &AccountId("teams-org".into()), "emea")
        .await
        .expect("Org Channel list should succeed on a fake MessageTransport");

    assert_eq!(channels.len(), 1);
    let row = &channels[0];
    assert_eq!(row.id, "19:channel-general@thread.tacv2");
    assert_eq!(row.account_id, AccountId("teams-org".into()));
    assert_eq!(row.title, "General");
    assert_eq!(row.unread_count, 3);
    assert_eq!(row.latest_line, "stand-up notes");
}

#[tokio::test]
async fn org_library_chat_provider_lists_channels_beside_conversations() {
    use xbabel_core::ChatProvider;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "conversations": [
                    {
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": {
                            "productThreadType": "OneToOneChat",
                            "topic": "Ada Lovelace"
                        },
                        "properties": { "alerts": "1" },
                        "lastMessage": { "content": "hi" }
                    },
                    {
                        "id": "19:channel-general@thread.tacv2",
                        "threadProperties": {
                            "threadType": "topic",
                            "topic": "General"
                        },
                        "properties": { "alerts": "3" },
                        "lastMessage": { "content": "stand-up notes" }
                    }
                ],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        SharedCanned(Arc::new(transport)),
        AccountId("teams-org".into()),
        "emea",
        "account-mri",
    )
    .await
    .expect("fetch Org library chat");

    let conversations = provider.list_conversations().expect("Conversation list");
    assert_eq!(conversations.len(), 1);
    assert_eq!(conversations[0].id, "19:ada_me@unq.gbl.spaces");

    let channels = provider.list_channels().expect("Channel list");
    assert_eq!(channels.len(), 1);
    assert_eq!(channels[0].id, "19:channel-general@thread.tacv2");
    assert_eq!(channels[0].title, "General");
    assert_eq!(channels[0].account_id, AccountId("teams-org".into()));
}

#[tokio::test]
async fn loads_org_channel_posts_and_replies_from_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [
                    {
                        "id": "1001",
                        "content": "<p>stand-up notes</p>",
                        "messagetype": "RichText/Html"
                    },
                    {
                        "id": "1002",
                        "content": "<p>ack</p>",
                        "messagetype": "RichText/Html",
                        "properties": { "importance": "", "subject": "" }
                    }
                ],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:channel-general@thread.tacv2", "emea")
        .await
        .expect("Channel thread should load on a fake MessageTransport");

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].id, "1002");
    assert_eq!(lines[0].body, "<p>ack</p>");
    assert_eq!(lines[1].id, "1001");
    assert_eq!(lines[1].body, "<p>stand-up notes</p>");

    let urls = transport.requests.lock().unwrap().clone();
    assert!(
        urls.iter().any(|url| {
            url.contains("/conversations/19%3Achannel-general%40thread.tacv2/messages")
                || url.contains("/conversations/19:channel-general@thread.tacv2/messages")
        }),
        "thread must read Org chatsvc channel messages, got {urls:?}"
    );
}

#[tokio::test]
async fn sends_org_channel_text_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "OriginalArrivalTime": "3003"
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let message_id = send_org_channel_text(
        &transport,
        "emea",
        "19:channel-general@thread.tacv2",
        "Ship the hub",
        "Joe",
    )
    .await
    .expect("Channel send should succeed on a fake MessageTransport");

    assert_eq!(message_id, "3003");
    let urls = transport.requests.lock().unwrap().clone();
    assert!(
        urls.iter().any(|url| {
            (url.contains("/conversations/19%3Achannel-general%40thread.tacv2/messages")
                || url.contains("/conversations/19:channel-general@thread.tacv2/messages"))
                && !url.contains("/epochTimeStamp/")
        }),
        "send must POST Org chatsvc channel messages, got {urls:?}"
    );
}
