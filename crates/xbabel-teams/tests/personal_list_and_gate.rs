//! Personal Conversation list / history / send and the Personal gate — no browser, no tokens.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use chatsvc::personal::PersonalOperation;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{
    AccountId, CallProvider, CallStartMedia, ChatProvider, ContextKind, ConversationKind,
    MessagePart, PresenceProvider, PresenceStatus, SessionHealth,
};
use xbabel_teams::personal_chat::{
    PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryCall, TeamsPersonalLibraryChat,
    TeamsPersonalLibraryPresence, latest_personal_messages, list_personal_conversations,
    personal_not_researched, personal_surface_not_researched, send_personal_text,
    start_personal_realtime,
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
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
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

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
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
        urls.iter()
            .any(|url| url.starts_with("https://teams.live.com/api/csa/")),
        "list must page-fetch CSA on teams.live.com, got {urls:?}"
    );
}

#[tokio::test]
async fn personal_list_keeps_a_meeting_chat() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:meet@thread.v2",
                    "chatType": "meeting",
                    "title": "Sprint",
                    "lastMessage": { "content": "" }
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("Personal list");

    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].kind, ConversationKind::MeetingChat);
    assert_eq!(summaries[0].title, "Sprint");
}

#[tokio::test]
async fn personal_direct_uses_the_other_csa_member_email() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "isOneOnOne": true,
                    "title": "",
                    "isLastMessageFromMe": true,
                    "lastMessage": {
                        "content": "Ship the hub",
                        "imdisplayname": "Joe Example",
                        "from": "8:live:me"
                    },
                    "members": [
                        {
                            "mri": "8:live:me",
                            "friendlyName": "Joe Example",
                            "email": "joe@example.com"
                        },
                        {
                            "mri": "8:live:ada",
                            "friendlyName": "Ada Lovelace",
                            "email": "ada@example.com"
                        }
                    ]
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("Personal list should succeed on a fake MessageTransport");

    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].kind, ConversationKind::Direct);
    assert_eq!(
        summaries[0].direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
}

#[tokio::test]
async fn personal_direct_skips_the_signed_in_member_without_is_last_message_from_me() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "isOneOnOne": true,
                    "title": "",
                    "lastMessage": {
                        "content": "Ship the hub",
                        "imdisplayname": "Joe Example",
                        "from": "8:live:signed-in-guid"
                    },
                    "members": [
                        {
                            "mri": "8:live:signed-in-guid",
                            "friendlyName": "Joe Example",
                            "email": "joe@example.com"
                        },
                        {
                            "mri": "8:live:ada",
                            "friendlyName": "Ada Lovelace",
                            "email": "ada@example.com"
                        }
                    ]
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "signed-in-guid",
    )
    .await
    .expect("Personal list should succeed on a fake MessageTransport");

    assert_eq!(
        summaries[0].direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
}

#[tokio::test]
async fn personal_direct_uses_the_member_user_principal_name() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "isOneOnOne": true,
                    "title": "Ada Lovelace",
                    "isLastMessageFromMe": true,
                    "lastMessage": {
                        "content": "Ship the hub",
                        "imdisplayname": "Joe Example",
                        "from": "8:live:me"
                    },
                    "members": [
                        {
                            "mri": "8:live:me",
                            "friendlyName": "Joe Example",
                            "email": "joe@example.com"
                        },
                        {
                            "mri": "8:live:ada",
                            "friendlyName": "Ada Lovelace",
                            "userPrincipalName": "ada@example.com"
                        }
                    ]
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("Personal list should succeed on a fake MessageTransport");

    assert_eq!(summaries.len(), 1);
    assert_eq!(
        summaries[0].direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
}

