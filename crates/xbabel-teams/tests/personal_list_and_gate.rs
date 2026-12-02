//! Personal Conversation list / history / send and the Personal gate — no browser, no tokens.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::messages::MessageTransport;
use chatsvc::Result as ChatResult;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use chatsvc::personal::PersonalOperation;
use xbabel_core::{
    AccountId, CallProvider, ChatProvider, ContextKind, ConversationKind, PresenceProvider,
    SessionHealth,
};
use xbabel_teams::personal_chat::{
    latest_personal_messages, list_personal_conversations, personal_not_researched,
    personal_surface_not_researched, send_personal_text, TeamsPersonalLibraryCall,
    TeamsPersonalLibraryChat, TeamsPersonalLibraryPresence,
};

struct Canned {
    answers: Mutex<VecDeque<Value>>,
    requests: Mutex<Vec<String>>,
}

impl MessageTransport for &Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.url.clone());
        Ok(ApiResponse {
            status: 200,
            body: self
                .answers
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_default(),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn lists_personal_conversation_summaries_from_csa_without_browser() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "isOneOnOne": true,
                    "title": "",
                    "lastMessage": {
                        "content": "Ship the hub",
                        "imdisplayname": "Ada Lovelace"
                    },
                    "members": [{
                        "mri": "8:live:ada",
                        "friendlyName": "Ada Lovelace"
                    }]
                }],
                "teams": [],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries =
        list_personal_conversations(&transport, &AccountId("teams-personal".into()))
            .await
            .expect("Personal list should succeed on a fake MessageTransport");

    assert_eq!(summaries.len(), 1);
    let row = &summaries[0];
    assert_eq!(row.id, "19:ada_me@unq.gbl.spaces");
    assert_eq!(row.account_id, AccountId("teams-personal".into()));
    assert_eq!(row.context, ContextKind::Personal);
    assert_eq!(row.kind, ConversationKind::Direct);
    assert_eq!(row.title, "Ada Lovelace");
    assert_eq!(row.latest_line, "Ship the hub");
    assert!(row.presence.is_none());

    let urls = transport.requests.lock().unwrap().clone();
    assert!(
        urls.iter().any(|url| url.starts_with("https://teams.live.com/api/csa/")),
        "list must page-fetch CSA on teams.live.com, got {urls:?}"
    );
}

#[tokio::test]
async fn loads_personal_history_from_teams_live_page_fetch() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "1001",
                    "content": "<p>Ship the hub</p>",
                    "messagetype": "RichText/Html",
                    "imdisplayname": "Ada Lovelace"
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_personal_messages(&transport, "19:ada_me@unq.gbl.spaces")
        .await
        .expect("Personal history should succeed on a fake MessageTransport");

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].id, "1001");
    assert_eq!(lines[0].body, "<p>Ship the hub</p>");

    let urls = transport.requests.lock().unwrap().clone();
    assert!(
        urls.iter().any(|url| {
            url.starts_with(
                "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/",
            ) && url.contains("/messages")
        }),
        "history must page-fetch chatsvc messages on teams.live.com, got {urls:?}"
    );
}

#[tokio::test]
async fn sends_personal_text_via_teams_live_page_fetch() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "OriginalArrivalTime": "2002"
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let message_id = send_personal_text(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "Ship the hub",
        "Joe",
    )
    .await
    .expect("Personal send should succeed on a fake MessageTransport");

    assert_eq!(message_id, "2002");
    let urls = transport.requests.lock().unwrap().clone();
    assert!(
        urls.iter().any(|url| {
            url.starts_with(
                "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/",
            ) && url.ends_with("/messages")
        }),
        "send must page-fetch POST chatsvc messages on teams.live.com, got {urls:?}"
    );
}

#[tokio::test]
async fn personal_library_chat_provider_lists_cached_summaries() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "48:notes",
                    "isOneOnOne": true,
                    "title": "Notes",
                    "lastMessage": { "content": "todo" }
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let provider = TeamsPersonalLibraryChat::fetch_with_transport(
        &transport,
        AccountId("teams-personal".into()),
    )
    .await
    .expect("fetch Personal library chat");

    assert_eq!(provider.account_id(), &AccountId("teams-personal".into()));
    assert_eq!(provider.session_health(), SessionHealth::Connected);
    let listed = provider.list_conversations().expect("ChatProvider list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].title, "Notes");
    assert_eq!(listed[0].context, ContextKind::Personal);
}

#[test]
fn personal_presence_fails_with_visible_gate_error() {
    let presence = TeamsPersonalLibraryPresence::new(AccountId("teams-personal".into()));
    let err = presence
        .current_presence()
        .expect_err("Personal Presence must fail openly");
    assert!(
        err.message.contains("presence") && err.message.contains("not researched"),
        "unexpected Presence gate: {}",
        err.message
    );
}

#[test]
fn personal_channel_list_fails_with_visible_gate_error() {
    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let channel_err = chat
        .list_channels()
        .expect_err("Personal Channel list must fail openly");
    assert!(
        channel_err.message.contains("not researched"),
        "unexpected Channel gate: {}",
        channel_err.message
    );
}

#[test]
fn personal_call_fails_with_visible_gate_error() {
    let mut call = TeamsPersonalLibraryCall::new(AccountId("teams-personal".into()));
    let call_err = call
        .place_call("19:ada_me@unq.gbl.spaces")
        .expect_err("Personal Call must fail openly");
    assert!(
        call_err.message.contains("not researched"),
        "unexpected Call gate: {}",
        call_err.message
    );
}

#[test]
fn unresearched_personal_operations_fail_without_inventing_a_route() {
    for operation in [
        PersonalOperation::Presence,
        PersonalOperation::React,
        PersonalOperation::EditMessage,
        PersonalOperation::DeleteMessage,
        PersonalOperation::Typing,
        PersonalOperation::ReadReceipts,
        PersonalOperation::UploadDocument,
        PersonalOperation::UploadChatMedia,
        PersonalOperation::CallSignalling,
    ] {
        let err = personal_not_researched(operation);
        assert!(
            err.message.contains("not researched") && err.message.contains(operation.as_str()),
            "gate must name the blocked op, got {} for {:?}",
            err.message,
            operation
        );
    }
    for surface in ["channel", "card", "gif", "scheduled_message"] {
        let err = personal_surface_not_researched(surface);
        assert!(
            err.message.contains("not researched") && err.message.contains(surface),
            "gate must name the blocked surface, got {} for {surface}",
            err.message
        );
    }
}
