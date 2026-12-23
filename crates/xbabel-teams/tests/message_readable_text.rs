//! How an Org or Personal message reads as plain text: line breaks and link addresses.
//! Fake transports only.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{
    AccountId, ChatAction, ChatLine, ChatProvider, ContextKind, ConversationKind,
    ConversationSummary, MessageLink,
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

async fn org_line(content: &str) -> ChatLine {
    let transport = history(content);
    latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("Org history")
        .remove(0)
}

async fn personal_line(content: &str) -> ChatLine {
    let transport = history(content);
    latest_personal_messages(&transport, "19:joe_me@unq.gbl.spaces")
        .await
        .expect("Personal history")
        .remove(0)
}

async fn org_body(content: &str) -> String {
    org_line(content).await.body
}

async fn personal_body(content: &str) -> String {
    personal_line(content).await.body
}

/// Each link of `line`: the words it covers and where it leads.
fn linked(line: &ChatLine) -> Vec<(&str, &str)> {
    line.links
        .iter()
        .map(|link| (&line.body[link.range.clone()], link.target.as_str()))
        .collect()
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
async fn a_labelled_web_link_shows_its_label_and_carries_the_target() {
    let content = "<p>Grüße 👋</p>\n<p>See  <a href=\"https://example.org/plan?a=1&amp;b=2\" title=\"plan\"> die &nbsp;Übersicht </a>.</p>";

    for line in [org_line(content).await, personal_line(content).await] {
        assert_eq!(line.body, "Grüße 👋\nSee die Übersicht .");
        assert_eq!(
            linked(&line),
            vec![("die Übersicht", "https://example.org/plan?a=1&b=2")]
        );
    }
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
    let transport = Recorded::answering(vec![read_answer("<p>One</p>"), json!({})]);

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
    let transport = Recorded::answering(vec![read_answer(original), json!({})]);

    // What the composer was given, with a word added.
    edit(&transport, "See the plan today").await.expect("edit");

    assert_eq!(
        transport.written(),
        "See <a href=\"https://example.org/plan?a=1&amp;b=2\">the plan</a> today"
    );
}

fn read_answer(content: &str) -> Value {
    json!({ "id": "1", "content": content, "messagetype": "RichText/Html" })
}

async fn edit(transport: &Recorded, text: &str) -> Result<(), xbabel_core::ProviderError> {
    edit_org_message(transport, "19:ada_me@unq.gbl.spaces", "1", text, "emea").await
}

/// What an edit of `original` to `text` writes.
async fn written_after(original: &str, text: &str) -> Value {
    let transport = Recorded::answering(vec![read_answer(original), json!({})]);
    edit(&transport, text).await.expect("edit");
    transport.written()
}

#[tokio::test]
async fn a_label_left_alone_between_two_changes_stays_its_own_link() {
    let original = "<p>Plan 👋: <a href=\"https://example.org/ü\">Übersicht</a> ist da</p>";

    assert_eq!(
        written_after(original, "Neu! Plan 👋: Übersicht ist fertig").await,
        "Neu! Plan 👋: <a href=\"https://example.org/ü\">Übersicht</a> ist fertig"
    );
}

#[tokio::test]
async fn the_link_stays_on_the_one_of_two_equal_words_that_had_it() {
    let original = "<p>plan or <a href=\"https://example.org/plan\">plan</a></p>";

    assert_eq!(
        written_after(original, "A plan or plan!").await,
        "A plan or <a href=\"https://example.org/plan\">plan</a>!"
    );
}

#[tokio::test]
async fn a_changed_or_removed_label_leaves_no_link_behind() {
    let original = "<p>here: <a href=\"https://example.org/a\">plan</a></p>";

    assert_eq!(written_after(original, "here: plans").await, "here: plans");
    let original = "<p>plan, see <a href=\"https://example.org/a\">plan</a></p>";
    assert_eq!(written_after(original, "plan, see").await, "plan, see");
}

#[tokio::test]
async fn a_labelled_mail_link_stays_a_link_and_keeps_no_brackets() {
    let original = "<p><a href=\"mailto:ada@example.org\">Ada</a></p>";

    assert_eq!(
        written_after(original, "Ada (ada@example.org)").await,
        "<a href=\"mailto:ada@example.org\">Ada</a>"
    );
}

#[tokio::test]
async fn an_edit_writes_nothing_when_the_message_cannot_be_read() {
    let transport = Recorded::answering(vec![json!({ "errorCode": 500 })]);

    let error = edit(&transport, "changed").await.expect_err("unread");

    assert_eq!(
        error.to_string(),
        "Nachricht nicht gelesen, nichts geschrieben"
    );
    let requests = transport.requests.lock().expect("requests");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].body, None);
}

