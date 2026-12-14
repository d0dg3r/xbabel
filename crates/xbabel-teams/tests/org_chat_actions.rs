//! network-off-the-chat-mutations 04: the Teams Org **Provider** runs each chat action off the
//! caller (ADR-0038). Fake chatsvc transport with recorded answers; posts wait on a gate.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use tokio::sync::Semaphore;
use xbabel_core::{AccountId, ChatAction, ChatActionOutcome, ChatProvider, FinishedChatAction};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// chatsvc as recorded: the first list page, empty profile reads, and post answers that wait
/// for the test to open the gate.
#[derive(Clone)]
struct GatedChatsvc(Arc<Gate>);

struct Gate {
    open: Semaphore,
    post_answers: Mutex<VecDeque<(u16, Value)>>,
    requests: Mutex<Vec<Request>>,
}

impl GatedChatsvc {
    fn answering_posts(answers: Vec<(u16, Value)>) -> Self {
        Self(Arc::new(Gate {
            open: Semaphore::new(0),
            post_answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        }))
    }

    fn release_one(&self) {
        self.0.open.add_permits(1);
    }

    fn posts(&self) -> Vec<Request> {
        self.0
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| is_message_post(request))
            .cloned()
            .collect()
    }

    fn wait_for_posts(&self, count: usize) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while self.posts().len() < count && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(self.posts().len(), count, "posts reached chatsvc");
    }
}

impl MessageTransport for GatedChatsvc {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.0.requests.lock().unwrap().push(request.clone());
        if !is_message_post(&request) {
            let body = if request.url.contains("/conversations?") {
                json!({
                    "conversations": [{
                        "id": ADA,
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                })
            } else {
                json!({ "value": [] })
            };
            return Ok(ApiResponse {
                status: 200,
                body,
                retry_after: None,
            });
        }
        self.0.open.acquire().await.expect("gate").forget();
        let (status, body) = self
            .0
            .post_answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or((200, json!({})));
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

fn is_message_post(request: &Request) -> bool {
    request.method == Method::Post && request.url.ends_with("/messages")
}

fn org_provider(chatsvc: &GatedChatsvc) -> (tokio::runtime::Runtime, TeamsOrgLibraryChat) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime");
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            chatsvc.clone(),
            AccountId("teams-org".into()),
            "emea",
            "8:orgid:me",
        ))
        .expect("first page");
    (runtime, provider)
}

fn take_within(provider: &mut TeamsOrgLibraryChat, count: usize) -> Vec<FinishedChatAction> {
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut finished = Vec::new();
    while finished.len() < count && Instant::now() < deadline {
        finished.extend(provider.take_finished_chat_actions());
        std::thread::sleep(Duration::from_millis(2));
    }
    finished
}

#[test]
fn started_send_finishes_with_the_server_message_id_after_the_post_answer() {
    let chatsvc = GatedChatsvc::answering_posts(vec![(
        201,
        json!({ "OriginalArrivalTime": 1700000005000_i64 }),
    )]);
    let (_runtime, mut provider) = org_provider(&chatsvc);

    let ticket = provider
        .begin_chat_action(ChatAction::SendText {
            conversation_id: ADA.into(),
            text: "hello".into(),
        })
        .expect("started");
    chatsvc.wait_for_posts(1);
    assert!(provider.take_finished_chat_actions().is_empty());

    chatsvc.release_one();
    assert_eq!(
        take_within(&mut provider, 1),
        vec![FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Sent {
                message_id: "1700000005000".into()
            }),
        }]
    );
}

#[test]
fn refused_post_finishes_as_an_error_and_keeps_the_other_finished_send() {
    let chatsvc = GatedChatsvc::answering_posts(vec![
        (403, json!({ "message": "forbidden" })),
        (201, json!({ "OriginalArrivalTime": "1700000006000" })),
    ]);
    let (_runtime, mut provider) = org_provider(&chatsvc);
    let send = |text: &str| ChatAction::SendText {
        conversation_id: ADA.into(),
        text: text.into(),
    };

    let refused = provider.begin_chat_action(send("first")).expect("started");
    chatsvc.wait_for_posts(1);
    chatsvc.release_one();
    let accepted = provider.begin_chat_action(send("second")).expect("started");
    chatsvc.wait_for_posts(2);
    chatsvc.release_one();

    let finished = take_within(&mut provider, 2);
    assert_eq!(finished.len(), 2);
    assert!(
        finished
            .iter()
            .any(|action| action.ticket == refused && action.result.is_err())
    );
    assert!(finished.contains(&FinishedChatAction {
        ticket: accepted,
        result: Ok(ChatActionOutcome::Sent {
            message_id: "1700000006000".into()
        }),
    }));
}

#[test]
fn quote_replies_post_fresh_client_message_ids() {
    let answer = || (201, json!({ "OriginalArrivalTime": "1700000007000" }));
    let chatsvc = GatedChatsvc::answering_posts(vec![answer(), answer()]);
    let (_runtime, mut provider) = org_provider(&chatsvc);
    let reply = || ChatAction::SendReply {
        conversation_id: ADA.into(),
        text: "agreed".into(),
        quoted_message_id: "1700000000000".into(),
        quoted_preview: "hi".into(),
    };

    provider.begin_chat_action(reply()).expect("started");
    provider.begin_chat_action(reply()).expect("started");
    chatsvc.wait_for_posts(2);
    chatsvc.release_one();
    chatsvc.release_one();
    take_within(&mut provider, 2);

    let client_ids: Vec<Value> = chatsvc
        .posts()
        .iter()
        .map(|post| post.body.as_ref().expect("post body")["clientmessageid"].clone())
        .collect();
    assert_ne!(client_ids[0], json!("1"));
    assert_ne!(client_ids[1], json!("1"));
    assert_ne!(client_ids[0], client_ids[1]);
}
