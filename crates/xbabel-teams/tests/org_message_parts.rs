//! Org message parts (file, adaptive card, reaction, GIF) on Conversation and Channel.
//! Fake transports only — no browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::cards::CardTransport;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request, Scope};
use xbabel_core::MessagePart;
use xbabel_teams::org_chat::{
    add_org_reaction, invoke_org_card_action, latest_org_messages, remove_org_reaction,
    send_org_gif,
};

struct Canned {
    answers: Mutex<VecDeque<Value>>,
    requests: Mutex<Vec<Request>>,
}

impl MessageTransport for &Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
        Ok(ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn html_and_addmember_control_messages_are_shown_as_plain_chat_text() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [
                    {
                        "id": "100",
                        "content": "<p>hi</p>",
                        "messagetype": "RichText/Html"
                    },
                    {
                        "id": "101",
                        "content": "<addmember><eventtime>1767265959909</eventtime><initiator>8:live:.cid.example</initiator></addmember>",
                        "messagetype": "ThreadActivity/AddMember"
                    }
                ],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages should succeed on a fake MessageTransport");

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].id, "100");
    assert_eq!(lines[0].body, "hi");
}

#[tokio::test]
async fn file_on_org_conversation_message_appears_as_part() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "3000",
                    "content": "here is the plan",
                    "messagetype": "RichText/Html",
                    "properties": {
                        "files": [{
                            "fileName": "plan.pdf",
                            "itemid": "file-1",
                            "objectUrl": "https://contoso.sharepoint.com/plan.pdf",
                            "fileInfo": {
                                "fileUrl": "https://contoso.sharepoint.com/plan.pdf"
                            }
                        }]
                    }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages should succeed on a fake MessageTransport");

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].id, "3000");
    assert_eq!(lines[0].body, "here is the plan");
    assert_eq!(
        lines[0].parts,
        vec![MessagePart::File {
            name: "plan.pdf".into(),
            url: "https://contoso.sharepoint.com/plan.pdf".into(),
        }]
    );
}

#[tokio::test]
async fn adaptive_card_on_org_conversation_message_appears_as_part() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "4000",
                    "content": "",
                    "messagetype": "RichText/Html",
                    "properties": {
                        "cards": [{
                            "cardClientId": "card-1",
                            "contentType": "application/vnd.microsoft.card.adaptive",
                            "content": {"type":"AdaptiveCard","version":"1.4","body":[{"type":"TextBlock","text":"Approve?"}]}
                        }]
                    }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages should succeed on a fake MessageTransport");

    assert_eq!(lines.len(), 1);
    match &lines[0].parts[..] {
        [
            MessagePart::AdaptiveCard {
                card_id,
                content_json,
            },
        ] => {
            assert_eq!(card_id, "card-1");
            let content: Value =
                serde_json::from_str(content_json).expect("card content must be JSON");
            assert_eq!(content["type"], "AdaptiveCard");
            assert_eq!(content["body"][0]["text"], "Approve?");
        }
        other => panic!("expected one AdaptiveCard part, got {other:?}"),
    }
}

#[tokio::test]
async fn reaction_on_org_conversation_message_appears_as_part() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "5000",
                    "content": "nice",
                    "messagetype": "Text",
                    "properties": {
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
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages should succeed on a fake MessageTransport");

    assert_eq!(
        lines[0].parts,
        vec![MessagePart::Reaction {
            key: "heart".into(),
            user_id: Some("ada".into()),
        }]
    );
}

#[tokio::test]
async fn gif_on_org_conversation_message_appears_as_part() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "6000",
                    "content": "<img src=\"https://media0.giphy.com/media/a/giphy.gif\" width=\"200\" height=\"100\" alt=\"Wave\" itemtype=\"http://schema.skype.com/Giphy\">",
                    "messagetype": "RichText/Html",
                    "properties": {}
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages should succeed on a fake MessageTransport");

    assert_eq!(
        lines[0].parts,
        vec![MessagePart::Gif {
            url: "https://media0.giphy.com/media/a/giphy.gif".into(),
            title: "Wave".into(),
        }]
    );
}

#[tokio::test]
async fn inline_image_on_org_message_becomes_an_image_part() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "6001",
                    "content": "<img src=\"https://eu-prod.asyncgw.teams.microsoft.com/v1/objects/abc/views/imgo\" alt=\"photo\">",
                    "messagetype": "RichText/Html",
                    "properties": {}
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages");

    assert_eq!(
        lines[0].parts,
        vec![MessagePart::Image {
            url: "https://eu-prod.asyncgw.teams.microsoft.com/v1/objects/abc/views/imgo".into(),
            alt: "photo".into(),
        }]
    );
}

