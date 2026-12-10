//! Personal history order on the path the Hub calls when it opens a Conversation — no browser, no tokens.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};

#[derive(Clone)]
struct OneAnswer {
    answers: Arc<Mutex<VecDeque<Value>>>,
}

impl MessageTransport for OneAnswer {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        })
    }
}

fn text(id: &str, body: &str) -> Value {
    json!({
        "id": id,
        "content": body,
        "messagetype": "Text",
        "imdisplayname": "Jo Example"
    })
}

#[test]
fn personal_history_reads_oldest_first_from_the_newest_first_chatsvc_list() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = OneAnswer {
        answers: Arc::new(Mutex::new(
            vec![json!({
                "messages": [text("3", "hallo"), text("2", "h"), text("1", "hhh")],
                "_metadata": {}
            })]
            .into(),
        )),
    };
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(
                runtime.handle().clone(),
                Arc::new(PersonalChatsvcPageFetchTransport::new(transport)),
            );

    let lines = provider
        .latest_messages("19:joe_me@unq.gbl.spaces")
        .expect("Personal history on a fake transport");

    let bodies: Vec<&str> = lines.iter().map(|line| line.body.as_str()).collect();
    assert_eq!(bodies, ["hhh", "h", "hallo"]);
}
