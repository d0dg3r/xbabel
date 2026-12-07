//! Direct **Participant** email for a Teams consumer (`8:live:.cid.`) — no browser, no tokens.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;
use xbabel_teams::personal_chat::list_personal_conversations;

struct Script {
    answers: Mutex<VecDeque<Value>>,
}

impl MessageTransport for &Script {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self
                .answers
                .lock()
                .expect("answers")
                .pop_front()
                .unwrap_or(Value::Null),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn personal_named_direct_reads_consumer_email_from_emails_info() {
    let transport = Script {
        answers: Mutex::new(
            vec![
                json!({
                    "chats": [{
                        "id": "19:uni01_joe@thread.v2",
                        "isOneOnOne": true,
                        "title": "Jo Example",
                        "members": [
                            { "mri": "8:live:me", "friendlyName": "Me" },
                            { "mri": "8:live:.cid.joe", "friendlyName": "Jo Example" }
                        ]
                    }],
                    "metadata": { "syncToken": "x" }
                }),
                json!({
                    "value": [{
                        "mri": "8:live:.cid.joe",
                        "objectId": "joe-object",
                        "displayName": "Jo Example",
                        "userPrincipalName": "live.cid",
                        "emailsInfo": [{"address": "joe@example.net", "isPrimary": true}],
                        "type": "TflConsumer"
                    }]
                }),
            ]
            .into(),
        ),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "8:live:me",
    )
    .await
    .expect("Personal list");

    assert_eq!(summaries[0].title, "Jo Example");
    assert_eq!(
        summaries[0].direct_participant_email.as_deref(),
        Some("joe@example.net")
    );
}

#[derive(Clone)]
struct SharedScript(Arc<Script>);

impl MessageTransport for SharedScript {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self
                .0
                .answers
                .lock()
                .expect("answers")
                .pop_front()
                .unwrap_or(Value::Null),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn org_named_consumer_direct_keeps_email_when_profile_has_object_id() {
    let transport = SharedScript(Arc::new(Script {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:uni01_jm@thread.v2",
                        "threadProperties": {
                            "productThreadType": "OneToOneChat",
                            "topic": "Jo Example"
                        },
                        "properties": { "alerts": "0" },
                        "lastMessage": { "content": "lll", "imdisplayname": "Jo Example" },
                        "members": [{ "id": "8:live:.cid.jm" }]
                    }],
                    "_metadata": {}
                }),
                json!({
                    "resolvedUsers": [{
                        "mri": "8:live:.cid.jm",
                        "objectId": "jm-object",
                        "displayName": "Jo Example",
                        "userPrincipalName": "live.cid",
                        "emailsInfo": [{"address": "jm@partner.example.com", "isPrimary": true}],
                        "type": "TflConsumer"
                    }],
                    "unresolvedMris": []
                }),
            ]
            .into(),
        ),
    }));

    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("first Org page");

    let listed = provider.list_conversations().expect("page 1");
    assert_eq!(listed[0].title, "Jo Example");
    assert_eq!(
        listed[0].direct_participant_email.as_deref(),
        Some("jm@partner.example.com")
    );
}