#[tokio::test]
async fn adds_reaction_on_org_conversation_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    add_org_reaction(&transport, "19:ada_me@unq.gbl.spaces", "5000", "👍", "emea")
        .await
        .expect("add reaction should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Put);
    assert!(
        requests[0]
            .url
            .contains("/messages/5000/properties?name=emotions"),
        "unexpected url {}",
        requests[0].url
    );
    let body = requests[0].body.as_ref().expect("emotion body");
    assert_eq!(body["emotions"]["key"], "like");
}

#[tokio::test]
async fn removes_reaction_on_org_conversation_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    remove_org_reaction(&transport, "19:ada_me@unq.gbl.spaces", "5000", "👍", "emea")
        .await
        .expect("remove reaction should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert!(!requests.is_empty());
    assert_eq!(requests[0].method, Method::Delete);
    assert!(
        requests[0]
            .url
            .contains("/messages/5000/properties?name=emotions"),
        "unexpected url {}",
        requests[0].url
    );
}

#[tokio::test]
async fn inserts_gif_into_org_conversation_message_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({ "OriginalArrivalTime": "7000" })].into()),
        requests: Mutex::new(Vec::new()),
    };

    send_org_gif(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "https://media0.giphy.com/media/a/giphy.gif",
        "Wave",
        "Arbeit",
        "emea",
    )
    .await
    .expect("GIF insert should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Post);
    let body = requests[0].body.as_ref().expect("gif body");
    let content = body["content"].as_str().expect("content");
    assert!(
        content.contains("https://media0.giphy.com/media/a/giphy.gif"),
        "missing gif url in {content}"
    );
    assert!(
        content.contains("itemtype=\"http://schema.skype.com/Giphy\""),
        "missing giphy itemtype in {content}"
    );
    assert!(
        content.contains("alt=\"Wave\""),
        "missing title in {content}"
    );
}

struct CardCanned {
    answers: Mutex<VecDeque<(u16, Value)>>,
    requests: Mutex<Vec<Request>>,
}

impl CardTransport for &CardCanned {
    async fn send(&self, request: Request, _scope: Scope) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request.clone());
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

#[tokio::test]
async fn card_action_on_org_conversation_runs_via_chatsvc() {
    let transport = CardCanned {
        answers: Mutex::new(vec![(200, Value::Null)].into()),
        requests: Mutex::new(Vec::new()),
    };

    invoke_org_card_action(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "4000",
        "28:0000aaaa-0000-0000-0000-000000000001",
        "app-1",
        "messageback",
        r#"{"type":"approve"}"#,
        "Arbeit",
        "emea",
    )
    .await
    .expect("card action should succeed on a fake CardTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0].url.contains("/agents/") && requests[0].url.ends_with("/invoke"),
        "unexpected url {}",
        requests[0].url
    );
    let body = requests[0].body.as_ref().expect("invoke body");
    assert_eq!(body["name"], "messageback");
    assert_eq!(body["value"]["type"], "approve");
    assert_eq!(body["serverMessageId"], "4000");
}

#[tokio::test]
async fn card_action_failure_is_visible_as_provider_error() {
    let transport = CardCanned {
        answers: Mutex::new(
            vec![(
                200,
                json!({
                    "statusCode": 500,
                    "type": "application/vnd.microsoft.activity.message",
                    "value": "bot unavailable"
                }),
            )]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let err = invoke_org_card_action(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "4000",
        "28:0000aaaa-0000-0000-0000-000000000001",
        "app-1",
        "messageback",
        r#"{"type":"approve"}"#,
        "Arbeit",
        "emea",
    )
    .await
    .expect_err("failed card action must surface");

    assert!(
        err.message.contains("bot unavailable") || err.message.contains("500"),
        "unexpected card failure: {}",
        err.message
    );
}

#[tokio::test]
async fn file_on_org_channel_message_appears_as_part() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "8000",
                    "content": "channel file",
                    "messagetype": "RichText/Html",
                    "properties": {
                        "files": [{
                            "fileName": "notes.docx",
                            "itemid": "file-2",
                            "objectUrl": "https://contoso.sharepoint.com/notes.docx",
                            "fileInfo": {
                                "fileUrl": "https://contoso.sharepoint.com/notes.docx"
                            }
                        }]
                    }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:channel-general@thread.tacv2", "emea")
        .await
        .expect("Channel messages should succeed on a fake MessageTransport");

    assert_eq!(
        lines[0].parts,
        vec![MessagePart::File {
            name: "notes.docx".into(),
            url: "https://contoso.sharepoint.com/notes.docx".into(),
        }]
    );
}

#[test]
fn org_library_chat_provider_adds_reaction_on_loaded_history() {
    use xbabel_core::{AccountId, ChatLine, ChatProvider, MessagePart};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "hi")],
            1000,
        );
    chat.add_reaction("19:ada_me@unq.gbl.spaces", "1000", "👍")
        .expect("Org add_reaction");
    let lines = chat
        .latest_messages("19:ada_me@unq.gbl.spaces")
        .expect("history");
    assert!(matches!(
        lines[0].parts.last(),
        Some(MessagePart::Reaction { key, .. }) if key == "👍"
    ));
}

