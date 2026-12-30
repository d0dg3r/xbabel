//! Org edit, soft-delete/undo, typing, and read receipts on Conversation and Channel.
//! Fake transports only — no browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_teams::org_chat::{
    edit_org_message, latest_org_messages, set_org_typing, soft_delete_org_message,
    undo_delete_org_message,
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
async fn edited_org_conversation_message_shows_edited_state() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "1000",
                    "content": "fixed typo",
                    "messagetype": "RichText/Html",
                    "properties": {
                        "edittime": "1700000000000"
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
    assert_eq!(lines[0].id, "1000");
    assert_eq!(lines[0].body, "fixed typo");
    assert!(lines[0].edited, "edittime must surface as edited state");
}

#[tokio::test]
async fn soft_deleted_org_conversation_message_shows_deleted_state() {
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "1001",
                    "content": "gone",
                    "messagetype": "RichText/Html",
                    "properties": {
                        "deletetime": "1700000001000"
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
    assert!(lines[0].deleted, "deletetime must surface as deleted state");
    assert!(!lines[0].edited);
}

#[tokio::test]
async fn edits_own_org_conversation_message_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(
            vec![
                json!({ "content": "fixd typo", "messagetype": "Text" }),
                json!({ "content": "fixd typo", "messagetype": "Text" }),
                json!({}),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    edit_org_message(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "1000",
        "fixed typo",
        "emea",
    )
    .await
    .expect("edit should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].method, Method::Get);
    assert_eq!(requests[2].method, Method::Put);
    assert!(
        requests[2]
            .url
            .ends_with("/conversations/19%3Aada_me%40unq.gbl.spaces/messages/1000"),
        "unexpected url {}",
        requests[2].url
    );
    let body = requests[2].body.as_ref().expect("edit body");
    assert_eq!(body["content"], "fixed typo");
    assert!(
        body["properties"]["edittime"].as_str().is_some(),
        "edit must set edittime"
    );
}

#[tokio::test]
async fn soft_deletes_org_conversation_message_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    soft_delete_org_message(&transport, "19:ada_me@unq.gbl.spaces", "1000", "emea")
        .await
        .expect("soft-delete should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Delete);
    assert!(
        requests[0].url.contains("behavior=softDelete"),
        "unexpected url {}",
        requests[0].url
    );
    assert!(requests[0].body.is_none());
}

#[tokio::test]
async fn undoes_soft_delete_on_org_conversation_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    undo_delete_org_message(&transport, "19:ada_me@unq.gbl.spaces", "1000", "emea")
        .await
        .expect("undo delete should succeed on a fake MessageTransport");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Delete);
    assert!(
        requests[0].url.contains("/properties?name=deletetime"),
        "unexpected url {}",
        requests[0].url
    );
    assert_eq!(requests[0].body, Some(json!({"deletetime": null})));
}

#[tokio::test]
async fn sends_typing_on_org_conversation_via_chatsvc() {
    let transport = Canned {
        answers: Mutex::new(vec![json!({}), json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    set_org_typing(&transport, "19:ada_me@unq.gbl.spaces", true, "emea")
        .await
        .expect("typing start should succeed");
    set_org_typing(&transport, "19:ada_me@unq.gbl.spaces", false, "emea")
        .await
        .expect("the end of typing should succeed");

    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(
        requests.len(),
        1,
        "Teams has no signal for the end of typing"
    );
    assert_eq!(requests[0].method, Method::Post);
    assert_eq!(
        requests[0].body.as_ref().unwrap()["messagetype"],
        "Control/Typing"
    );
}

#[test]
fn typing_hint_appears_on_open_org_conversation() {
    use xbabel_core::{AccountId, ChatProvider, TypingHint};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new());
    chat.apply_typing_hint(TypingHint {
        conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
        participant_id: "ada".into(),
        display_name: "Ada".into(),
    });

    let hints = chat
        .typing_hints("19:ada_me@unq.gbl.spaces")
        .expect("Org typing hints");
    assert_eq!(
        hints,
        vec![TypingHint {
            conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
            participant_id: "ada".into(),
            display_name: "Ada".into(),
        }]
    );
    assert!(
        chat.typing_hints("19:other@unq.gbl.spaces")
            .expect("other thread")
            .is_empty()
    );
}

#[test]
fn edits_own_message_and_shows_edited_state_on_org_provider() {
    use xbabel_core::{AccountId, ChatLine, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "typo")],
            1000,
        );
    chat.edit_message("19:ada_me@unq.gbl.spaces", "1000", "fixed")
        .expect("Org edit_message");
    let lines = chat
        .latest_messages("19:ada_me@unq.gbl.spaces")
        .expect("thread");
    assert_eq!(lines[0].body, "fixed");
    assert!(lines[0].edited);
}

#[test]
fn soft_deletes_own_message_on_org_provider() {
    use xbabel_core::{AccountId, ChatLine, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "oops")],
            1000,
        );
    chat.soft_delete_message("19:ada_me@unq.gbl.spaces", "1000")
        .expect("soft-delete");
    assert!(chat.latest_messages("19:ada_me@unq.gbl.spaces").unwrap()[0].deleted);
}

