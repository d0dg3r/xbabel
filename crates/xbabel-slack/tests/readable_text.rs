//! Slack markup as it reads in an open **Conversation**: names, link labels, plain characters.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use xbabel_core::{AccountId, ChatLine, ChatProvider, MessagePart};
use xbabel_slack::SlackHttpChatProvider;

/// Mock Slack with one Direct whose history holds `texts`, newest first.
fn serve(texts: &[&str]) -> (SlackHttpChatProvider, Arc<Mutex<Vec<String>>>) {
    let messages: Vec<serde_json::Value> = texts
        .iter()
        .enumerate()
        .map(|(index, text)| {
            serde_json::json!({
                "ts": format!("{}.000100", 1_700_000_000 + texts.len() - index),
                "user": "UADA",
                "text": text,
            })
        })
        .collect();
    let history = serde_json::json!({ "ok": true, "messages": messages }).to_string();
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]).into_owned();
            seen.lock().expect("requests").push(request.clone());
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
            } else if request.contains("/users.conversations") {
                r#"{"ok":true,"channels":[
                  {"id":"D1","name":"ada","is_im":true,"is_private":true,"user":"UADA"}
                ]}"#
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[{"id":"UADA","profile":{"display_name":"Ada"}}]}"#
            } else if request.contains("/conversations.history") {
                history.as_str()
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);
    (provider, requests)
}

/// The one line the stream shows for a message Slack sends as `text`.
fn line(text: &str) -> ChatLine {
    let (provider, _) = serve(&[text]);
    provider.list_conversations().expect("list");
    provider.latest_messages("D1").expect("history").remove(0)
}

fn body(text: &str) -> String {
    line(text).body
}

/// Each link of `line`: the words it covers and where it leads.
fn linked(line: &ChatLine) -> Vec<(&str, &str)> {
    line.links
        .iter()
        .map(|link| (&line.body[link.range.clone()], link.target.as_str()))
        .collect()
}

#[test]
fn a_user_mention_shows_the_cached_display_name() {
    assert_eq!(body("hi <@UADA>!"), "hi @Ada!");
}

#[test]
fn an_unknown_user_mention_shows_the_label_slack_sends() {
    assert_eq!(body("hi <@UZED|zed>"), "hi @zed");
}

#[test]
fn an_unknown_user_mention_without_a_label_shows_the_user_id() {
    assert_eq!(body("hi <@UZED>"), "hi @UZED");
}

#[test]
fn a_channel_mention_shows_its_name() {
    assert_eq!(body("see <#C123|ops> and <#C9>"), "see #ops and #C9");
}

#[test]
fn a_user_group_mention_shows_the_group_handle() {
    assert_eq!(body("ask <!subteam^S123|@ops>"), "ask @ops");
}

#[test]
fn broadcast_mentions_show_their_keyword() {
    assert_eq!(
        body("<!here> <!channel> <!everyone|everyone>"),
        "@here @channel @everyone"
    );
}

#[test]
fn a_date_form_shows_the_fallback_slack_sends() {
    assert_eq!(
        body("due <!date^1700000000^{date_short}|Nov 14, 2023>"),
        "due Nov 14, 2023"
    );
}

#[test]
fn a_labelled_web_link_shows_its_label_and_carries_the_target() {
    let line = line("Grüße 👋 <https://example.com/a?x=1&amp;y=2|die Übersicht>.");
    assert_eq!(line.body, "Grüße 👋 die Übersicht.");
    assert_eq!(
        linked(&line),
        vec![("die Übersicht", "https://example.com/a?x=1&y=2")]
    );
}

#[test]
fn a_link_without_a_label_shows_its_address() {
    assert_eq!(
        body("see <https://example.com/a>"),
        "see https://example.com/a"
    );
}

#[test]
fn a_mail_link_shows_the_mail_address() {
    assert_eq!(
        body("write <mailto:ada@example.com|ada@example.com>"),
        "write ada@example.com"
    );
}

#[test]
fn escaped_characters_read_as_typed() {
    let line = line("a &amp; b &lt;c&gt; <https://example.com/?x=1&amp;y=2|Q&amp;A>");
    assert_eq!(line.body, "a & b <c> Q&A");
    assert_eq!(linked(&line), vec![("Q&A", "https://example.com/?x=1&y=2")]);
}

