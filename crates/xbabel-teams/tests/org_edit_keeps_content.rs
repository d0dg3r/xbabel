//! An edit of an own Org message never silently loses content.
//! Fake transports only — no browser, no tokens on disk.

use std::collections::VecDeque;
use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatLine, ChatProvider, MessagePart};
use xbabel_teams::org_chat::{
    EDIT_WOULD_LOSE_CONTENT, TeamsOrgLibraryChat, edit_org_message, latest_org_messages,
};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

struct Canned {
    answers: Mutex<VecDeque<Value>>,
    requests: Mutex<Vec<Request>>,
}

impl Canned {
    fn answering(answers: Vec<Value>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        }
    }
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

fn html(content: &str) -> Value {
    json!({ "id": "1000", "messagetype": "RichText/Html", "content": content })
}

fn with_property(content: &str, name: &str, value: &str) -> Value {
    let mut message = html(content);
    message["properties"] = json!({ name: value });
    message
}

async fn read(message: Value) -> ChatLine {
    let transport = Canned::answering(vec![json!({ "messages": [message], "_metadata": {} })]);
    let mut lines = latest_org_messages(&transport, ADA, "emea")
        .await
        .expect("latest Org messages");
    lines.remove(0)
}

#[tokio::test]
async fn a_message_with_a_mention_is_edit_locked() {
    let mention =
        "<p><span itemtype=\"http://schema.skype.com/Mention\" itemid=\"0\">Bea</span> hi</p>";

    assert!(read(html(mention)).await.edit_locked);
    let listed = r#"[{"itemid":0,"mri":"8:orgid:bea","displayName":"Bea"}]"#;
    assert!(
        read(with_property("Bea hi", "mentions", listed))
            .await
            .edit_locked
    );
}

#[tokio::test]
async fn an_element_the_words_cannot_carry_locks_the_edit() {
    let elements = [
        "<p>see <img src=\"https://example.com/a.png\" itemtype=\"http://schema.skype.com/AMSImage\"></p>",
        "<img src=\"https://example.com/a.gif\" alt=\"Wave\" itemtype=\"http://schema.skype.com/Giphy\">",
        "<p>numbers</p><table><tbody><tr><td>1</td></tr></tbody></table>",
        "<p>listen</p><video src=\"https://example.com/a.mp4\"></video>",
        "<p>as asked</p><attachment id=\"c0ffee\"></attachment>",
        "<blockquote itemtype=\"http://schema.skype.com/Forward\"><p>old</p></blockquote>",
    ];

    for element in elements {
        assert!(read(html(element)).await.edit_locked, "{element}");
    }
}

#[tokio::test]
async fn a_code_block_locks_the_edit() {
    let fence = json!({
        "id": "1000",
        "messagetype": "Text",
        "content": "run\n```\ncargo test\n```"
    });

    assert!(read(fence).await.edit_locked);
}

const PLAN: &str = r#"[{"fileName":"plan.pdf","objectUrl":"https://example.com/plan.pdf"}]"#;
const VOTE: &str = r#"[{"cardClientId":"c0ffee","content":{"type":"AdaptiveCard"}}]"#;

#[tokio::test]
async fn an_edit_of_a_message_with_a_file_or_card_sends_both_again() {
    for (name, listed) in [("files", PLAN), ("cards", VOTE)] {
        let message = with_property("<p>the plan</p>", name, listed);
        assert!(!read(message.clone()).await.edit_locked, "{name}");

        let body = written_body(message, "the new plan").await;

        assert_eq!(body["content"], "the new plan");
        assert_eq!(body["properties"][name], listed, "{name}");
    }
}

#[tokio::test]
async fn the_mark_of_a_card_beside_the_words_stays_where_it_was() {
    let mark = "<attachment id=\"c0ffee\"></attachment>";
    for (content, edited) in [
        (format!("<p>vote</p>{mark}"), format!("vote now{mark}")),
        (format!("{mark}<p>vote</p>"), format!("{mark}vote now")),
    ] {
        let message = with_property(&content, "cards", VOTE);
        let line = read(message.clone()).await;
        assert!(!line.edit_locked, "{content}");
        assert_eq!(line.own_text.unwrap_or(line.body), "vote");

        assert_eq!(written_body(message, "vote now").await["content"], edited);
    }
    let between = with_property(&format!("<p>a {mark} b</p>"), "cards", VOTE);
    assert!(read(between).await.edit_locked, "a card between the words");
    let unlisted = with_property(
        "<p>a</p><attachment id=\"beef\"></attachment>",
        "cards",
        VOTE,
    );
    assert!(read(unlisted).await.edit_locked, "a mark no card names");
}

