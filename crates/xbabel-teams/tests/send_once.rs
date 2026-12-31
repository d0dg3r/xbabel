//! A message whose answer got lost is not sent again (hub-upstream-ui-ports 26).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::{
    AccountId, ChatAction, ChatActionOutcome, ChatProvider, ProviderError, SendAttempt,
};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

#[derive(Default)]
struct Service {
    /// The messages of the **Conversation**, newest first.
    messages: Vec<Value>,
    /// The next posts arrive, but their answers do not.
    lost_answers: usize,
    /// The next posts do not arrive at all.
    lost_posts: usize,
    history_down: bool,
}

/// chatsvc, which keeps what is posted.
#[derive(Clone, Default)]
struct Chatsvc(Arc<Mutex<Service>>);

impl Chatsvc {
    fn set(&self, change: impl FnOnce(&mut Service)) {
        change(&mut self.0.lock().unwrap());
    }

    /// The id the **Hub** chose and the words of each message.
    fn messages(&self) -> Vec<(String, String)> {
        let service = self.0.lock().unwrap();
        let text = |message: &Value, name: &str| message[name].as_str().unwrap().to_owned();
        let messages = service.messages.iter();
        messages
            .map(|message| (text(message, "clientmessageid"), text(message, "content")))
            .collect()
    }
}

impl MessageTransport for Chatsvc {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let mut service = self.0.lock().unwrap();
        let answer = |status, body| {
            Ok(ApiResponse {
                status,
                body,
                retry_after: None,
            })
        };
        if request.method == Method::Get {
            return match (request.url.contains("/messages?"), service.history_down) {
                (true, true) => answer(503, json!({})),
                (true, false) => answer(200, json!({ "messages": service.messages })),
                (false, _) => answer(200, json!({ "conversations": [], "value": [] })),
            };
        }
        if service.lost_posts > 0 {
            service.lost_posts -= 1;
            return answer(503, json!({}));
        }
        let id = format!("17000000000{:02}", service.messages.len());
        let mut message = request.body.expect("message");
        message["id"] = json!(id);
        service.messages.insert(0, message);
        if service.lost_answers > 0 {
            service.lost_answers -= 1;
            return answer(504, json!({}));
        }
        answer(201, json!({ "OriginalArrivalTime": id }))
    }
}

/// A Teams **Account** over the fake service.
struct Desk {
    chatsvc: Chatsvc,
    provider: Box<dyn ChatProvider>,
    _runtime: tokio::runtime::Runtime,
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

impl Desk {
    fn org() -> Self {
        let (runtime, chatsvc) = (runtime(), Chatsvc::default());
        let provider = runtime
            .block_on(TeamsOrgLibraryChat::fetch_with_transport(
                chatsvc.clone(),
                AccountId("teams-org".into()),
                "emea",
                "8:orgid:me",
            ))
            .expect("org");
        Self {
            chatsvc,
            provider: Box::new(provider),
            _runtime: runtime,
        }
    }

    fn personal() -> Self {
        let (runtime, chatsvc) = (runtime(), Chatsvc::default());
        let account = AccountId("teams-personal".into());
        let page = PersonalChatsvcPageFetchTransport::new(chatsvc.clone());
        let provider = TeamsPersonalLibraryChat::connected(account, Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(page));
        Self {
            chatsvc,
            provider: Box::new(provider),
            _runtime: runtime,
        }
    }

    fn send(
        &mut self,
        action: &ChatAction,
        attempt: &SendAttempt,
    ) -> Result<ChatActionOutcome, ProviderError> {
        let ticket = self.provider.begin_send(action.clone(), attempt);
        let ticket = ticket.expect("started");
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(finished) = self.provider.take_finished_chat_actions().pop() {
                assert_eq!(finished.ticket, ticket);
                return finished.result;
            }
            assert!(Instant::now() < deadline, "the send never finished");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

fn hello() -> ChatAction {
    ChatAction::SendText {
        conversation_id: ADA.into(),
        text: "hello".into(),
    }
}

fn reply() -> ChatAction {
    ChatAction::SendReply {
        conversation_id: ADA.into(),
        text: "hello".into(),
        quoted_message_id: "1600000000000".into(),
        quoted_preview: "hi".into(),
    }
}

fn sent(message_id: &str) -> Result<ChatActionOutcome, ProviderError> {
    let message_id = message_id.into();
    Ok(ChatActionOutcome::Sent { message_id })
}

#[test]
fn a_message_that_arrived_without_an_answer_is_found_and_not_sent_again() {
    for (mut desk, action) in [
        (Desk::org(), hello()),
        (Desk::org(), reply()),
        (Desk::personal(), hello()),
    ] {
        desk.chatsvc.set(|service| service.lost_answers = 1);
        let first = SendAttempt::first();
        desk.send(&action, &first).expect_err("the answer got lost");

        // Another message with the same words came in between; it is not the one.
        desk.send(&action, &SendAttempt::first()).expect("other");
        assert_eq!(desk.send(&action, &first.again()), sent("1700000000000"));
        let messages = desk.chatsvc.messages();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[1].0, first.message_id());
    }
}

#[test]
fn a_message_that_never_arrived_is_sent_again_with_the_same_id() {
    for mut desk in [Desk::org(), Desk::personal()] {
        desk.chatsvc.set(|service| service.lost_posts = 1);
        let first = SendAttempt::first();
        desk.send(&hello(), &first).expect_err("the post got lost");
        assert_eq!(desk.send(&hello(), &first.again()), sent("1700000000000"));
        let messages = desk.chatsvc.messages();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].0, first.message_id());
    }
}

#[test]
fn while_the_messages_cannot_be_read_a_retry_sends_nothing() {
    for mut desk in [Desk::org(), Desk::personal()] {
        desk.chatsvc.set(|service| {
            service.lost_answers = 1;
            service.history_down = true;
        });
        let first = SendAttempt::first();
        desk.send(&hello(), &first)
            .expect_err("the answer got lost");
        desk.send(&hello(), &first.again()).expect_err("not known");
        assert_eq!(desk.chatsvc.messages().len(), 1);

        desk.chatsvc.set(|service| service.history_down = false);
        assert_eq!(desk.send(&hello(), &first.again()), sent("1700000000000"));
        assert_eq!(desk.chatsvc.messages().len(), 1);
    }
}
