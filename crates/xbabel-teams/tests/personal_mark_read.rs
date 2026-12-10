//! Opening a Personal **Conversation** marks it read: the consumer chat service gets the
//! `consumptionhorizon` property through the Personal page fetch. No browser, no tokens.

use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

const ADA_CHAT: &str = "19:ada_joe@unq.gbl.spaces";
const HORIZON_URL: &str = "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/19%3Aada_joe%40unq.gbl.spaces/properties?name=consumptionhorizon";
const OLDER_ARRIVAL: &str = "1765360000100";
const NEWEST_ARRIVAL: &str = "1765360000200";

/// Fake Personal page: a two-message history, and a read-horizon PUT answered with `put_status`.
#[derive(Clone)]
struct ReadPage {
    put_status: u16,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl ReadPage {
    fn answering_put(put_status: u16) -> Self {
        Self {
            put_status,
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn puts(&self) -> Vec<Request> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.method == Method::Put)
            .cloned()
            .collect()
    }
}

fn text(id: &str, body: &str) -> Value {
    json!({"id": id, "content": body, "messagetype": "Text", "imdisplayname": "Ada"})
}

impl MessageTransport for ReadPage {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let (status, body) = if request.method == Method::Put {
            (self.put_status, Value::Null)
        } else {
            (
                200,
                json!({"messages": [text(NEWEST_ARRIVAL, "two"), text(OLDER_ARRIVAL, "one")]}),
            )
        };
        self.requests.lock().unwrap().push(request);
        Ok(ApiResponse {
            status,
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

fn personal_chat(runtime: &tokio::runtime::Runtime, page: &ReadPage) -> TeamsPersonalLibraryChat {
    TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
        )
}

#[test]
fn mark_read_puts_the_consumption_horizon_of_the_newest_arrival_on_the_consumer_path() {
    let runtime = runtime();
    let page = ReadPage::answering_put(200);
    let mut chat = personal_chat(&runtime, &page);
    chat.open_stream(ADA_CHAT).expect("Personal history");

    chat.mark_read(ADA_CHAT).expect("Personal mark read");

    let puts = page.puts();
    assert_eq!(puts.len(), 1);
    assert_eq!(puts[0].url, HORIZON_URL);
    let horizon = puts[0].body.as_ref().expect("PUT body")["consumptionhorizon"]
        .as_str()
        .expect("consumptionhorizon string")
        .to_owned();
    let parts: Vec<&str> = horizon.split(';').collect();
    assert_eq!(parts.len(), 3, "arrival;now;0, got {horizon}");
    assert_eq!(parts[0], NEWEST_ARRIVAL);
    assert!(
        parts[1].parse::<i64>().expect("now ms") >= NEWEST_ARRIVAL.parse::<i64>().unwrap(),
        "the second field is the time of the read"
    );
    assert_eq!(parts[2], "0");
    assert!(puts[0].headers.is_empty(), "no token or cookie leaves Rust");
}

#[test]
fn a_refused_read_horizon_put_returns_the_provider_error() {
    let runtime = runtime();
    let page = ReadPage::answering_put(403);
    let mut chat = personal_chat(&runtime, &page);
    chat.open_stream(ADA_CHAT).expect("Personal history");

    let err = chat
        .mark_read(ADA_CHAT)
        .expect_err("a refused PUT is an error");

    assert!(!err.is_gated(), "a refused PUT is not a gate: {err:?}");
    assert!(
        err.message.contains("403"),
        "names the answer: {}",
        err.message
    );
}
