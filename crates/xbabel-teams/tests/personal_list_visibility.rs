//! Personal Conversation list leaves out what the Teams web client hides (ADR-0033) — no browser, no tokens.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::AccountId;
use xbabel_teams::personal_chat::list_personal_conversations;

struct Canned {
    answers: Mutex<VecDeque<Value>>,
}

impl MessageTransport for &Canned {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        })
    }
}

async fn listed_ids(chats: Value) -> Vec<String> {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({ "chats": chats, "metadata": { "syncToken": "x" } })].into(),
        ),
    };
    list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("Personal list")
    .into_iter()
    .map(|chat| chat.id)
    .collect()
}

#[tokio::test]
async fn personal_list_leaves_out_a_chat_teams_marked_hidden() {
    let ids = listed_ids(json!([
        {
            "id": "19:hidden@unq.gbl.spaces",
            "chatType": "chat",
            "title": "Ada",
            "hidden": true,
            "lastMessage": { "content": "hi" }
        },
        {
            "id": "19:shown@unq.gbl.spaces",
            "chatType": "chat",
            "title": "Grace",
            "hidden": false,
            "lastMessage": { "content": "hi" }
        }
    ]))
    .await;

    assert_eq!(ids, ["19:shown@unq.gbl.spaces"]);
}

#[tokio::test]
async fn personal_list_leaves_out_a_meeting_chat_nobody_wrote_in() {
    let ids = listed_ids(json!([
        {
            "id": "19:meeting_empty@thread.v2",
            "chatType": "meeting",
            "title": "Daily",
            "isEmptyConversation": true
        },
        {
            "id": "19:meeting_talked@thread.v2",
            "chatType": "meeting",
            "title": "Sprint",
            "isEmptyConversation": false,
            "lastMessage": { "content": "hi" }
        }
    ]))
    .await;

    assert_eq!(ids, ["19:meeting_talked@thread.v2"]);
}
