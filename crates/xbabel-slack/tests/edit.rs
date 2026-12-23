//! Editing and sending Slack text: what goes over the wire, and what an edit may replace.

mod common;

use common::{provider, serve};
use std::sync::Mutex;
use xbabel_core::ChatProvider;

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

/// The `text` field `chat.update` carries for an edit to `typed`.
fn edit_text_sent(typed: &str) -> String {
    let (base, requests) = serve(|_| r#"{"ok":true}"#.into());
    provider(base)
        .edit_message("D1", "1700000000.000100", typed)
        .expect("edit");
    form_of(&requests, "chat.update")
        .into_iter()
        .find_map(|(name, value)| (name == "text").then_some(value))
        .expect("text")
}

#[test]
fn an_edit_keeps_a_bare_address_a_link() {
    assert_eq!(
        edit_text_sent("see https://example.com/a?x=1&y=2"),
        "see <https://example.com/a?x=1&amp;y=2>"
    );
}

#[test]
fn an_edit_leaves_the_sentence_around_an_address_outside_the_link() {
    assert_eq!(
        edit_text_sent("(http://example.com/a). <!channel>"),
        "(<http://example.com/a>). &lt;!channel&gt;"
    );
}

#[test]
fn an_edit_wraps_no_address_that_holds_the_label_separator() {
    assert_eq!(
        edit_text_sent("https://example.com/a|b"),
        "https://example.com/a|b"
    );
}

#[test]
fn a_mail_link_locks_the_edit() {
    assert!(locked(r#""text":"write <mailto:ada@example.com>""#));
}

#[test]
fn a_link_the_edit_could_not_wrap_again_locks_the_edit() {
    assert!(locked(r#""text":"see <https://example.com/a.>""#));
}

#[test]
fn a_message_with_a_file_locks_the_edit() {
    assert!(locked(r#""text":"the plan","files":[{"id":"F1"}]"#));
}

#[test]
fn a_reply_also_sent_to_the_conversation_locks_the_edit_and_may_be_deleted() {
    let line = &history(r#"{"ts":"1.0","text":"yes","subtype":"thread_broadcast"}"#)[0];
    assert!(line.edit_locked);
    assert!(!line.delete_locked);
}

#[test]
fn a_system_notice_locks_edit_and_delete() {
    for subtype in [
        "group_join",
        "channel_join",
        "channel_name",
        "channel_archive",
    ] {
        let line = &history(&format!(
            r#"{{"ts":"1.0","text":"joined","subtype":"{subtype}"}}"#
        ))[0];
        assert!(line.edit_locked && line.delete_locked, "{subtype}");
    }
}

#[test]
fn a_tombstone_is_not_shown() {
    let lines = history(
        r#"{"ts":"2.0","subtype":"tombstone","text":"This message was deleted."},{"ts":"1.0","text":"old"}"#,
    );
    let bodies: Vec<_> = lines.iter().map(|line| line.body.as_str()).collect();
    assert_eq!(bodies, ["old"]);
}