#[tokio::test]
async fn formatting_links_and_emojis_leave_the_edit_open() {
    let content = concat!(
        "<p><strong>Morning</strong> <em>all</em><br>",
        "<a href=\"https://example.com\">the plan</a> ",
        "<span title=\"Smile\" class=\"animated-emoticon-20-smile\">",
        "<img itemscope=\"\" itemtype=\"http://schema.skype.com/Emoji\" itemid=\"smile\" ",
        "src=\"https://example.com/smile.png\" alt=\"🙂\"></span></p>",
    );

    let mut message = html(content);
    message["properties"] = json!({ "mentions": "[]", "files": "[]" });

    assert!(!read(message).await.edit_locked);
}

#[tokio::test]
async fn an_emoji_without_a_character_locks_the_edit() {
    let content = concat!(
        "<p>hi <img itemtype=\"http://schema.skype.com/Emoji\" itemid=\"yes\" ",
        "src=\"https://example.com/yes.png\" alt=\"(yes)\"></p>",
    );

    assert!(read(html(content)).await.edit_locked);
}

const QUOTE: &str = concat!(
    "<blockquote itemscope=\"\" itemtype=\"http://schema.skype.com/Reply\" itemid=\"900\">",
    "<strong itemprop=\"mri\" itemid=\"8:orgid:bea\">Bea Example</strong>",
    "<p itemprop=\"preview\">lunch?</p></blockquote>",
);

#[tokio::test]
async fn a_reply_stays_open_and_names_the_users_own_words() {
    let line = read(html(&format!("{QUOTE}\n<p>yes, at noon</p>"))).await;

    assert!(!line.edit_locked);
    assert_eq!(line.own_text.as_deref(), Some("yes, at noon"));
    assert_eq!(line.body, "Bea Example\nlunch?\nyes, at noon");
}

/// What an edit of `message` writes.
async fn written_body(message: Value, words: &str) -> Value {
    let transport = Canned::answering(vec![message.clone(), message, json!({})]);
    edit_org_message(&transport, ADA, "1000", words, "emea")
        .await
        .expect("edit");
    let requests = transport.requests.lock().unwrap();
    requests[2].body.clone().expect("edit body")
}

/// The content an edit of `message` writes.
async fn written(message: Value, words: &str) -> String {
    let body = written_body(message, words).await;
    body["content"].as_str().expect("content").to_owned()
}

#[tokio::test]
async fn an_edit_of_a_reply_writes_the_quote_as_it_was() {
    let reply = format!("{QUOTE}\n<p>yes, at noon</p>");
    assert_eq!(
        written(html(&reply), "yes, at one").await,
        format!("{QUOTE}yes, at one")
    );

    let from_the_hub = "see you<attachment id=\"900\"></attachment>";
    assert_eq!(
        written(html(from_the_hub), "see you soon").await,
        "see you soon<attachment id=\"900\"></attachment>"
    );
}

#[tokio::test]
async fn an_edit_of_a_message_that_holds_more_than_words_writes_nothing() {
    let mention =
        "<p><span itemtype=\"http://schema.skype.com/Mention\" itemid=\"0\">Bea</span> hi</p>";
    let transport = Canned::answering(vec![html(mention), json!({})]);

    let refused = edit_org_message(&transport, ADA, "1000", "Bea hello", "emea")
        .await
        .expect_err("the edit must not be written");

    assert_eq!(refused.message, EDIT_WOULD_LOSE_CONTENT);
    assert_eq!(transport.requests.lock().unwrap().len(), 1, "read only");
}

#[tokio::test]
async fn an_emoji_is_written_back_as_its_character() {
    let content = concat!(
        "<p>done <span title=\"Smile\" class=\"animated-emoticon-20-smile\">",
        "<img itemscope=\"\" itemtype=\"http://schema.skype.com/Emoji\" itemid=\"smile\" ",
        "src=\"https://example.com/smile.png\" alt=\"🙂\"></span></p>",
    );

    assert_eq!(written(html(content), "all done 🙂").await, "all done 🙂");
}

