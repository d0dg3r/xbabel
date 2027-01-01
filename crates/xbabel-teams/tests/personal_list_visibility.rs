//! Personal Conversation list matches the Teams web client's «Chats» list (ADR-0033): it keeps
//! `hidden: true` rows and leaves out empty meeting chats — no browser, no tokens.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ConversationKind};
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

/// A 1:1 the New chat box created: Teams does not flag it `isOneOnOne`, and its last message is
/// «members added», so only another row tells which member is the signed-in **Account**.
#[tokio::test]
async fn personal_list_shows_an_untitled_chat_of_two_as_direct() {
    let row = |id: &str, title: Value, members: &[&str]| {
        let members: Vec<Value> = members.iter().map(|mri| json!({ "mri": mri })).collect();
        json!({
            "id": id, "chatType": "chat", "threadType": "chat", "isOneOnOne": false,
            "title": title, "members": members, "isLastMessageFromMe": false,
            "lastMessage": { "from": id, "content": "" },
        })
    };
    let pair = ["8:live:me", "8:orgid:ada"];
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({ "chats": [
                row("19:made@thread.v2", Value::Null, &pair),
                row("19:named@thread.v2", json!("Projekt"), &pair),
                row("19:three@thread.v2", Value::Null, &["8:live:me", "8:orgid:ada", "8:live:bob"]),
                {
                    "id": "19:uni01_bob@thread.v2", "isOneOnOne": true, "title": "Bob",
                    "isLastMessageFromMe": true, "lastMessage": { "from": "8:live:me" },
                    "members": [{ "mri": "8:live:me" }, { "mri": "8:live:bob" }],
                },
            ] })]
            .into(),
        ),
    };
    let listed = list_personal_conversations(&transport, &AccountId("teams-personal".into()), "me")
        .await
        .expect("Personal list");

    assert_eq!(listed[0].kind, ConversationKind::Direct);
    assert_eq!(listed[0].direct_participant_id.as_deref(), Some("ada"));
    assert_eq!(listed[1].kind, ConversationKind::Group);
    assert_eq!(listed[2].kind, ConversationKind::Group);
}
