//! Attachment marks of plain-text messages, and what a last message without words is reported
//! as. Fake transports only — no browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatLine, ChatProvider, LatestContent};
use xbabel_teams::org_chat::{TeamsOrgLibraryChat, edit_org_message, latest_org_messages};
use xbabel_teams::personal_chat::{latest_personal_messages, list_personal_conversations};

const ADA: &str = "19:ada_me@unq.gbl.spaces";
const MARK: &str = "<attachment id=\"1791368000010\"></attachment>";
const PICTURE: &str = "<p><img src=\"https://example.com/a.png\" alt=\"image\" itemtype=\"http://schema.skype.com/AMSImage\"></p><p>&nbsp;</p>";
const FILES: &str = r#"[{"fileName":"plan.pdf","objectUrl":"https://example.com/plan.pdf"}]"#;

#[derive(Clone)]
struct Canned {
    answers: Arc<Mutex<VecDeque<Value>>>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl Canned {
    fn answering(answers: Vec<Value>) -> Self {
        Self {
            answers: Arc::new(Mutex::new(answers.into())),
            requests: Arc::default(),
        }
    }
}

impl MessageTransport for Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request);
        Ok(ApiResponse {
            status: 200,
            body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
            retry_after: None,
        })
    }
}

fn message(message_type: &str, content: &str) -> Value {
    json!({ "id": "1000", "messagetype": message_type, "content": content })
}

fn text(content: &str) -> Value {
    message("Text", content)
}

fn html(content: &str) -> Value {
    message("RichText/Html", content)
}

fn with_property(mut message: Value, name: &str, value: Value) -> Value {
    message["properties"] = json!({ name: value });
    message
}

async fn org_line(message: Value) -> ChatLine {
    let page = json!({ "messages": [message], "_metadata": {} });
    latest_org_messages(Canned::answering(vec![page]), ADA, "emea")
        .await
        .expect("Org messages")
        .remove(0)
}

async fn personal_line(message: Value) -> ChatLine {
    let page = json!({ "messages": [message], "_metadata": {} });
    latest_personal_messages(Canned::answering(vec![page]), ADA)
        .await
        .expect("Personal messages")
        .remove(0)
}