#[test]
fn an_edited_reply_on_the_snapshot_provider_keeps_the_quoted_words() {
    let account = AccountId("teams-org".into());
    let reply = ChatLine {
        own_text: Some("yes, at noon".into()),
        ..ChatLine::plain("1000", "Bea Example\nlunch?\nyes, at noon")
    };
    let mut chat = TeamsOrgLibraryChat::connected(account, Vec::new()).with_conversation_messages(
        ADA,
        vec![reply],
        1000,
    );

    chat.edit_message(ADA, "1000", "yes, at one").expect("edit");

    let lines = chat.latest_messages(ADA).expect("lines");
    assert_eq!(lines[0].body, "Bea Example\nlunch?\nyes, at one");
    assert_eq!(lines[0].own_text.as_deref(), Some("yes, at one"));
}

#[tokio::test]
async fn a_call_event_line_is_edit_locked() {
    let ended = json!({
        "id": "1000",
        "messagetype": "Event/Call",
        "content": "<ended/><partlist><part><duration>42</duration></part></partlist>"
    });

    assert!(read(ended).await.edit_locked);
}

#[tokio::test]
async fn a_message_of_another_type_than_text_or_html_locks_the_edit() {
    for kind in [
        "RichText/Media_Card",
        "RichText/Media_CallRecording",
        "RichText",
        "",
    ] {
        let message = json!({ "id": "1000", "messagetype": kind, "content": "<p>words</p>" });

        assert!(read(message).await.edit_locked, "{kind:?}");
    }
}

#[tokio::test]
async fn a_property_of_an_unknown_form_locks_the_edit() {
    for name in ["files", "cards", "mentions"] {
        for value in [
            json!({ "a": 1 }),
            json!("{\"a\":1}"),
            json!("\"[{\\\"a\\\":1}]\""),
            json!([1]),
            json!("[1]"),
        ] {
            let mut message = html("<p>words</p>");
            message["properties"] = json!({ name: value.clone() });

            assert!(read(message).await.edit_locked, "{name} {value}");
        }
    }
}

#[tokio::test]
async fn an_empty_property_leaves_the_edit_open() {
    for value in [json!(null), json!(""), json!([]), json!("[]")] {
        let mut message = html("<p>words</p>");
        message["properties"] =
            json!({ "files": value.clone(), "cards": value.clone(), "mentions": value.clone() });

        assert!(!read(message).await.edit_locked, "{value}");
    }
}

#[tokio::test]
async fn a_mention_behind_a_quoted_angle_bracket_locks_the_edit() {
    let content = concat!(
        "<p><span title=\"a > b\" itemtype=\"http://schema.skype.com/Mention\" ",
        "itemid=\"0\">Bea</span> hi</p>",
    );

    assert!(read(html(content)).await.edit_locked);
}

#[tokio::test]
async fn a_single_quoted_itemtype_is_recognised() {
    let mention = "<p><span itemtype='http://schema.skype.com/Mention' itemid='0'>Bea</span></p>";
    assert!(read(html(mention)).await.edit_locked);

    let emoji = "<p>hi <img alt='🙂' itemtype='http://schema.skype.com/Emoji'></p>";
    let line = read(html(emoji)).await;
    assert!(!line.edit_locked);
    assert_eq!(line.body, "hi 🙂");

    let gif = "<p><img alt='a > b' itemtype='http://schema.skype.com/Giphy' src='https://example.com/a.gif'></p>";
    assert_eq!(
        read(html(gif)).await.parts,
        vec![MessagePart::Gif {
            url: "https://example.com/a.gif".into(),
            title: "a > b".into(),
        }]
    );
}

#[tokio::test]
async fn a_tag_that_never_ends_locks_the_edit() {
    let content = "<p>see <span title=\"open>the rest</span></p>";

    assert!(read(html(content)).await.edit_locked);
}

#[tokio::test]
async fn an_emoji_whose_alt_holds_letters_locks_the_edit() {
    for alt in ["«Lächeln»", "&#76;ol ☺"] {
        let content =
            format!("<p>hi <img itemtype=\"http://schema.skype.com/Emoji\" alt=\"{alt}\"></p>");

        assert!(read(html(&content)).await.edit_locked, "{alt}");
    }
}

#[tokio::test]
async fn a_keycap_emoji_leaves_the_edit_open() {
    for alt in ["#️⃣", "1️⃣"] {
        let content =
            format!("<p>hi <img itemtype=\"http://schema.skype.com/Emoji\" alt=\"{alt}\"></p>");

        assert!(!read(html(&content)).await.edit_locked, "{alt}");
    }
}