#[test]
fn a_typed_mention_stays_visible_text() {
    assert_eq!(body("type &lt;@U123&gt; to ping"), "type <@U123> to ping");
}

#[test]
fn a_typed_escape_is_decoded_once() {
    assert_eq!(body("&amp;lt; is the escape"), "&lt; is the escape");
}

#[test]
fn a_single_line_code_block_is_decoded_once() {
    let line = line("```a &amp;lt; b &lt;c&gt;```");
    assert_eq!(
        line.parts,
        vec![MessagePart::CodeBlock {
            source: "a &lt; b <c>".into(),
            language: None,
        }]
    );
}

#[test]
fn a_typed_code_tag_stays_visible_text() {
    let line = line("write &lt;code&gt;x&lt;/code&gt; here");
    assert_eq!(line.body, "write <code>x</code> here");
    assert!(line.parts.is_empty());
}

#[test]
fn malformed_brackets_stay_as_text() {
    assert_eq!(
        body("<#ä <@UADA> <@> <> <ü> <!later> <unclosed é"),
        "<#ä @Ada <@> <> <ü> <!later> <unclosed é"
    );
}

#[test]
fn style_marks_stay_as_typed() {
    assert_eq!(body("*bold* _italic_ ~strike~"), "*bold* _italic_ ~strike~");
}

#[test]
fn a_page_of_fifty_lines_sends_no_request_per_message() {
    let texts = ["<@UADA> and <@UZED> in <#C123>"; 50];
    let (provider, requests) = serve(&texts);
    provider.list_conversations().expect("list");
    requests.lock().expect("requests").clear();

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines.len(), 50);
    assert_eq!(lines[49].body, "@Ada and @UZED in #C123");
    let sent = requests.lock().expect("requests").clone();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(sent[0].contains("/conversations.history"));
    assert!(sent[1].contains("/auth.test"));
}

#[test]
fn a_fenced_code_block_reads_as_written() {
    let line = line("```\na &amp;&amp; b\n```");
    assert_eq!(
        line.parts,
        vec![MessagePart::CodeBlock {
            source: "a && b".into(),
            language: None,
        }]
    );
}

#[test]
fn an_empty_label_counts_as_no_label() {
    assert_eq!(
        body("<#C123|> <@UZED|> <!subteam^S123|>"),
        "#C123 @UZED @S123"
    );
}

#[test]
fn a_labelled_link_of_any_scheme_shows_label_and_address() {
    assert_eq!(
        body("<tel:+41790000000|call me> or <slack://x|open>"),
        "call me (+41790000000) or open (slack://x)"
    );
}

#[test]
fn an_unknown_command_shows_the_label_slack_sends() {
    assert_eq!(body("<!foo|the label> <!foo>"), "the label <!foo>");
}

#[test]
fn a_code_block_shows_the_label_of_a_link_only() {
    let line = line("```curl <http://example.com|example.com>```");
    assert_eq!(
        line.parts,
        vec![MessagePart::CodeBlock {
            source: "curl example.com".into(),
            language: None,
        }]
    );
}

#[test]
fn a_link_label_that_is_another_address_leads_to_the_real_target() {
    let line = line("<https://evil.example.net/x|https://good.example.org>");
    assert_eq!(line.body, "https://good.example.org");
    assert_eq!(
        linked(&line),
        vec![("https://good.example.org", "https://evil.example.net/x")]
    );
}

#[test]
fn a_link_that_is_no_web_address_keeps_it_in_brackets_and_names_it_beside_the_text() {
    let line = line("open <file:///tmp/a|https://good.example.org> ```x```");
    assert_eq!(line.body, "open https://good.example.org (file:///tmp/a) ");
    assert_eq!(
        linked(&line),
        vec![("https://good.example.org", "file:///tmp/a")]
    );
}

#[test]
fn links_stay_on_their_words_when_a_code_block_is_lifted_out() {
    let line = line("```ä👋```\nsiehe <https://example.com/a|Übersicht> 👋");
    assert_eq!(linked(&line), vec![("Übersicht", "https://example.com/a")]);
}
