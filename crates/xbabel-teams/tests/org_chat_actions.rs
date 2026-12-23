//! network-off-the-chat-mutations 04: the Teams Org **Provider** runs each chat action off the
//! caller (ADR-0038). Fake chatsvc transport with recorded answers; posts wait on a gate.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use tokio::sync::Semaphore;
use xbabel_core::{
    AccountId, ChatAction, ChatActionOutcome, ChatProvider, FinishedChatAction, ProviderError,
};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// chatsvc as recorded: the first list page and empty profile reads; once armed, every write
/// waits for the test to open the gate and then takes the next recorded answer.
#[derive(Clone)]
struct GatedChatsvc(Arc<Gate>);

struct Gate {
    armed: AtomicBool,
    open: Semaphore,
    post_answers: Mutex<VecDeque<(u16, Value)>>,
    requests: Mutex<Vec<Request>>,
}

impl GatedChatsvc {
    fn answering_posts(answers: Vec<(u16, Value)>) -> Self {
        Self(Arc::new(Gate {
            armed: AtomicBool::new(false),
            open: Semaphore::new(0),
            post_answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        }))
    }

    fn release_one(&self) {
        self.0.open.add_permits(1);
    }

    fn writes(&self) -> Vec<Request> {
        self.0
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.method != Method::Get)
            .cloned()
            .collect()
    }

    fn wait_for_writes(&self, count: usize) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while self.writes().len() < count && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(self.writes().len(), count, "writes reached chatsvc");
    }
}

