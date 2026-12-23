//! Editing and sending Slack text: what goes over the wire, and what an edit may replace.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use xbabel_core::{AccountId, ChatProvider};
use xbabel_slack::SlackHttpChatProvider;

/// A Slack Web API that answers each request from `answer` and keeps what it was asked.
fn serve(answer: impl Fn(&str) -> String + Send + 'static) -> (String, Arc<Mutex<Vec<String>>>) {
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
            let payload = answer(&request);
            seen.lock().expect("requests").push(request);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (base, requests)
}

fn provider(base: String) -> SlackHttpChatProvider {
    SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base)
}

/// The decoded form fields of the one request to `method`.
fn form_of(requests: &Mutex<Vec<String>>, method: &str) -> Vec<(String, String)> {
    let requests = requests.lock().expect("requests");
    let request = requests
        .iter()
        .find(|request| request.starts_with(&format!("POST /{method} ")))
        .unwrap_or_else(|| panic!("no {method} request"));
    let body = request.split("\r\n\r\n").nth(1).expect("body");
    url::form_urlencoded::parse(body.as_bytes())
        .into_owned()
        .collect()
}

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn an_edit_sends_chat_update_with_the_text_escaped() {
    let (base, requests) = serve(|_| r#"{"ok":true}"#.into());
    provider(base)
        .edit_message("D1", "1700000000.000100", "a < b && <!channel> > c")
        .expect("edit");
    assert_eq!(
        form_of(&requests, "chat.update"),
        fields(&[
            ("channel", "D1"),
            ("ts", "1700000000.000100"),
            ("text", "a &lt; b &amp;&amp; &lt;!channel&gt; &gt; c"),
            ("parse", "none"),
        ])
    );
}

#[test]
fn a_sent_text_is_escaped_so_a_typed_channel_mention_notifies_nobody() {
    let (base, requests) = serve(|_| r#"{"ok":true}"#.into());
    provider(base)
        .send_text("D1", "<!channel> a & b")
        .expect("send");
    assert_eq!(
        form_of(&requests, "chat.postMessage"),
        fields(&[("channel", "D1"), ("text", "&lt;!channel&gt; a &amp; b")])
    );
}

/// The lines of one history page holding `messages`, a JSON array body.
fn history(messages: &str) -> Vec<xbabel_core::ChatLine> {
    let page = format!(r#"{{"ok":true,"messages":[{messages}]}}"#);
    let (base, _) = serve(move |_| page.clone());
    provider(base).latest_messages("D1").expect("history")
}

#[test]
fn a_message_slack_marks_as_edited_carries_the_edited_mark() {
    let lines = history(
        r#"{"ts":"2.0","text":"new","edited":{"user":"U1","ts":"3.0"}},{"ts":"1.0","text":"old"}"#,
    );
    let marks: Vec<_> = lines
        .iter()
        .map(|line| (line.body.as_str(), line.edited))
        .collect();
    assert_eq!(marks, [("old", false), ("new", true)]);
}

/// Whether the one history message with these JSON fields refuses an edit.
fn locked(fields: &str) -> bool {
    history(&format!(r#"{{"ts":"1.0",{fields}}}"#))[0].edit_locked
}

#[test]
fn a_group_channel_or_broadcast_mention_locks_the_edit() {
    for text in [
        "<!here> now",
        "<!subteam^S1|@crew> now",
        "see <#C1>",
        "<!channel>",
    ] {
        assert!(locked(&format!(r#""text":"{text}""#)), "{text}");
    }
}

#[test]
fn a_bare_link_and_typed_angle_brackets_stay_editable() {
    let fields = r#""text":"a &lt; b &amp; see <https://example.com/a?x=1&amp;y=2>""#;
    assert!(!locked(fields));
}

#[test]
fn a_code_fence_locks_the_edit_because_the_shown_words_leave_it_out() {
    assert!(locked(r#""text":"look ```let a = 1;``` here""#));
}

#[test]
fn a_file_without_words_locks_the_edit() {
    assert!(locked(r#""text":"","files":[{"id":"F1"}]"#));
}

#[test]
fn blocks_that_are_not_typed_words_lock_the_edit() {
    let app_posted = r#""text":"Poll","blocks":[{"type":"section"},{"type":"actions"}]"#;
    assert!(locked(app_posted));
    let typed = r#""text":"hi","blocks":[{"type":"rich_text","elements":[]}]"#;
    assert!(!locked(typed));
}

#[test]
fn a_delete_sends_chat_delete_with_channel_and_ts() {
    let (base, requests) = serve(|_| r#"{"ok":true}"#.into());
    provider(base)
        .soft_delete_message("D1", "1700000000.000100")
        .expect("delete");
    assert_eq!(
        form_of(&requests, "chat.delete"),
        fields(&[("channel", "D1"), ("ts", "1700000000.000100")])
    );
}