#[test]
fn org_library_chat_provider_removes_own_reaction_on_loaded_history() {
    use xbabel_core::{AccountId, ChatLine, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "hi")],
            1000,
        );
    chat.add_reaction("19:ada_me@unq.gbl.spaces", "1000", "👍")
        .expect("add");
    chat.remove_reaction("19:ada_me@unq.gbl.spaces", "1000", "👍")
        .expect("Org remove_reaction");
    let lines = chat
        .latest_messages("19:ada_me@unq.gbl.spaces")
        .expect("history");
    assert!(lines[0].parts.is_empty());
}

#[test]
fn org_library_chat_provider_sends_gif_into_open_conversation() {
    use xbabel_core::{
        AccountId, ChatProvider, ConversationKind, ConversationSummary, MessagePart,
    };
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: xbabel_core::ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    );
    chat.send_gif(
        "19:ada_me@unq.gbl.spaces",
        "https://media0.giphy.com/media/a/giphy.gif",
        "Wave",
    )
    .expect("Org send_gif");
    let lines = chat
        .latest_messages("19:ada_me@unq.gbl.spaces")
        .expect("gif line");
    assert!(matches!(
        lines.last().and_then(|line| line.parts.first()),
        Some(MessagePart::Gif { title, .. }) if title == "Wave"
    ));
}

#[test]
fn org_library_chat_provider_validates_card_action_on_loaded_history() {
    use xbabel_core::{AccountId, ChatLine, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "card")],
            1000,
        );
    chat.invoke_card_action(
        "19:ada_me@unq.gbl.spaces",
        "1000",
        "messageback",
        r#"{"type":"ok"}"#,
    )
    .expect("Org invoke_card_action");
}

#[tokio::test]
async fn adds_reaction_on_org_channel_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };
    let channel = "19:channel-general@thread.tacv2";

    add_org_reaction(&transport, channel, "8000", "❤️", "emea")
        .await
        .expect("Channel reaction should succeed");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0]
            .url
            .contains("19%3Achannel-general%40thread.tacv2"),
        "reaction must target the Channel: {}",
        requests[0].url
    );
}

#[tokio::test]
async fn sends_gif_on_org_channel_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({ "OriginalArrivalTime": "9000" })].into()),
        requests: Mutex::new(Vec::new()),
    };
    let channel = "19:channel-general@thread.tacv2";

    send_org_gif(
        &transport,
        channel,
        "https://media0.giphy.com/media/b/giphy.gif",
        "Cheer",
        "Arbeit",
        "emea",
    )
    .await
    .expect("Channel GIF should succeed");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0]
            .url
            .contains("19%3Achannel-general%40thread.tacv2"),
        "gif must target the Channel: {}",
        requests[0].url
    );
}

#[tokio::test]
async fn fenced_body_on_org_conversation_arrives_as_code_block() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "9100",
                    "content": "Look\n```rust\nfn main() {}\n```\nnow",
                    "messagetype": "RichText/Html",
                    "properties": {}
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages");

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
async fn pre_body_on_org_conversation_arrives_as_code_block() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "9101",
                    "content": "See <pre class=\"language-rust\">fn main() {}</pre> this",
                    "messagetype": "RichText/Html",
                    "properties": {}
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages");

    assert_eq!(lines[0].body, "See  this");
    assert_eq!(
        lines[0].parts,
        vec![MessagePart::CodeBlock {
            source: "fn main() {}".into(),
            language: Some("rust".into()),
        }]
    );
}