#[tokio::test]
async fn a_link_that_reads_as_no_link_locks_the_edit() {
    for content in [
        "<p><a href=\"www.example.com/a\">plan</a></p>",
        "<p><a href=\"#top\">up</a></p>",
        "<p><a href=\"https://example.org/a\"></a>words</p>",
        "<p><a href=\"https://example.org/a\">open",
    ] {
        assert!(read(html(content)).await.edit_locked, "{content}");
    }
}

#[tokio::test]
async fn a_rule_locks_the_edit() {
    assert!(read(html("<p>above</p><hr><p>below</p>")).await.edit_locked);
}

#[tokio::test]
async fn an_entity_reads_as_its_character() {
    let content = concat!(
        "<p>5&euro; &auml;&ouml;&uuml;&Auml;&Ouml;&Uuml;&szlig; a&ndash;b&mdash;c&hellip; ",
        "&lsquo;x&rsquo; &ldquo;y&rdquo; &bdquo;z&ldquo; &laquo;w&raquo; &apos;v&apos; ",
        "&#8364;&#x20AC;&#x1F642; a&#160;b &amp;euro; R&D;</p>",
    );

    let line = read(html("<p>a &amp; b &euro;</p>")).await;
    assert_eq!(line.body, "a & b €");
    let line = read(html(content)).await;
    assert_eq!(
        line.body,
        "5€ äöüÄÖÜß a–b—c… ‘x’ “y” „z“ «w» 'v' €€🙂 a b &euro; R&D;"
    );
}

#[tokio::test]
async fn a_known_entity_leaves_the_edit_open() {
    let content = "<p>5&euro;&nbsp;&hellip; R&amp;D &amp; co; a & b</p>";

    assert!(!read(html(content)).await.edit_locked);
}

#[tokio::test]
async fn an_unknown_entity_locks_the_edit() {
    for entity in ["&star;", "&#0;", "&#xFDD0;", "&#128;", "&#99999999999;"] {
        let content = format!("<p>a {entity} b</p>");

        assert!(read(html(&content)).await.edit_locked, "{entity}");
    }
}

#[test]
fn an_edit_shown_before_the_reload_keeps_a_quote_the_words_do_not_end() {
    // A fence in the quote and one in the own words were lifted as one **CodeBlock**, so the
    // body does not end with the own words.
    let shown = "Bea Example\nquote a  x";
    let account = AccountId("teams-org".into());
    let reply = ChatLine {
        own_text: Some("own ``` x".into()),
        ..ChatLine::plain("1000", shown)
    };
    let mut chat = TeamsOrgLibraryChat::connected(account, Vec::new()).with_conversation_messages(
        ADA,
        vec![reply],
        1000,
    );

    chat.edit_message(ADA, "1000", "own ``` y").expect("edit");

    let lines = chat.latest_messages(ADA).expect("lines");
    assert_eq!(lines[0].body, shown, "kept until the reload");
    assert_eq!(lines[0].own_text.as_deref(), Some("own ``` y"));
    assert!(lines[0].edited);
}

/// A comment above two forwarded messages, as Teams stores it.
fn forward(comment: &str) -> (Value, String) {
    let quote = |text: &str| {
        format!("<blockquote itemtype=\"http://schema.skype.com/Forward\">{text}</blockquote>")
    };
    let forwarded = format!(
        "{}\n{}",
        quote("<blockquote itemtype=\"http://schema.skype.com/Reply\">a</blockquote><p>b</p>"),
        quote("<table><tr><td>1</td></tr></table>")
    );
    let mut message = html(&format!("{comment}{forwarded}"));
    message["properties"] = json!({
        "originalMessageContext": {"messageId": 42},
        "originalMessageContext1": "{\"messageId\":\"43\"}"
    });
    (message, forwarded)
}

#[tokio::test]
async fn the_comment_of_a_forward_can_be_edited_and_the_forward_stays() {
    let (message, forwarded) = forward("<p>please read</p>");
    let line = read(message.clone()).await;
    assert!(!line.edit_locked);
    assert_eq!(line.own_text.as_deref(), Some("please read"));

    let body = written_body(message, "read this").await;

    assert_eq!(body["content"], format!("read this{forwarded}"));
    assert_eq!(
        body["properties"]["originalMessageContext"]["messageId"],
        42
    );
}

#[tokio::test]
async fn a_forward_whose_comment_holds_more_than_words_stays_locked() {
    let (message, _) = forward("<p>see <img src=\"https://example.com/a.png\"></p>");
    assert!(read(message).await.edit_locked);
}