impl MessageTransport for GatedChatsvc {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let write = self.0.armed.load(Ordering::SeqCst) && request.method != Method::Get;
        if write {
            self.0.requests.lock().unwrap().push(request.clone());
        } else {
            let body = if request.url.contains("/conversations?") {
                json!({
                    "conversations": [{
                        "id": ADA,
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                })
            } else if request.url.contains("/messages/") {
                // An edit reads the message it replaces.
                json!({ "content": "hi", "messagetype": "Text" })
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
        assert_ne!(status, 0, "a recorded panic inside the transport");
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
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
    chatsvc.0.armed.store(true, Ordering::SeqCst);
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
    chatsvc.wait_for_writes(1);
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
    chatsvc.wait_for_writes(1);
    chatsvc.release_one();
    let accepted = provider.begin_chat_action(send("second")).expect("started");
    chatsvc.wait_for_writes(2);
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
    chatsvc.wait_for_writes(2);
    chatsvc.release_one();
    chatsvc.release_one();
    take_within(&mut provider, 2);

    let client_ids: Vec<Value> = chatsvc
        .writes()
        .iter()
        .map(|post| post.body.as_ref().expect("post body")["clientmessageid"].clone())
        .collect();
    assert_ne!(client_ids[0], json!("1"));
    assert_ne!(client_ids[1], json!("1"));
    assert_ne!(client_ids[0], client_ids[1]);
}

/// Start `action`, see that it has not finished while chatsvc holds its write, then answer.
fn finish_after_answer(
    action: ChatAction,
    answer: (u16, Value),
) -> (
    tokio::runtime::Runtime,
    TeamsOrgLibraryChat,
    Request,
    Result<ChatActionOutcome, ProviderError>,
) {
    let chatsvc = GatedChatsvc::answering_posts(vec![answer]);
    let (runtime, mut provider) = org_provider(&chatsvc);
    let ticket = provider.begin_chat_action(action).expect("started");
    chatsvc.wait_for_writes(1);
    assert!(provider.take_finished_chat_actions().is_empty());
    chatsvc.release_one();
    let finished = take_within(&mut provider, 1);
    assert_eq!(finished.len(), 1, "one finished action");
    assert_eq!(finished[0].ticket, ticket);
    let write = chatsvc.writes().remove(0);
    let result = finished[0].result.clone();
    (runtime, provider, write, result)
}

#[test]
fn quote_reply_finishes_with_the_server_message_id() {
    let (_runtime, _provider, _write, result) = finish_after_answer(
        ChatAction::SendReply {
            conversation_id: ADA.into(),
            text: "agreed".into(),
            quoted_message_id: "1700000000000".into(),
            quoted_preview: "hi".into(),
        },
        (201, json!({ "OriginalArrivalTime": 1700000008000_i64 })),
    );
    assert_eq!(
        result,
        Ok(ChatActionOutcome::Sent {
            message_id: "1700000008000".into()
        })
    );
}

#[test]
fn mention_finishes_with_the_server_message_id() {
    let (_runtime, _provider, write, result) = finish_after_answer(
        ChatAction::SendMention {
            conversation_id: ADA.into(),
            text: "Ada, look".into(),
            mention_mri: "8:orgid:ada".into(),
            mention_name: "Ada".into(),
        },
        (201, json!({ "OriginalArrivalTime": "1700000009000" })),
    );
    assert!(write.body.expect("post body")["properties"]["mentions"].is_string());
    assert_eq!(
        result,
        Ok(ChatActionOutcome::Sent {
            message_id: "1700000009000".into()
        })
    );
}

#[test]
fn mark_read_finishes_once_chatsvc_takes_the_read_horizon() {
    let (_runtime, provider, write, result) = finish_after_answer(
        ChatAction::MarkRead {
            conversation_id: ADA.into(),
        },
        (200, json!({})),
    );
    assert!(write.url.contains("consumptionhorizon"), "{}", write.url);
    assert_eq!(result, Ok(ChatActionOutcome::Done));
    assert_eq!(provider.marked_read(), [ADA.to_string()]);
}

#[test]
fn edit_finishes_once_chatsvc_takes_the_new_text() {
    let (_runtime, _provider, write, result) = finish_after_answer(
        ChatAction::EditMessage {
            conversation_id: ADA.into(),
            message_id: "1700000000000".into(),
            text: "fixed".into(),
        },
        (200, json!({})),
    );
    assert_eq!(
        (
            write.method,
            write.body.expect("edit body")["content"].clone()
        ),
        (Method::Put, json!("fixed"))
    );
    assert_eq!(result, Ok(ChatActionOutcome::Done));
}

#[test]
fn delete_finishes_once_chatsvc_takes_the_soft_delete() {
    let (_runtime, _provider, write, result) = finish_after_answer(
        ChatAction::DeleteMessage {
            conversation_id: ADA.into(),
            message_id: "1700000000000".into(),
        },
        (200, json!({})),
    );
    assert_eq!(write.method, Method::Delete);
    assert_eq!(result, Ok(ChatActionOutcome::Done));
}

#[test]
fn reaction_finishes_once_chatsvc_takes_the_emotion() {
    let (_runtime, _provider, write, result) = finish_after_answer(
        ChatAction::AddReaction {
            conversation_id: ADA.into(),
            message_id: "1700000000000".into(),
            reaction: "👍".into(),
        },
        (200, json!({})),
    );
    assert!(write.url.contains("emotions"), "{}", write.url);
    assert_eq!(result, Ok(ChatActionOutcome::Done));
}

#[test]
fn gif_finishes_with_the_server_message_id() {
    let (_runtime, _provider, write, result) = finish_after_answer(
        ChatAction::SendGif {
            conversation_id: ADA.into(),
            gif_url: "https://media.giphy.com/media/x/giphy.gif".into(),
            title: "wave".into(),
        },
        (201, json!({ "OriginalArrivalTime": "1700000010000" })),
    );
    assert!(
        write.body.expect("post body")["content"]
            .as_str()
            .is_some_and(|html| html.contains("Giphy"))
    );
    assert_eq!(
        result,
        Ok(ChatActionOutcome::Sent {
            message_id: "1700000010000".into()
        })
    );
}

/// A snapshot provider holding one loaded line with the user's 👍 and one **ScheduledMessage**.
fn snapshot_provider() -> TeamsOrgLibraryChat {
    let mut line = xbabel_core::ChatLine::plain("1700000000000", "hi");
    line.parts.push(xbabel_core::MessagePart::Reaction {
        key: "👍".into(),
        user_id: Some("me".into()),
    });
    let mut provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(ADA, vec![line], 1_700_000_000_000);
    provider.remember_scheduled_message(xbabel_core::ScheduledMessage {
        id: "d1".into(),
        account_id: AccountId("teams-org".into()),
        conversation_or_channel_id: ADA.into(),
        body: "later".into(),
        send_at_epoch_secs: 1_791_784_800,
    });
    provider
}

/// The blocking `ChatProvider` method an action stands for.
type BlockingCall = fn(&mut TeamsOrgLibraryChat) -> Result<(), ProviderError>;

#[test]
fn actions_without_a_chatsvc_call_finish_with_the_blocking_result() {
    let message = || "1700000000000".to_string();
    let cases: Vec<(ChatAction, BlockingCall)> = vec![
        (
            ChatAction::RemoveReaction {
                conversation_id: ADA.into(),
                message_id: message(),
                reaction: "👍".into(),
            },
            |provider| provider.remove_reaction(ADA, "1700000000000", "👍"),
        ),
        (
            ChatAction::UndoDeleteMessage {
                conversation_id: ADA.into(),
                message_id: message(),
            },
            |provider| provider.undo_delete_message(ADA, "1700000000000"),
        ),
        (
            ChatAction::InvokeCardAction {
                conversation_id: ADA.into(),
                message_id: "missing".into(),
                action_name: "approve".into(),
                action_value_json: "{}".into(),
            },
            |provider| provider.invoke_card_action(ADA, "missing", "approve", "{}"),
        ),
        (
            ChatAction::CreateScheduledMessage {
                conversation_or_channel_id: ADA.into(),
                text: "later".into(),
                send_at_epoch_secs: 1_791_784_800,
            },
            |provider| {
                provider
                    .create_scheduled_message(ADA, "later", 1_791_784_800)
                    .map(drop)
            },
        ),
        (
            ChatAction::CancelScheduledMessage {
                scheduled_message_id: "d1".into(),
            },
            |provider| provider.cancel_scheduled_message("d1"),
        ),
    ];

    for (action, blocking) in cases {
        let expected = blocking(&mut snapshot_provider()).map(|()| ChatActionOutcome::Done);
        let mut provider = snapshot_provider();
        let ticket = provider.begin_chat_action(action.clone()).expect("started");
        assert_eq!(
            provider.take_finished_chat_actions(),
            vec![FinishedChatAction {
                ticket,
                result: expected,
            }],
            "{action:?}"
        );
    }
}

#[test]
fn a_finished_send_wakes_the_hub_once_its_answer_is_ready_to_take() {
    let chatsvc = GatedChatsvc::answering_posts(vec![(
        201,
        json!({ "OriginalArrivalTime": 1700000008000_i64 }),
    )]);
    let (_runtime, mut provider) = org_provider(&chatsvc);
    let (woke, wakes) = std::sync::mpsc::channel();
    provider.set_result_waker(xbabel_core::ResultWaker::new(move || {
        let _ = woke.send(());
    }));

    provider
        .begin_chat_action(ChatAction::SendText {
            conversation_id: ADA.into(),
            text: "hello".into(),
        })
        .expect("started");
    chatsvc.wait_for_writes(1);
    assert!(wakes.try_recv().is_err());
    chatsvc.release_one();

    wakes
        .recv_timeout(Duration::from_secs(3))
        .expect("the finished send wakes the Hub");
    assert_eq!(provider.take_finished_chat_actions().len(), 1);
}

#[test]
fn a_finished_history_load_wakes_the_hub_once_its_lines_are_ready_to_take() {
    let chatsvc = GatedChatsvc::answering_posts(Vec::new());
    let (_runtime, mut provider) = org_provider(&chatsvc);
    let (woke, wakes) = std::sync::mpsc::channel();
    provider.set_result_waker(xbabel_core::ResultWaker::new(move || {
        let _ = woke.send(());
    }));

    assert!(provider.begin_background_latest_messages(ADA));

    wakes
        .recv_timeout(Duration::from_secs(3))
        .expect("the finished load wakes the Hub");
    assert!(provider.take_background_latest_messages().is_some());
}

#[test]
fn a_snapshot_send_finishes_done_without_a_made_up_server_id() {
    let mut provider = snapshot_provider();
    let ticket = provider
        .begin_chat_action(ChatAction::SendText {
            conversation_id: ADA.into(),
            text: "hello".into(),
        })
        .expect("started");
    assert_eq!(
        provider.take_finished_chat_actions(),
        vec![FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Done),
        }]
    );
}

#[test]
fn a_snapshot_gif_finishes_done_without_a_made_up_server_id() {
    let mut provider = snapshot_provider();
    let ticket = provider
        .begin_chat_action(ChatAction::SendGif {
            conversation_id: ADA.into(),
            gif_url: "https://media.example/cat.gif".into(),
            title: "cat".into(),
        })
        .expect("started");
    assert_eq!(
        provider.take_finished_chat_actions(),
        vec![FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Done),
        }]
    );
}

#[test]
fn a_panic_inside_a_started_action_finishes_it_as_an_error() {
    let chatsvc = GatedChatsvc::answering_posts(vec![(0, json!({}))]);
    let (_runtime, mut provider) = org_provider(&chatsvc);

    let ticket = provider
        .begin_chat_action(ChatAction::SendText {
            conversation_id: ADA.into(),
            text: "hello".into(),
        })
        .expect("started");
    chatsvc.release_one();

    let finished = take_within(&mut provider, 1);
    assert_eq!(finished.len(), 1, "the action never landed");
    assert_eq!(finished[0].ticket, ticket);
    assert!(finished[0].result.is_err());
}