#[tokio::test]
async fn personal_list_keeps_one_csa_snapshot_without_a_next_page() {
    let transport = Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "chats": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "isOneOnOne": true,
                        "title": "Ada Lovelace",
                        "members": [{
                            "mri": "8:live:ada",
                            "friendlyName": "Ada Lovelace",
                            "email": "ada@example.com"
                        }]
                    }],
                    "metadata": {
                        "syncToken": "page-1",
                        "forwardSyncToken": "page-2",
                        "hasMoreChats": true
                    }
                }),
                json!({
                    "chats": [{
                        "id": "19:older_me@unq.gbl.spaces",
                        "isOneOnOne": true,
                        "title": "Older",
                        "members": [{
                            "mri": "8:live:older",
                            "friendlyName": "Older",
                            "email": "older@example.com"
                        }]
                    }],
                    "metadata": { "syncToken": "page-2", "hasMoreChats": false }
                }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("Personal list should succeed on a fake MessageTransport");

    assert_eq!(
        summaries
            .iter()
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>(),
        vec!["19:ada_me@unq.gbl.spaces"]
    );
    let urls = transport.requests.lock().unwrap().clone();
    assert_eq!(urls.len(), 1);
    assert!(
        urls[0].starts_with("https://teams.live.com/api/csa/"),
        "the single fetch must be the CSA snapshot, got {urls:?}"
    );
    assert!(
        !urls[0].contains("page-2"),
        "Personal must not follow a next page, got {urls:?}"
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
    assert_eq!(lines[0].body, "Ship the hub");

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
async fn fenced_body_on_personal_conversation_arrives_as_code_block() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "9102",
                    "content": "Look\n```rust\nfn main() {}\n```\nnow",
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
        .expect("Personal history");

    assert_eq!(lines[0].body, "Look\nnow");
    assert_eq!(
        lines[0].parts,
        vec![MessagePart::CodeBlock {
            source: "fn main() {}".into(),
            language: Some("rust".into()),
        }]
    );
}

#[tokio::test]
async fn pre_body_on_personal_conversation_arrives_as_code_block() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "9103",
                    "content": "See <pre class=\"language-rust\">fn main() {}</pre> this",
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
        .expect("Personal history");

    assert_eq!(lines[0].body, "See  this");
    assert_eq!(
        lines[0].parts,
        vec![MessagePart::CodeBlock {
            source: "fn main() {}".into(),
            language: Some("rust".into()),
        }]
    );
}

fn message_with_code_and_other_parts() -> Value {
    json!({
        "messages": [{
            "id": "9200",
            "content": "plan\n```rust\nlet x = 1;\n```\n<img src=\"https://media0.giphy.com/media/a/giphy.gif\" width=\"200\" height=\"100\" alt=\"Wave\" itemtype=\"http://schema.skype.com/Giphy\">",
            "messagetype": "RichText/Html",
            "properties": {
                "files": [{
                    "fileName": "plan.pdf",
                    "itemid": "file-1",
                    "objectUrl": "https://contoso.sharepoint.com/plan.pdf",
                    "fileInfo": {
                        "fileUrl": "https://contoso.sharepoint.com/plan.pdf"
                    }
                }],
                "cards": [{
                    "cardClientId": "card-1",
                    "contentType": "application/vnd.microsoft.card.adaptive",
                    "content": {"type":"AdaptiveCard","version":"1.4","body":[{"type":"TextBlock","text":"Approve?"}]}
                }],
                "emotions": [{
                    "key": "heart",
                    "users": [{
                        "mri": "8:orgid:ada",
                        "time": 1700000000000_i64
                    }]
                }]
            }
        }],
        "_metadata": {}
    })
}

#[tokio::test]
async fn personal_line_keeps_file_card_reaction_and_gif_beside_a_code_block() {
    let transport = Canned {
        answers: Mutex::new(vec![message_with_code_and_other_parts()].into()),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_personal_messages(&transport, "19:ada_me@unq.gbl.spaces")
        .await
        .expect("Personal history");

    assert_eq!(lines[0].body.lines().next(), Some("plan"));
    assert!(
        matches!(
            lines[0].parts.as_slice(),
            [
                MessagePart::File { name, .. },
                MessagePart::AdaptiveCard { card_id, .. },
                MessagePart::Reaction { key, .. },
                MessagePart::Gif { title, .. },
                MessagePart::CodeBlock { source, language },
            ] if name == "plan.pdf"
                && card_id == "card-1"
                && key == "heart"
                && title == "Wave"
                && source == "let x = 1;"
                && language.as_deref() == Some("rust")
        ),
        "parts were {:?}",
        lines[0].parts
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
        "account-mri",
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
fn personal_account_presence_returns_the_mapped_status() {
    let presence = TeamsPersonalLibraryPresence::connected(
        AccountId("teams-personal".into()),
        PresenceStatus::Away,
    );
    assert_eq!(
        presence.current_presence().expect("mapped"),
        PresenceStatus::Away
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

#[derive(Clone)]
struct SharedCanned {
    answers: Arc<Mutex<VecDeque<(u16, Value)>>>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl SharedCanned {
    fn ok(bodies: Vec<Value>) -> Self {
        Self {
            answers: Arc::new(Mutex::new(
                bodies.into_iter().map(|body| (200, body)).collect(),
            )),
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MessageTransport for SharedCanned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request);
        let (status, body) = self
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or((200, Value::Null));
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

#[test]
fn personal_library_chat_searches_directory_live_on_teams_live() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "mia@example.test": {
            "status": "Success",
            "userProfiles": [{
                "mri": "8:live:mia-id",
                "displayName": "Mia Keller",
                "email": "mia@example.test",
                "type": "SkypeConsumer"
            }]
        }
    })]);
    let requests = Arc::clone(&transport.requests);
    let live = PersonalChatsvcPageFetchTransport::new(transport);
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(live));

    let hits = provider
        .search_directory_people("mia@example.test")
        .expect("connected Personal provider must search live on teams.live.com");

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "mia-id");
    assert_eq!(hits[0].display_name, "Mia Keller");
    assert_eq!(hits[0].email.as_deref(), Some("mia@example.test"));
    let urls = requests.lock().unwrap();
    assert!(
        urls.iter()
            .any(|req| req.url == "https://teams.live.com/api/mt/beta/users/searchUsers"),
        "expected teams.live.com searchUsers request, got {urls:?}"
    );
}

#[test]
fn personal_live_edit_stays_the_visible_gate() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(Vec::new());
    let requests = Arc::clone(&transport.requests);
    let live = PersonalChatsvcPageFetchTransport::new(transport);
    let mut provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(live));

    let error = provider
        .edit_message("19:ada_me@unq.gbl.spaces", "9", "changed")
        .expect_err("unresearched edit stays gated");

    assert!(
        error.message.contains("not researched"),
        "live Personal edit must stay the visible gate, got {}",
        error.message
    );
    assert!(
        requests.lock().unwrap().is_empty(),
        "a gated edit must not post"
    );
}