#[test]
fn undoes_soft_delete_on_org_provider() {
    use xbabel_core::{AccountId, ChatLine, ChatProvider};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "oops")],
            1000,
        );
    chat.soft_delete_message("19:ada_me@unq.gbl.spaces", "1000")
        .expect("soft-delete");
    chat.undo_delete_message("19:ada_me@unq.gbl.spaces", "1000")
        .expect("undo");
    assert!(!chat.latest_messages("19:ada_me@unq.gbl.spaces").unwrap()[0].deleted);
}

#[tokio::test]
async fn read_receipt_appears_when_other_has_read_org_message() {
    use xbabel_core::ReadReceipt;
    use xbabel_teams::org_chat::org_read_receipts;

    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "consumptionhorizons": [{
                    "id": "8:orgid:bea",
                    "consumptionhorizon": "1700000000000;1700000001000;1000"
                }]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let receipts = org_read_receipts(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("read receipts should succeed on a fake MessageTransport");

    assert_eq!(
        receipts,
        vec![ReadReceipt {
            conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
            message_id: "1000".into(),
            reader_id: "bea".into(),
        }]
    );
    let requests = transport.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0].url.contains("/consumptionhorizons"),
        "unexpected url {}",
        requests[0].url
    );
}

#[tokio::test]
async fn edits_own_org_channel_message_via_chatsvc() {
    use xbabel_teams::org_chat::edit_org_message;

    let channel = "19:channel-general@thread.tacv2";
    let transport = Canned {
        answers: Mutex::new(
            vec![
                json!({ "content": "channel nte", "messagetype": "Text" }),
                json!({ "content": "channel nte", "messagetype": "Text" }),
                json!({}),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    edit_org_message(&transport, channel, "8000", "channel note", "emea")
        .await
        .expect("Channel edit");

    let requests = transport.requests.lock().unwrap().clone();
    assert!(
        requests[2].method == Method::Put && requests[2].url.contains("channel-general"),
        "Channel edit must target the Channel id"
    );
}

#[tokio::test]
async fn soft_deletes_org_channel_message_via_chatsvc() {
    use xbabel_teams::org_chat::soft_delete_org_message;

    let channel = "19:channel-general@thread.tacv2";
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    soft_delete_org_message(&transport, channel, "8000", "emea")
        .await
        .expect("Channel soft-delete");

    let requests = transport.requests.lock().unwrap().clone();
    assert!(requests[0].url.contains("channel-general"));
}

#[tokio::test]
async fn undoes_soft_delete_on_org_channel_via_chatsvc() {
    use xbabel_teams::org_chat::undo_delete_org_message;

    let channel = "19:channel-general@thread.tacv2";
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    undo_delete_org_message(&transport, channel, "8000", "emea")
        .await
        .expect("Channel undo");

    let requests = transport.requests.lock().unwrap().clone();
    assert!(requests[0].url.contains("channel-general"));
}

#[tokio::test]
async fn sets_typing_on_org_channel_via_chatsvc() {
    use xbabel_teams::org_chat::set_org_typing;

    let channel = "19:channel-general@thread.tacv2";
    let transport = Canned {
        answers: Mutex::new(vec![json!({})].into()),
        requests: Mutex::new(Vec::new()),
    };

    set_org_typing(&transport, channel, true, "emea")
        .await
        .expect("Channel typing");

    let requests = transport.requests.lock().unwrap().clone();
    assert!(requests[0].url.contains("channel-general"));
}

#[tokio::test]
async fn read_receipt_appears_on_org_channel() {
    use xbabel_core::ReadReceipt;
    use xbabel_teams::org_chat::org_read_receipts;

    let channel = "19:channel-general@thread.tacv2";
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "consumptionhorizons": [{
                    "id": "8:orgid:bea",
                    "consumptionhorizon": "1;2;8000"
                }]
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let receipts = org_read_receipts(&transport, channel, "emea")
        .await
        .expect("Channel receipts");
    assert_eq!(
        receipts,
        vec![ReadReceipt {
            conversation_or_channel_id: channel.into(),
            message_id: "8000".into(),
            reader_id: "bea".into(),
        }]
    );
}

#[tokio::test]
async fn edited_org_channel_message_shows_edited_state() {
    use xbabel_teams::org_chat::latest_org_messages;

    let channel = "19:channel-general@thread.tacv2";
    let transport = Canned {
        answers: Mutex::new(
            vec![json!({
                "messages": [{
                    "id": "8000",
                    "content": "channel note",
                    "messagetype": "Text",
                    "properties": { "edittime": "1700000000000" }
                }],
                "_metadata": {}
            })]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    };

    let lines = latest_org_messages(&transport, channel, "emea")
        .await
        .expect("Channel messages");
    assert!(lines[0].edited);
}

#[test]
fn typing_hint_appears_on_open_org_channel() {
    use xbabel_core::{AccountId, ChatProvider, TypingHint};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let channel = "19:channel-general@thread.tacv2";
    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new());
    chat.apply_typing_hint(TypingHint {
        conversation_or_channel_id: channel.into(),
        participant_id: "bea".into(),
        display_name: "Bea".into(),
    });
    assert_eq!(chat.typing_hints(channel).unwrap().len(), 1);
}

#[test]
fn personal_edit_message_fails_with_visible_gate() {
    use chatsvc::personal::PersonalOperation;
    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let mut chat =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let err = chat
        .edit_message("19:a@thread.v2", "1", "x")
        .expect_err("Personal edit must fail openly");
    assert!(err.message.contains("not researched"));
    assert!(
        err.message
            .contains(PersonalOperation::EditMessage.as_str())
    );
}

#[test]
fn personal_soft_delete_fails_with_visible_gate() {
    use chatsvc::personal::PersonalOperation;
    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let mut chat =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let err = chat
        .soft_delete_message("19:a@thread.v2", "1")
        .expect_err("Personal soft-delete must fail openly");
    assert!(err.message.contains("not researched"));
    assert!(
        err.message
            .contains(PersonalOperation::DeleteMessage.as_str())
    );
}

#[test]
fn personal_undo_delete_fails_with_visible_gate() {
    use chatsvc::personal::PersonalOperation;
    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let mut chat =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let err = chat
        .undo_delete_message("19:a@thread.v2", "1")
        .expect_err("Personal undo must fail openly");
    assert!(err.message.contains("not researched"));
    assert!(
        err.message
            .contains(PersonalOperation::DeleteMessage.as_str())
    );
}

#[test]
fn personal_set_typing_fails_with_visible_gate() {
    use chatsvc::personal::PersonalOperation;
    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let mut chat =
        TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let err = chat
        .set_typing("19:a@thread.v2", true)
        .expect_err("Personal typing must fail openly");
    assert!(err.message.contains("not researched"));
    assert!(err.message.contains(PersonalOperation::Typing.as_str()));
}

#[test]
fn personal_typing_hints_fail_with_visible_gate() {
    use chatsvc::personal::PersonalOperation;
    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let err = chat
        .typing_hints("19:a@thread.v2")
        .expect_err("Personal typing hints must fail openly");
    assert!(err.message.contains("not researched"));
    assert!(err.message.contains(PersonalOperation::Typing.as_str()));
}

#[test]
fn personal_read_receipts_fail_with_visible_gate() {
    use chatsvc::personal::PersonalOperation;
    use xbabel_core::{AccountId, ChatProvider};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let chat = TeamsPersonalLibraryChat::connected(AccountId("teams-personal".into()), Vec::new());
    let err = chat
        .read_receipts("19:a@thread.v2")
        .expect_err("Personal read receipts must fail openly");
    assert!(err.message.contains("not researched"));
    assert!(
        err.message
            .contains(PersonalOperation::ReadReceipts.as_str())
    );
}

/// call-frame-budget 08: the Hub tick starts the receipt read and takes it later.
#[tokio::test(flavor = "multi_thread")]
async fn org_read_receipts_load_off_the_caller() {
    use std::sync::Arc;
    use xbabel_core::{AccountId, ChatProvider, ReadReceipt};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Clone)]
    struct Shared(Arc<Canned>);

    impl MessageTransport for Shared {
        async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
            (&*self.0).send(request).await
        }
    }

    let transport = Shared(Arc::new(Canned {
        answers: Mutex::new(
            vec![
                json!({
                    "conversations": [{
                        "id": "19:ada_me@unq.gbl.spaces",
                        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                        "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                    }]
                }),
                json!({ "value": [] }),
                json!({
                    "consumptionhorizons": [{
                        "id": "8:orgid:bea",
                        "consumptionhorizon": "1700000000000;1700000001000;1000"
                    }]
                }),
            ]
            .into(),
        ),
        requests: Mutex::new(Vec::new()),
    }));
    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport,
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page");

    assert!(provider.begin_background_read_receipts("19:ada_me@unq.gbl.spaces"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    let mut taken = None;
    while taken.is_none() && std::time::Instant::now() < deadline {
        taken = provider.take_background_read_receipts();
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }

    let (id, receipts) = taken.expect("finished load");
    assert_eq!(
        (id.as_str(), receipts.expect("receipts")),
        (
            "19:ada_me@unq.gbl.spaces",
            vec![ReadReceipt {
                conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
                message_id: "1000".into(),
                reader_id: "bea".into(),
            }]
        )
    );
}