async fn org_row(last: Value) -> String {
    let page = json!({ "conversations": [{
        "id": ADA,
        "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
        "lastMessage": last,
    }] });
    TeamsOrgLibraryChat::fetch_with_transport(
        Canned::answering(vec![page]),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("page")
    .list_conversations()
    .expect("list")
    .remove(0)
    .latest_line
}

async fn personal_row(last: Value) -> String {
    let page = json!({
        "chats": [{ "id": ADA, "isOneOnOne": true, "title": "Ada", "lastMessage": last }],
        "metadata": { "syncToken": "x" }
    });
    list_personal_conversations(
        Canned::answering(vec![page]),
        &AccountId("teams-personal".into()),
        "account-mri",
    )
    .await
    .expect("list")
    .remove(0)
    .latest_line
}

#[tokio::test]
async fn a_plain_text_message_loses_its_attachment_mark() {
    let marked = format!("see you\nat nine{MARK}");
    assert_eq!(org_line(text(&marked)).await.body, "see you\nat nine");
    assert_eq!(personal_line(text(&marked)).await.body, "see you\nat nine");
    assert_eq!(org_row(text(&marked)).await, "see you at nine");
    assert_eq!(personal_row(text(&marked)).await, "see you at nine");

    let alone = text(MARK);
    assert_eq!(org_line(alone.clone()).await.body, "");
    assert_eq!(org_row(alone).await, "");
}

#[tokio::test]
async fn any_other_text_in_angle_brackets_stays_as_typed() {
    for typed in [
        "if a <b> c && d > e",
        "<attachment>",
        "<attachment id=\"\"></attachment>",
        "<attachment id=\"1\">plan</attachment>",
        "<attachment id=\"1\" name=\"x\"></attachment>",
        "  <attachment id=\"1\"",
    ] {
        assert_eq!(org_line(text(typed)).await.body, typed);
        assert_eq!(personal_line(text(typed)).await.body, typed);
        assert_eq!(org_row(text(typed)).await, typed.trim());
        assert_eq!(personal_row(text(typed)).await, typed.trim());
    }
}

#[tokio::test]
async fn an_edit_writes_the_mark_back_or_is_not_offered() {
    let original = text(&format!("see you {MARK}"));
    assert!(!org_line(original.clone()).await.edit_locked);
    let transport = Canned::answering(vec![original, json!({})]);
    edit_org_message(transport.clone(), ADA, "1000", "a < b", "emea")
        .await
        .expect("edit");
    let requests = transport.requests.lock().unwrap();
    let written = requests.last().unwrap().body.as_ref().unwrap()["content"].clone();
    assert_eq!(written, format!("a &lt; b{MARK}"));

    for unknown_place in [
        format!("see {MARK} you"),
        "plan<attachment id=\"c0ffee\"></attachment>".to_owned(),
    ] {
        assert!(org_line(text(&unknown_place)).await.edit_locked);
    }
    assert!(!org_line(text("a <b> c")).await.edit_locked);
}

#[tokio::test]
async fn a_last_message_without_words_is_reported_as_its_kind() {
    let gif = "<img src=\"https://example.com/a.gif\" alt=\"Wave\" itemtype=\"http://schema.skype.com/Giphy\">";
    let deleted_words = with_property(html("<p>secret</p>"), "deletetime", json!("1700000001000"));
    for (last, kind) in [
        (html(PICTURE), LatestContent::Picture),
        (html(gif), LatestContent::Picture),
        (
            with_property(html("<p></p>"), "files", json!(FILES)),
            LatestContent::File,
        ),
        (
            with_property(text(MARK), "files", json!(FILES)),
            LatestContent::File,
        ),
        (
            with_property(html(""), "deletetime", json!(1700000001000_i64)),
            LatestContent::Deleted,
        ),
        (deleted_words, LatestContent::Deleted),
    ] {
        assert_eq!(org_row(last.clone()).await, kind.latest_line(), "{last}");
        assert_eq!(personal_row(last.clone()).await, kind.latest_line());
        assert_eq!(org_line(last).await.list_line(), kind.latest_line());
    }
}

#[tokio::test]
async fn a_last_message_with_words_keeps_them() {
    let captioned = html(&format!("<p>the plan</p>{PICTURE}"));
    let with_file = with_property(html("<p>the plan</p>"), "files", json!(FILES));
    for last in [captioned, with_file] {
        assert_eq!(org_row(last.clone()).await, "the plan");
        assert_eq!(personal_row(last.clone()).await, "the plan");
        assert_eq!(org_line(last).await.list_line(), "the plan");
    }
    let emoji = html(
        "<p><img alt=\"😀\" src=\"https://example.com/e.png\" itemtype=\"http://schema.skype.com/Emoji\"></p>",
    );
    assert_eq!(org_row(emoji.clone()).await, "😀");
    assert_eq!(personal_row(emoji).await, "😀");
}

#[tokio::test]
async fn a_system_message_gives_no_preview() {
    for message_type in ["ThreadActivity/AddMember", "Control/Typing"] {
        let system = message(
            message_type,
            "<addmember><target>8:orgid:ada</target></addmember>",
        );
        assert_eq!(org_row(system.clone()).await, "");
        assert_eq!(personal_row(system).await, "");
    }
}

/// The Personal list spells some fields of the last message in camel case.
#[tokio::test]
async fn the_personal_list_reads_the_type_in_either_spelling() {
    let last = json!({ "messageType": "Text", "content": "if a <b> c" });
    assert_eq!(personal_row(last).await, "if a <b> c");
    let system = json!({ "messageType": "ThreadActivity/AddMember", "content": "<addmember/>x" });
    assert_eq!(personal_row(system).await, "");
}