#[test]
fn personal_library_chat_lists_conversations_live_on_teams_live() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "chats": [{
            "id": "19:mia_me@unq.gbl.spaces",
            "isOneOnOne": true,
            "title": "",
            "lastMessage": {
                "content": "Hoi!",
                "imdisplayname": "Mia Keller"
            },
            "members": [{
                "mri": "8:live:mia-id",
                "friendlyName": "Mia Keller"
            }]
        }],
        "metadata": { "syncToken": "tok-1" }
    })]);
    let requests = Arc::clone(&transport.requests);
    let live = PersonalChatsvcPageFetchTransport::new(transport);
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(live));

    let conversations = provider
        .list_conversations()
        .expect("connected Personal provider must list live on teams.live.com");

    assert_eq!(conversations.len(), 1);
    assert_eq!(conversations[0].id, "19:mia_me@unq.gbl.spaces");
    assert_eq!(conversations[0].title, "Mia Keller");
    assert_eq!(conversations[0].latest_line, "Hoi!");
    assert_eq!(conversations[0].context, ContextKind::Personal);
    let urls = requests.lock().unwrap();
    assert!(
        urls.iter()
            .any(|req| req.url.starts_with("https://teams.live.com/api/csa/")),
        "expected teams.live.com CSA updates request, got {urls:?}"
    );
}

#[tokio::test]
async fn personal_list_preview_drops_html_tags_from_the_latest_line() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:mia_me@unq.gbl.spaces",
                    "isOneOnOne": true,
                    "title": "Mia Keller",
                    "lastMessage": { "content": "<p>``python sdsdsd``</p>" }
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("list");

    assert_eq!(summaries[0].latest_line, "``python sdsdsd``");
    assert!(!summaries[0].latest_line.contains('<'));
}

#[tokio::test]
async fn personal_list_uses_the_short_title_when_the_topic_is_empty() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:mia_me@unq.gbl.spaces",
                    "isOneOnOne": true,
                    "title": "",
                    "chatTitle": { "shortTitle": "Mia Keller" },
                    "lastMessage": { "content": "Hoi" }
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries = list_personal_conversations(
        &transport,
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("list");

    assert_eq!(summaries[0].title, "Mia Keller");
}

#[tokio::test]
async fn personal_direct_title_skips_me_when_i_sent_last() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "isOneOnOne": true,
                    "title": "",
                    "isLastMessageFromMe": true,
                    "members": [
                        {"mri": "8:live:me", "friendlyName": "Jo Example"},
                        {"mri": "8:live:ada", "friendlyName": "Ada Lovelace"}
                    ],
                    "lastMessage": { "content": "hi", "imdisplayname": "Jo Example" }
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries =
        list_personal_conversations(&transport, &AccountId("teams-personal".into()), "8:live:me")
            .await
            .expect("list");

    assert_eq!(summaries[0].title, "Ada Lovelace");
}

