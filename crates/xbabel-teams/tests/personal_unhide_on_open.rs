//! Opening a Personal **Conversation** that Teams keeps hidden unhides it in Teams
//! (conversation-list-web-parity ticket 08): the Org «show again» request, `unpinnedTime` and
//! `historyHiddenTime` set to null, on the consumer chat path. No browser, no tokens.

use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

const ME: &str = "8:live:joe";
const ADA_CHAT: &str = "19:ada_joe@unq.gbl.spaces";
const BOB_CHAT: &str = "19:bob_joe@unq.gbl.spaces";
const ADA_PROPERTIES: &str = "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/19%3Aada_joe%40unq.gbl.spaces/properties?name=";

/// Fake Personal page: Ada's 1:1 is hidden in Teams with an unread message, Bob's is not
/// hidden. Every PUT is answered 200.
#[derive(Clone)]
struct HiddenPage {
    requests: Arc<Mutex<Vec<Request>>>,
}

impl HiddenPage {
    fn new() -> Self {
        Self {
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// The show-again PUTs: `unpinnedTime` and `historyHiddenTime`, any **Conversation**.
    fn show_puts(&self) -> Vec<Request> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| {
                request.method == Method::Put
                    && (request.url.ends_with("name=unpinnedTime")
                        || request.url.ends_with("name=historyHiddenTime"))
            })
            .cloned()
            .collect()
    }
}

fn direct_row(id: &str, peer: &str, name: &str, hidden: bool) -> Value {
    json!({
        "id": id,
        "isOneOnOne": true,
        "title": "",
        "hidden": hidden,
        "isRead": !hidden,
        "unreadCount": u32::from(hidden),
        "isLastMessageFromMe": false,
        "lastMessage": {"content": "hi", "from": peer, "imdisplayname": name},
        "members": [{"mri": peer, "friendlyName": name}, {"mri": ME, "friendlyName": "Joe"}]
    })
}

impl MessageTransport for HiddenPage {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let body = if request.method == Method::Put {
            Value::Null
        } else if request.url.contains("/api/csa/") {
            json!({
                "chats": [
                    direct_row(ADA_CHAT, "8:live:ada", "Ada", true),
                    direct_row(BOB_CHAT, "8:live:bob", "Bob", false)
                ],
                "teams": [],
                "metadata": {"syncToken": "x"}
            })
        } else {
            json!({"messages": [
                {"id": "1765360000200", "content": "hi", "messagetype": "Text", "imdisplayname": "Ada"}
            ]})
        };
        self.requests.lock().unwrap().push(request);
        Ok(ApiResponse {
            status: 200,
            body,
            retry_after: None,
        })
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

/// A live Personal chat on `page` that has listed its **Conversation**s once.
fn listed_personal_chat(
    runtime: &tokio::runtime::Runtime,
    page: &HiddenPage,
) -> TeamsPersonalLibraryChat {
    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
        .with_my_user_id("joe")
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
        );
    let listed = chat.list_conversations().expect("Personal listing");
    assert!(
        listed.iter().any(|row| row.id == ADA_CHAT),
        "the hidden 1:1 with an unread message is listed"
    );
    chat
}

/// Opens `conversation_id` as the **Hub** does: its history, then the read horizon.
fn open(chat: &mut TeamsPersonalLibraryChat, conversation_id: &str) {
    chat.open_stream(conversation_id).expect("Personal history");
    chat.mark_read(conversation_id).expect("Personal mark read");
}

#[test]
fn opening_a_hidden_personal_conversation_sends_the_show_request_on_the_consumer_path() {
    let runtime = runtime();
    let page = HiddenPage::new();
    let mut chat = listed_personal_chat(&runtime, &page);

    open(&mut chat, ADA_CHAT);

    let puts = page.show_puts();
    let sent: Vec<(String, Value)> = puts
        .iter()
        .map(|put| (put.url.clone(), put.body.clone().unwrap_or(Value::Null)))
        .collect();
    assert_eq!(
        sent,
        vec![
            (
                format!("{ADA_PROPERTIES}unpinnedTime"),
                json!({"unpinnedTime": null})
            ),
            (
                format!("{ADA_PROPERTIES}historyHiddenTime"),
                json!({"historyHiddenTime": null})
            ),
        ]
    );
    assert!(
        puts.iter().all(|put| put.headers.is_empty()),
        "no token or cookie leaves Rust"
    );
}

#[test]
fn opening_a_personal_conversation_teams_does_not_hide_sends_no_show_request() {
    let runtime = runtime();
    let page = HiddenPage::new();
    let mut chat = listed_personal_chat(&runtime, &page);

    open(&mut chat, BOB_CHAT);

    assert_eq!(
        page.show_puts()
            .iter()
            .map(|put| put.url.clone())
            .collect::<Vec<_>>(),
        Vec::<String>::new()
    );
}

#[test]
fn opening_a_hidden_personal_conversation_again_sends_the_show_request_only_once() {
    let runtime = runtime();
    let page = HiddenPage::new();
    let mut chat = listed_personal_chat(&runtime, &page);

    open(&mut chat, ADA_CHAT);
    open(&mut chat, ADA_CHAT);

    assert_eq!(
        page.show_puts().len(),
        2,
        "one unpinnedTime and one historyHiddenTime PUT"
    );
}