#[tokio::test]
async fn org_line_keeps_file_card_reaction_and_gif_beside_a_code_block() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "9201",
                    "content": "plan\n```rust\nlet x = 1;\n```\n<img src=\"https://media0.giphy.com/media/a/giphy.gif\" width=\"200\" height=\"100\" alt=\"Wave\" itemtype=\"http://schema.skype.com/Giphy\">",
                    "messagetype": "RichText/Html",
                    "properties": {
                        "files": [{
                            "fileName": "plan.pdf",
                            "itemid": "file-1",
                            "objectUrl": "https://contoso.sharepoint.com/plan.pdf",
                            "fileInfo": { "fileUrl": "https://contoso.sharepoint.com/plan.pdf" }
                        }],
                        "cards": [{
                            "cardClientId": "card-1",
                            "contentType": "application/vnd.microsoft.card.adaptive",
                            "content": {"type":"AdaptiveCard","version":"1.4"}
                        }],
                        "emotions": [{
                            "key": "heart",
                            "users": [{ "mri": "8:orgid:ada", "time": 1700000000000_i64 }]
                        }]
                    }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages");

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
async fn org_event_call_renders_concise_summary_without_xml_dump() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [
                    {
                        "id": "call-end",
                        "messagetype": "Event/Call",
                        "content": "<ended/><partlist alt=\"\" count=\"2\"><part identity=\"8:orgid:aa\"><name>8:orgid:aa</name><displayName>Ada</displayName><duration>1384</duration></part></partlist><meetingDetails><meetingDetails><organizerUpn>zf@de.example.com</organizerUpn><iCalUid>040000008200E000</iCalUid></meetingDetails></meetingDetails><callEventType>callEnded</callEventType>"
                    },
                    {
                        "id": "call-start",
                        "messagetype": "Event/Call",
                        "content": "<partlist alt=\"\"></partlist><meetingDetails><meetingDetails><organizerUpn>zf@de.example.com</organizerUpn><meetingType>Recurring</meetingType><iCalUid>040000008200E000</iCalUid><subject>Daily Standup</subject></meetingDetails></meetingDetails><callEventType>callStarted</callEventType>"
                    }
                ],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:meeting_abc@thread.v2", "emea")
        .await
        .expect("latest Org messages");

    assert_eq!(lines.len(), 2);
    assert!(
        !lines[0].body.contains("040000008200E000") && !lines[0].body.contains("zf@de.example.com"),
        "call start must not leak XML details: {:?}",
        lines[0].body
    );
    assert!(
        lines[0].body.contains("gestartet"),
        "expected started summary, got {:?}",
        lines[0].body
    );
    assert!(
        !lines[1].body.contains("8:orgid:") && !lines[1].body.contains("040000008200E000"),
        "call end must not leak XML details: {:?}",
        lines[1].body
    );
    assert!(
        lines[1].body.contains("beendet") && lines[1].body.contains("23 Min."),
        "expected ended summary with duration, got {:?}",
        lines[1].body
    );
}

#[tokio::test]
async fn org_inline_emoji_stays_in_body_and_is_not_an_image_part() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "m-emoji",
                    "messagetype": "RichText/Html",
                    "content": "<p>Hallo zusammen, kein Daily <span title=\"Grinsen\" class=\"animated-emoticon-20-smile\"><img itemscope=\"\" itemtype=\"http://schema.skype.com/Emoji\" itemid=\"smile\" src=\"https://statics.teams.cdn.office.net/smile/20_f.png\" alt=\"🙂\"></span></p>"
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages");

    assert_eq!(lines[0].body, "Hallo zusammen, kein Daily 🙂");
    assert!(
        lines[0].parts.is_empty(),
        "inline emoji must not emit an Image part, got {:?}",
        lines[0].parts
    );
}

