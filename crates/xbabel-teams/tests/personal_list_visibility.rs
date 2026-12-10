//! Personal Conversation list matches the Teams web client's «Chats» list (ADR-0033): it keeps
//! `hidden: true` rows and leaves out empty meeting chats — no browser, no tokens.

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
async fn personal_list_keeps_a_chat_teams_marked_hidden() {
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

    assert_eq!(ids, ["19:hidden@unq.gbl.spaces", "19:shown@unq.gbl.spaces"]);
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

/// Live CSA shape of 2026-12-10 ~18:15: a freshly loaded Teams web page lists both `hidden: true`
/// 1:1s under «Chats», the read one and the quarantined one (conversation-list-web-parity 08).
#[tokio::test]
async fn personal_list_keeps_read_hidden_directs_as_the_teams_web_client_does() {
    let ids = listed_ids(json!([
        {
            "id": "19:uni01_readhidden@thread.v2",
            "chatType": "chat",
            "chatSubType": 0,
            "threadType": "chat",
            "isOneOnOne": true,
            "hidden": true,
            "isEmptyConversation": false,
            "relationshipState": { "inQuarantine": false },
            "isRead": true,
            "isLastMessageFromMe": false,
            "members": [{ "mri": "8:live:me" }, { "mri": "8:live:joe" }],
            "lastMessage": {
                "content": "xbdiag1",
                "from": "8:live:joe",
                "composeTime": "2026-12-09T23:34:51.723Z"
            }
        },
        {
            "id": "19:uni01_quarantined@thread.v2",
            "chatType": "chat",
            "chatSubType": 0,
            "threadType": "chat",
            "isOneOnOne": true,
            "hidden": true,
            "isEmptyConversation": false,
            "relationshipState": { "inQuarantine": true },
            "isRead": true,
            "isLastMessageFromMe": true,
            "members": [{ "mri": "8:live:me" }, { "mri": "8:live:other" }],
            "lastMessage": {
                "content": "hi",
                "from": "8:live:me",
                "composeTime": "2026-12-05T10:00:00.000Z"
            }
        }
    ]))
    .await;

    assert_eq!(
        ids,
        [
            "19:uni01_readhidden@thread.v2",
            "19:uni01_quarantined@thread.v2"
        ]
    );
}