#[test]
fn an_edit_shown_before_the_reload_keeps_each_link_on_its_words() {
    let chat_id = "19:ada_me@unq.gbl.spaces";
    let mut line = ChatLine::plain("1", "See the plan");
    line.links.push(MessageLink {
        range: 4..12,
        target: "https://example.org/plan".into(),
    });
    let lines = vec![line];
    let mut chat = TeamsOrgLibraryChat::connected(AccountId("work".into()), Vec::new())
        .with_conversation_messages(chat_id, lines, 1);

    chat.begin_chat_action(ChatAction::EditMessage {
        conversation_id: chat_id.into(),
        message_id: "1".into(),
        text: "Übrigens 👋 See the plan".into(),
    })
    .expect("started");
    chat.take_finished_chat_actions();

    let shown = chat.latest_messages(chat_id).expect("lines");
    assert_eq!(
        linked(&shown[0]),
        vec![("the plan", "https://example.org/plan")]
    );
}

#[tokio::test]
async fn links_stay_on_their_words_when_a_code_block_is_lifted_out() {
    let content = "<pre><code>ä👋</code></pre><p>siehe <a href=\"https://example.org/a\">Übersicht</a> 👋</p>";

    let line = org_line(content).await;

    assert_eq!(line.parts.len(), 1);
    assert_eq!(linked(&line), vec![("Übersicht", "https://example.org/a")]);
}

#[tokio::test]
async fn a_labelled_link_that_is_no_web_address_keeps_it_in_brackets_and_names_it() {
    let content = "<p><a href=\"file:///tmp/a\">https://good.example.org</a></p>";

    let line = org_line(content).await;

    assert_eq!(line.body, "https://good.example.org (file:///tmp/a)");
    assert_eq!(
        linked(&line),
        vec![("https://good.example.org", "file:///tmp/a")]
    );
}

#[tokio::test]
async fn a_web_label_inside_the_address_of_a_mail_link_gets_no_link_there() {
    let original = "<p><a href=\"https://example.com\">example.com</a> oder <a href=\"mailto:info@example.com\">Mail</a></p>";

    assert_eq!(
        written_after(original, "Mail (info@example.com) oder example.com").await,
        "<a href=\"mailto:info@example.com\">Mail</a> oder <a href=\"https://example.com\">example.com</a>"
    );
}

#[tokio::test]
async fn an_equal_word_with_other_neighbours_gets_no_link() {
    let original = "<p>Alt: <a href=\"https://a.example.org\">hier</a>. Neu: <a href=\"https://b.example.org\">hier</a>.</p>";

    assert_eq!(
        written_after(original, "Neu: hier. Archiv: hier.").await,
        "Neu: hier. Archiv: hier."
    );
}

#[tokio::test]
async fn headings_and_table_rows_each_start_a_new_line() {
    let content = "<h1>Plan</h1><h6>Week</h6>Intro<table><tr><td>Mon</td><td>Ada</td></tr><tr><td>Tue</td></tr></table>";

    assert_eq!(org_body(content).await, "Plan\nWeek\nIntro\nMon Ada\nTue");
}