#[tokio::test]
async fn personal_group_title_joins_the_other_members() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [{
                    "id": "19:group@thread.v2",
                    "chatType": "group",
                    "title": "",
                    "members": [
                        {"mri": "8:live:me", "friendlyName": "Jo Example"},
                        {"mri": "8:live:ada", "friendlyName": "Ada Lovelace"},
                        {"mri": "8:live:grace", "friendlyName": "Grace Hopper"}
                    ],
                    "lastMessage": { "content": "hi", "imdisplayname": "Jo Example" }
                }],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries =
        list_personal_conversations(&transport, &AccountId("teams-personal".into()), "8:live:me")
            .await
            .expect("list");

    assert_eq!(summaries[0].title, "Ada Lovelace, Grace Hopper");
}

#[test]
fn personal_library_chat_reads_history_live_on_teams_live() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "messages": [{
            "id": "5001",
            "content": "<p>Hoi Joe!</p>",
            "messagetype": "RichText/Html",
            "imdisplayname": "Mia Keller"
        }],
        "_metadata": {}
    })]);
    let requests = Arc::clone(&transport.requests);
    let live = PersonalChatsvcPageFetchTransport::new(transport);
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(live));

    let lines = provider
        .latest_messages("19:mia_me@unq.gbl.spaces")
        .expect("connected Personal provider must read history live on teams.live.com");

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].id, "5001");
    assert_eq!(lines[0].body, "Hoi Joe!");
    let urls = requests.lock().unwrap();
    assert!(
        urls.iter().any(|req| {
            req.url.starts_with(
                "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/",
            ) && req.url.contains("/messages")
        }),
        "expected teams.live.com messages GET, got {urls:?}"
    );
}

#[test]
fn personal_library_chat_sends_message_live_on_teams_live() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "OriginalArrivalTime": "7001"
    })]);
    let requests = Arc::clone(&transport.requests);
    let live = PersonalChatsvcPageFetchTransport::new(transport);
    let mut provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(live));

    provider
        .send_text("19:mia_me@unq.gbl.spaces", "Bis später!")
        .expect("connected Personal provider must send live on teams.live.com");

    let urls = requests.lock().unwrap();
    assert!(
        urls.iter().any(|req| {
            req.url.starts_with(
                "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/",
            ) && req.url.ends_with("/messages")
        }),
        "expected teams.live.com messages POST, got {urls:?}"
    );
}

#[test]
fn personal_scheduled_message_fails_with_visible_gate_error() {
    let mut chat =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());

    let create_err = chat
        .create_scheduled_message("19:ada_me@unq.gbl.spaces", "later", 1_800_000_000)
        .expect_err("Personal ScheduledMessage create must fail openly");
    assert!(
        create_err.message.contains("not researched")
            && create_err.message.contains("scheduled_message"),
        "unexpected ScheduledMessage create gate: {}",
        create_err.message
    );

    let cancel_err = chat
        .cancel_scheduled_message("sched-1")
        .expect_err("Personal ScheduledMessage cancel must fail openly");
    assert!(
        cancel_err.message.contains("not researched")
            && cancel_err.message.contains("scheduled_message"),
        "unexpected ScheduledMessage cancel gate: {}",
        cancel_err.message
    );
}

#[test]
fn personal_video_call_fails_with_visible_gate_error() {
    let mut call = TeamsPersonalLibraryCall::new(AccountId("teams-personal".into()));
    let err = call
        .place_call_with_media("19:ada_me@unq.gbl.spaces", CallStartMedia::Video)
        .expect_err("Personal video Call must fail openly");
    assert!(
        err.message.contains("not researched") && err.message.contains("call_signalling"),
        "unexpected Personal video call gate: {}",
        err.message
    );
}

#[test]
fn personal_realtime_fails_with_visible_gate_error() {
    let err = start_personal_realtime()
        .expect_err("Personal realtime must fail openly until teams.live.com capture");
    assert!(
        err.message.contains("not researched") && err.message.contains("realtime_connect"),
        "unexpected Personal realtime gate: {}",
        err.message
    );
}

#[test]
fn personal_gates_carry_typed_not_researched_kind() {
    use xbabel_core::ProviderErrorKind;
    let presence = TeamsPersonalLibraryPresence::new(AccountId("teams-personal".into()));
    assert_eq!(
        presence.current_presence().unwrap_err().kind,
        ProviderErrorKind::NotResearched
    );
    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    assert_eq!(
        chat.list_channels().unwrap_err().kind,
        ProviderErrorKind::NotResearched
    );
}