#[tokio::test]
async fn org_json_string_files_and_cards_parse_into_parts() {
    let files_str = json!([{
        "fileName": "Screenshot_2026-01-22.png",
        "fileInfo": { "fileUrl": "https://tenant.sharepoint.com/Screenshot_2026-01-22.png" }
    }])
    .to_string();
    let cards_str = json!([{
        "cardClientId": "card-str-1",
        "content": { "type": "AdaptiveCard", "body": [{ "type": "TextBlock", "text": "Deploy OK" }] }
    }])
    .to_string();
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "m-json-str",
                    "messagetype": "RichText/Html",
                    "content": "<p>WikiJS</p>",
                    "properties": {
                        "files": files_str,
                        "cards": cards_str
                    }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages");

    assert!(
        lines[0].parts.iter().any(|p| matches!(
            p,
            MessagePart::File { name, .. } if name == "Screenshot_2026-01-22.png"
        )),
        "JSON-string properties.files must parse, got {:?}",
        lines[0].parts
    );
    assert!(
        lines[0].parts.iter().any(|p| matches!(
            p,
            MessagePart::AdaptiveCard { card_id, content_json }
                if card_id == "card-str-1" && content_json.contains("Deploy OK")
        )),
        "JSON-string properties.cards must parse, got {:?}",
        lines[0].parts
    );
}

#[tokio::test]
async fn org_swift_media_card_decodes_adaptive_card_and_hides_unsupported_fallback() {
    // Base64 of {"attachments":[{"content":{"type":"AdaptiveCard","body":[{"text":"Install GitHub"}]}}]}
    let b64 = "eyJhdHRhY2htZW50cyI6W3siY29udGVudCI6eyJ0eXBlIjoiQWRhcHRpdmVDYXJkIiwiYm9keSI6W3sidGV4dCI6Ikluc3RhbGwgR2l0SHViIn1dfX1dfQ==";
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "m-swift",
                    "messagetype": "RichText/Media_Card",
                    "content": format!(
                        "<URIObject type=\"SWIFT.1\">Card - access it on <a href=\"https://go.skype.com/cards.unsupported\">https://go.skype.com/cards.unsupported</a>. <Title>Card</Title><Swift b64=\"{b64}\"/></URIObject>"
                    )
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, "19:bot@unq.gbl.spaces", "emea")
        .await
        .expect("latest Org messages");

    assert!(
        !lines[0].body.contains("cards.unsupported"),
        "unsupported card fallback must not pollute body: {:?}",
        lines[0].body
    );
    assert!(
        lines[0].parts.iter().any(|p| matches!(
            p,
            MessagePart::AdaptiveCard { content_json, .. }
                if content_json.contains("Install GitHub")
        )),
        "SWIFT.1 b64 card must decode into AdaptiveCard part, got {:?}",
        lines[0].parts
    );
}

#[test]
fn org_provider_fetches_inline_media_bytes_in_background() {
    use xbabel_core::{AccountId, ChatProvider, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    struct FakeMediaTransport;
    impl xbabel_teams::org_chat::OrgLiveDirectoryTransport for FakeMediaTransport {
        fn search_directory_people(
            &self,
            _runtime: &tokio::runtime::Handle,
            _account_id: &AccountId,
            _query: &str,
        ) -> Result<Vec<xbabel_core::DirectoryPerson>, xbabel_core::ProviderError> {
            Ok(Vec::new())
        }
        fn open_directory_person(
            &self,
            _runtime: &tokio::runtime::Handle,
            _person: &xbabel_core::DirectoryPerson,
        ) -> Result<(ConversationSummary, xbabel_core::Participant), xbabel_core::ProviderError>
        {
            Err(xbabel_core::ProviderError::unsupported("open"))
        }
        fn fetch_media_bytes(
            &self,
            _runtime: &tokio::runtime::Handle,
            url: &str,
        ) -> Result<Vec<u8>, xbabel_core::ProviderError> {
            assert_eq!(
                url,
                "https://de-prod.asyncgw.teams.microsoft.com/v1/objects/img/views/imgpsh_fullsize"
            );
            Ok(vec![0x89, b'P', b'N', b'G'])
        }
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let provider = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_live_directory(
            runtime.handle().clone(),
            std::sync::Arc::new(FakeMediaTransport),
        );

    let url = "https://de-prod.asyncgw.teams.microsoft.com/v1/objects/img/views/imgpsh_fullsize";
    assert!(provider.begin_media_fetch(url));
    assert!(
        !provider.begin_media_fetch(url),
        "duplicate inflight fetch must be ignored"
    );

    let mut got = Vec::new();
    for _ in 0..40 {
        got = provider.take_fetched_media();
        if !got.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(
        got,
        vec![(url.to_string(), Ok(vec![0x89, b'P', b'N', b'G']))]
    );

    assert!(
        !provider.begin_media_fetch(url),
        "the caller still holds it"
    );
    provider.forget_media(url);
    assert!(
        provider.begin_media_fetch(url),
        "a released picture loads again"
    );
}