#[tokio::test]
async fn a_message_without_tags_is_decoded_and_keeps_its_line_breaks() {
    let content = "https://example.org/?a=1&amp;b=2\nx &lt; y";

    let shown = "https://example.org/?a=1&b=2\nx < y";
    assert_eq!(org_body(content).await, shown);
    assert_eq!(personal_body(content).await, shown);
}

#[tokio::test]
async fn an_edit_of_a_message_without_tags_escapes_it_once() {
    let original = "https://example.org/?a=1&amp;b=2";

    assert_eq!(
        written_after(original, "https://example.org/?a=1&b=2 now").await,
        "https://example.org/?a=1&amp;b=2 now"
    );
}

#[tokio::test]
async fn a_plain_text_message_reads_as_written() {
    let written = "<b> stays &amp; so does this";
    let transport = OneAnswer(json!({
        "messages": [{ "id": "1", "content": written, "messagetype": "Text" }],
        "_metadata": {}
    }));

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("Org history");

    assert_eq!(lines[0].body, written);
}

#[tokio::test]
async fn the_latest_line_of_a_message_without_tags_is_decoded() {
    let transport = OneAnswer(json!({
        "conversations": [{
            "id": "19:ada_me@unq.gbl.spaces",
            "threadProperties": { "topic": "Plan", "threadType": "chat" },
            "lastMessage": { "messagetype": "RichText/Html", "content": "a &amp; b" }
        }],
        "_metadata": {}
    }));

    let rows = list_org_conversations(&transport, &AccountId("work".into()), "emea")
        .await
        .expect("Org list");

    assert_eq!(rows[0].latest_line, "a & b");
}

#[tokio::test]
async fn inline_word_elements_add_no_space() {
    for (content, shown) in [
        ("<p><strong>Achtung</strong>: um 9</p>", "Achtung: um 9"),
        ("<p>un<em>glaub</em>lich</p>", "unglaublich"),
        ("<p>H<sub>2</sub>O, m<sup>2</sup></p>", "H2O, m2"),
        (
            "Hi<span><img itemtype=\"http://schema.skype.com/Emoji\" alt=\"🙂\"></span>!",
            "Hi🙂!",
        ),
    ] {
        assert_eq!(org_body(content).await, shown, "{content}");
    }
}

#[tokio::test]
async fn table_cells_and_unknown_elements_still_separate_words() {
    let content = "<table><tr><th>Day</th><td>Mon</td></tr></table><p>a<custom></custom>b</p>";

    assert_eq!(org_body(content).await, "Day Mon\na b");
}

#[tokio::test]
async fn an_edit_of_a_formatted_word_writes_the_words_as_they_were() {
    let original = "<p><strong>Achtung</strong>: um 9</p>";

    assert_eq!(
        written_after(original, &org_body(original).await).await,
        "Achtung: um 9"
    );
}

#[tokio::test]
async fn the_latest_line_adds_no_space_beside_a_formatted_word() {
    let transport = OneAnswer(json!({
        "conversations": [{
            "id": "19:ada_me@unq.gbl.spaces",
            "threadProperties": { "topic": "Plan", "threadType": "chat" },
            "lastMessage": { "messagetype": "RichText/Html", "content": "<p><b>Neu</b>, bitte</p>" }
        }],
        "_metadata": {}
    }));

    let rows = list_org_conversations(&transport, &AccountId("work".into()), "emea")
        .await
        .expect("Org list");

    assert_eq!(rows[0].latest_line, "Neu, bitte");
}

#[tokio::test]
async fn a_closing_angle_bracket_inside_a_quoted_attribute_does_not_end_the_tag() {
    for content in [
        "<p><a title=\"a > b\" href=\"https://a.example.org\">hier</a> x</p>",
        "<p><a title='a > \"b' href='https://a.example.org'>hier</a> x</p>",
    ] {
        let line = org_line(content).await;

        assert_eq!(line.body, "hier x", "{content}");
        assert_eq!(linked(&line), vec![("hier", "https://a.example.org")]);
    }
}