#[test]
fn personal_library_chat_knows_when_the_last_message_arrived() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "chats": [{
            "id": "19:mia_me@unq.gbl.spaces",
            "isOneOnOne": true,
            "title": "Mia Keller",
            "lastMessage": {
                "content": "Hoi!",
                "originalarrivaltime": "2026-12-01T10:00:00.000Z"
            }
        }],
        "metadata": { "syncToken": "tok-1" }
    })]);
    let live = PersonalChatsvcPageFetchTransport::new(transport);
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(live));

    provider.list_conversations().expect("live list");

    assert_eq!(
        provider.latest_message_epoch_secs("19:mia_me@unq.gbl.spaces"),
        Some(1_796_119_200)
    );
}

#[tokio::test]
async fn personal_conversation_with_is_read_false_counts_as_unread() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "chats": [
                    {
                        "id": "19:unread@thread.v2",
                        "isOneOnOne": true,
                        "title": "Jo Example",
                        "isRead": false,
                        "lastMessage": { "content": "Hoi" }
                    },
                    {
                        "id": "19:read@thread.v2",
                        "isOneOnOne": true,
                        "title": "Mia Keller",
                        "isRead": true,
                        "lastMessage": { "content": "Ok" }
                    }
                ],
                "metadata": { "syncToken": "x" }
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let summaries =
        list_personal_conversations(&transport, &AccountId("teams-personal".into()), "8:live:me")
            .await
            .expect("Personal list");

    assert_eq!(summaries[0].unread_count, 1);
    assert_eq!(summaries[1].unread_count, 0);
}

#[test]
fn personal_library_chat_reads_camel_case_original_arrival_time() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = SharedCanned::ok(vec![json!({
        "chats": [{
            "id": "19:uni01_camel@thread.v2",
            "isOneOnOne": true,
            "title": "Jo Example",
            "lastMessage": {
                "content": "Hoi!",
                "originalArrivalTime": "2026-12-06T01:40:08.0520000Z"
            }
        }],
        "metadata": { "syncToken": "tok-1" }
    })]);
    let live = PersonalChatsvcPageFetchTransport::new(transport);
    let provider =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new())
            .with_live_page_fetch(runtime.handle().clone(), Arc::new(live));

    provider.list_conversations().expect("live list");

    assert_eq!(
        provider.latest_message_epoch_secs("19:uni01_camel@thread.v2"),
        Some(1_796_521_208)
    );
}

#[tokio::test]
async fn personal_untitled_direct_resolves_name_from_short_profile_when_i_sent_last() {
    let transport = SharedCanned::ok(vec![
        json!({
            "chats": [{
                "id": "19:uni01_other@thread.v2",
                "isOneOnOne": true,
                "title": "",
                "isLastMessageFromMe": true,
                "lastMessage": {
                    "content": "hi",
                    "imdisplayname": "Me Myself",
                    "from": "https://teams.live.com/api/chatsvc/consumer/v1/users/ME/contacts/8:live:me"
                },
                "members": [
                    { "mri": "8:live:me", "objectId": "me" },
                    { "mri": "8:live:.cid.other", "objectId": "other" }
                ]
            }],
            "metadata": { "syncToken": "x" }
        }),
        json!({
            "value": [{
                "mri": "8:live:.cid.other",
                "displayName": "Ada Personal",
                "userPrincipalName": "ada@example.net"
            }]
        }),
    ]);

    let summaries = list_personal_conversations(
        transport.clone(),
        &AccountId("teams-personal".into()),
        "8:live:me",
    )
    .await
    .expect("Personal list");

    assert_eq!(summaries[0].title, "Ada Personal");
    assert_eq!(
        summaries[0].direct_participant_email.as_deref(),
        Some("ada@example.net")
    );
    let requests = transport.requests.lock().unwrap();
    let profile_req = requests
        .iter()
        .find(|req| req.url.contains("/api/mt/beta/users/fetchShortProfile"))
        .expect("untitled Personal Direct must query fetchShortProfile");
    assert!(
        profile_req.url.contains("ggEnabled=true"),
        "Personal fetchShortProfile requires ggEnabled=true to resolve TFL consumers, got {}",
        profile_req.url
    );
    assert_eq!(
        profile_req.body,
        Some(json!(["8:live:.cid.other"])),
        "Personal fetchShortProfile with ggEnabled=true requires full 8: MRIs"
    );
}

#[tokio::test]
async fn personal_named_direct_still_loads_the_missing_email_from_the_short_profile() {
    let transport = SharedCanned::ok(vec![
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
                "displayName": "Jo Example",
                "email": "joe@example.net"
            }]
        }),
    ]);

    let summaries = list_personal_conversations(
        transport.clone(),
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
