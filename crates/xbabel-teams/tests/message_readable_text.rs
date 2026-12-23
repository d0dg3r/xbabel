//! How an Org or Personal message reads as plain text: line breaks and link addresses.
//! Fake transports only.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
};
use xbabel_teams::org_chat::{
    TeamsOrgLibraryChat, edit_org_message, latest_org_messages, list_org_conversations,
};
use xbabel_teams::personal_chat::latest_personal_messages;

struct OneAnswer(Value);

impl MessageTransport for &OneAnswer {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.0.clone(),
            retry_after: None,
        })
    }
}

fn history(content: &str) -> OneAnswer {
    OneAnswer(json!({
        "messages": [{ "id": "1", "content": content, "messagetype": "RichText/Html" }],
        "_metadata": {}
    }))
}

async fn org_body(content: &str) -> String {
    let transport = history(content);
    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("Org history");
    lines[0].body.clone()
}

async fn personal_body(content: &str) -> String {
    let transport = history(content);
    let lines = latest_personal_messages(&transport, "19:joe_me@unq.gbl.spaces")
        .await
        .expect("Personal history");
    lines[0].body.clone()
}

#[tokio::test]
async fn paragraphs_each_start_a_new_line_in_org_and_personal_messages() {
    let content = "<p>First point</p>\n<p>Second point</p>";

    assert_eq!(org_body(content).await, "First point\nSecond point");
    assert_eq!(personal_body(content).await, "First point\nSecond point");
}

#[tokio::test]
async fn a_break_starts_a_new_line() {
    let content = "<p>Agenda<br>Budget<br />Staffing</p>";

    assert_eq!(org_body(content).await, "Agenda\nBudget\nStaffing");
    assert_eq!(personal_body(content).await, "Agenda\nBudget\nStaffing");
}

#[tokio::test]
async fn list_items_each_start_a_new_line() {
    let content = "<p>Please bring:</p><ul><li>the <b>slides</b></li><li>coffee</li></ul>Thanks";

    let shown = "Please bring:\nthe slides\ncoffee\nThanks";
    assert_eq!(org_body(content).await, shown);
    assert_eq!(personal_body(content).await, shown);
}

#[tokio::test]
async fn divisions_and_quotes_each_start_a_new_line() {
    let content = "<div>Morning</div><blockquote>the old plan</blockquote>Agreed";

    assert_eq!(org_body(content).await, "Morning\nthe old plan\nAgreed");
}

#[tokio::test]
async fn blank_lines_do_not_pile_up() {
    let content = "<p>One</p>\n<p>&nbsp;</p>\n<p>&nbsp;</p>\n<p><br></p>\n<p>Two</p><br><br><br>";

    assert_eq!(org_body(content).await, "One\n\nTwo");
    assert_eq!(personal_body(content).await, "One\n\nTwo");
}

#[tokio::test]
async fn a_labelled_link_keeps_its_address() {
    let content =
        "<p>See <a href=\"https://example.org/plan?a=1&amp;b=2\" title=\"plan\">the plan</a>.</p>";

    let shown = "See the plan (https://example.org/plan?a=1&b=2).";
    assert_eq!(org_body(content).await, shown);
    assert_eq!(personal_body(content).await, shown);
}

#[tokio::test]
async fn a_link_labelled_with_its_address_shows_it_once() {
    let content = "<p><a href=\"https://example.org/a?x=1&amp;y=2\">https://example.org/a?x=1&amp;y=2</a> \
         and <a href=\"mailto:ada@example.org\">ada@example.org</a></p>";

    let shown = "https://example.org/a?x=1&y=2 and ada@example.org";
    assert_eq!(org_body(content).await, shown);
    assert_eq!(personal_body(content).await, shown);
}

#[tokio::test]
async fn a_link_without_a_web_or_mail_address_or_without_words_adds_nothing() {
    let content =
        "<p><a href=\"#top\">up</a> and<a href=\"https://example.org/hidden\"></a> done</p>";

    assert_eq!(org_body(content).await, "up and done");
}

#[tokio::test]
async fn the_latest_line_of_the_list_is_one_line_with_the_link_label() {
    let transport = OneAnswer(json!({
        "conversations": [{
            "id": "19:ada_me@unq.gbl.spaces",
            "threadProperties": { "topic": "Plan", "threadType": "chat" },
            "lastMessage": {
                "messagetype": "RichText/Html",
                "content": "<p>See <a href=\"https://example.org/plan\">the plan</a></p>\n<ul><li>Monday</li></ul>"
            }
        }],
        "_metadata": {}
    }));

    let rows = list_org_conversations(&transport, &AccountId("work".into()), "emea")
        .await
        .expect("Org list");

    assert_eq!(rows[0].latest_line, "See the plan Monday");
}

#[test]
fn a_live_message_keeps_the_latest_line_on_one_line() {
    let chat_id = "19:ada_me@unq.gbl.spaces";
    let account = AccountId("work".into());
    let row = ConversationSummary {
        id: chat_id.into(),
        account_id: account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "old".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    let mut chat = TeamsOrgLibraryChat::connected(account, vec![row]);

    chat.apply_live_message(chat_id, ChatLine::plain("2", "First point\n\nSecond point"));

    let rows = chat.list_conversations().expect("list");
    assert_eq!(rows[0].latest_line, "First point Second point");
}

/// Answers in order and keeps what was asked.
struct Recorded {
    answers: Mutex<VecDeque<Value>>,
    requests: Mutex<Vec<Request>>,
}

impl Recorded {
    fn answering(answers: Vec<Value>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        }
    }

    /// The content of the last request.
    fn written(&self) -> Value {
        let requests = self.requests.lock().expect("requests");
        requests
            .last()
            .expect("a request")
            .body
            .clone()
            .expect("a body")["content"]
            .clone()
    }
}

impl MessageTransport for &Recorded {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().expect("requests").push(request);
        Ok(ApiResponse {
            status: 200,
            body: self
                .answers
                .lock()
                .expect("answers")
                .pop_front()
                .unwrap_or_default(),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn an_edited_message_keeps_its_line_breaks() {
    let transport = Recorded::answering(vec![json!({})]);

    edit_org_message(
        &transport,
        "19:ada_me@unq.gbl.spaces",
        "1",
        "One\n\nTwo <3",
        "emea",
    )
    .await
    .expect("edit");

    assert_eq!(transport.written(), "One<br><br>Two &lt;3");
}

#[tokio::test]
async fn an_edited_message_keeps_its_labelled_link_as_a_link() {
    let original = "<p>See <a href=\"https://example.org/plan?a=1&amp;b=2\">the plan</a></p>";
    let transport = Recorded::answering(vec![
        json!({ "id": "1", "content": original, "messagetype": "RichText/Html" }),
        json!({}),
    ]);

    // What the composer was given, with a word added.
    let text = "See the plan (https://example.org/plan?a=1&b=2) today";
    edit_org_message(&transport, "19:ada_me@unq.gbl.spaces", "1", text, "emea")
        .await
        .expect("edit");

    assert_eq!(
        transport.written(),
        "See <a href=\"https://example.org/plan?a=1&amp;b=2\">the plan</a> today"
    );
}
