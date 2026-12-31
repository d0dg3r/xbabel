//! Edit, delete and react on a Personal **Conversation**: each goes to teams.live.com through the
//! chat action pair, and an edit keeps what the message carries besides its text.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::{AccountId, ChatAction, ChatActionOutcome, ChatProvider, ProviderError};
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

const CHAT: &str = "19:mia_me@unq.gbl.spaces";
const MESSAGE: &str = "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/19%3Amia_me%40unq.gbl.spaces/messages/9";

#[derive(Clone, Default)]
struct Page {
    /// What a GET of the message answers.
    message: Value,
    refused: Arc<Mutex<VecDeque<u16>>>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl MessageTransport for Page {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let read = request.method == Method::Get;
        self.requests.lock().unwrap().push(request);
        let refused = self.refused.lock().unwrap().pop_front();
        Ok(ApiResponse {
            status: refused.unwrap_or(200),
            body: if read {
                self.message.clone()
            } else {
                Value::Null
            },
            retry_after: None,
        })
    }
}

/// Runs `action` as the **Hub** does. Returns its result and the writes that reached the page.
fn run(
    page: &Page,
    action: ChatAction,
) -> (Result<ChatActionOutcome, ProviderError>, Vec<Request>) {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    let mut chat =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
            );
    chat.begin_chat_action(action).expect("a ticket");
    let deadline = Instant::now() + Duration::from_secs(10);
    let result = loop {
        if let Some(finished) = chat.take_finished_chat_actions().pop() {
            break finished.result;
        }
        assert!(Instant::now() < deadline, "the action never finished");
        std::thread::sleep(Duration::from_millis(5));
    };
    let requests = page.requests.lock().unwrap().clone();
    let writes = requests
        .into_iter()
        .filter(|request| request.method != Method::Get);
    (result, writes.collect())
}

fn ids() -> (String, String) {
    (CHAT.into(), "9".into())
}

#[test]
fn an_edit_is_written_and_keeps_the_importance_of_the_message() {
    let page = Page {
        message: json!({
            "id": "9", "messagetype": "RichText/Html", "content": "<p>bis spaeter</p>",
            "properties": { "importance": "high" },
        }),
        ..Page::default()
    };
    let (conversation_id, message_id) = ids();
    let (result, writes) = run(
        &page,
        ChatAction::EditMessage {
            conversation_id,
            message_id,
            text: "bis später".into(),
        },
    );

    assert_eq!(result, Ok(ChatActionOutcome::Done));
    assert_eq!(writes.len(), 1);
    assert_eq!(
        (writes[0].method, writes[0].url.as_str()),
        (Method::Put, MESSAGE)
    );
    let body = writes[0].body.as_ref().expect("a body");
    assert_eq!(body["content"], "bis später");
    assert_eq!(body["properties"]["importance"], "high");
}

#[test]
fn a_message_that_cannot_be_read_is_not_overwritten() {
    let page = Page {
        message: json!({ "errorCode": 500 }),
        ..Page::default()
    };
    let (conversation_id, message_id) = ids();
    let (result, writes) = run(
        &page,
        ChatAction::EditMessage {
            conversation_id,
            message_id,
            text: "neu".into(),
        },
    );
    assert!(result.is_err());
    assert!(writes.is_empty(), "{writes:?}");
}

#[test]
fn a_delete_and_its_undo_reach_the_page() {
    let (conversation_id, message_id) = ids();
    let (result, writes) = run(
        &Page::default(),
        ChatAction::DeleteMessage {
            conversation_id,
            message_id,
        },
    );
    assert_eq!(result, Ok(ChatActionOutcome::Done));
    assert_eq!(writes[0].method, Method::Delete);
    assert!(writes[0].url.starts_with(MESSAGE), "{}", writes[0].url);

    let (conversation_id, message_id) = ids();
    let (result, writes) = run(
        &Page::default(),
        ChatAction::UndoDeleteMessage {
            conversation_id,
            message_id,
        },
    );
    assert_eq!(result, Ok(ChatActionOutcome::Done));
    assert!(
        writes[0].url.contains("/properties?name=deletetime"),
        "{}",
        writes[0].url
    );
}

#[test]
fn a_reaction_goes_under_the_name_teams_shows_and_comes_off_again() {
    let (conversation_id, message_id) = ids();
    let (result, writes) = run(
        &Page::default(),
        ChatAction::AddReaction {
            conversation_id,
            message_id,
            reaction: "\u{1F525}".into(),
        },
    );
    assert_eq!(result, Ok(ChatActionOutcome::Done));
    assert_eq!(writes[0].method, Method::Put);
    assert_eq!(writes[0].body.as_ref().unwrap()["emotions"]["key"], "fire");

    let (conversation_id, message_id) = ids();
    let (result, writes) = run(
        &Page::default(),
        ChatAction::RemoveReaction {
            conversation_id,
            message_id,
            reaction: "\u{1F525}".into(),
        },
    );
    assert_eq!(result, Ok(ChatActionOutcome::Done));
    assert!(
        writes.iter().all(|write| write.method == Method::Delete),
        "{writes:?}"
    );
}

#[test]
fn a_refused_delete_is_reported() {
    let page = Page {
        refused: Arc::new(Mutex::new([403].into())),
        ..Page::default()
    };
    let (conversation_id, message_id) = ids();
    let (result, _) = run(
        &page,
        ChatAction::DeleteMessage {
            conversation_id,
            message_id,
        },
    );
    assert!(result.is_err());
}

#[test]
fn without_the_live_page_nothing_starts() {
    let mut chat =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let (conversation_id, message_id) = ids();
    let action = ChatAction::DeleteMessage {
        conversation_id,
        message_id,
    };
    assert_eq!(chat.begin_chat_action(action), None);
    assert!(chat.edit_message(CHAT, "9", "neu").is_err());
}
