//! Links in the open stream of the **Hub**: which words open what.

use super::stream_time::open_group;
use super::*;
use crate::controller::stream::PreparedMessage;
use xbabel_core::{InterfaceLanguage, MessageLink, RecordingUrlOpener};

fn message(line: ChatLine) -> PreparedMessage {
    let hub = open_group(vec![line]);
    hub.prepared_stream()
        .expect("prepared stream")
        .messages
        .remove(0)
}

/// Each link of `message`: the words it covers and what a click opens.
fn linked(message: &PreparedMessage) -> Vec<(&str, &str)> {
    message
        .links
        .iter()
        .map(|link| (&message.body[link.range.clone()], link.target.as_str()))
        .collect()
}

/// The links the **Hub** reads in a plain line of any **Provider**.
fn found(body: &str) -> Vec<String> {
    let shown = message(ChatLine::plain("1", body));
    let found = linked(&shown);
    assert!(
        found.iter().all(|(words, target)| words == target),
        "{found:?}"
    );
    found.iter().map(|(words, _)| words.to_string()).collect()
}

#[test]
fn a_bare_web_address_becomes_a_link_without_the_punctuation_behind_it() {
    assert_eq!(
        found("Schau 👋 https://example.org/ä?q=1. Oder HTTP://example.com!"),
        ["https://example.org/ä?q=1", "HTTP://example.com"]
    );
}

/// A plain line whose **Provider** names `words` as a link to `target`.
fn labelled(body: &str, words: &str, target: &str) -> ChatLine {
    let start = body.find(words).expect("words");
    ChatLine {
        links: vec![MessageLink {
            range: start..start + words.len(),
            target: target.into(),
        }],
        ..ChatLine::plain("1", body)
    }
}

#[test]
fn a_label_that_reads_as_another_address_opens_the_real_target() {
    let shown = message(labelled(
        "Grüße: https://good.example.org/a und https://example.com",
        "https://good.example.org/a",
        "https://evil.example.net/x",
    ));

    assert_eq!(
        linked(&shown),
        [
            ("https://good.example.org/a", "https://evil.example.net/x"),
            ("https://example.com", "https://example.com"),
        ]
    );
}

#[test]
fn an_address_that_is_no_web_address_opens_nothing_and_lends_its_words_to_no_other() {
    let shown = message(labelled(
        "https://good.example.org (file:///tmp/a)",
        "https://good.example.org",
        "file:///tmp/a",
    ));

    assert_eq!(linked(&shown), []);
}

#[test]
fn a_closing_bracket_belongs_to_the_address_only_when_the_address_opens_it() {
    assert_eq!(
        found("(siehe https://example.org/a_(b)) [https://example.com/x]»"),
        ["https://example.org/a_(b)", "https://example.com/x"]
    );
}

#[test]
fn what_is_no_web_address_stays_plain_text() {
    assert_eq!(
        found("file:///etc/x mailto:ada@example.org slack://x https:// xhttps://example.org"),
        [""; 0]
    );
}

#[test]
fn an_address_in_a_code_block_is_no_link() {
    let split = xbabel_core::split_message_fenced_blocks(
        "siehe ```\ncurl https://example.com/in-code\n```\nhttps://example.org",
    );
    let shown = message(ChatLine {
        parts: split.code_blocks,
        ..ChatLine::plain("1", split.text)
    });

    assert_eq!(shown.parts.len(), 1);
    assert_eq!(
        linked(&shown),
        [("https://example.org", "https://example.org")]
    );
}

#[test]
fn a_second_paint_takes_the_links_the_first_one_found() {
    let hub = open_group(vec![ChatLine::plain("1", "https://example.org")]);

    let first = hub.prepared_stream().expect("stream").messages.remove(0);
    let second = hub.prepared_stream().expect("stream").messages.remove(0);

    assert!(std::sync::Arc::ptr_eq(&first.links, &second.links));
}

#[test]
fn a_click_opens_the_web_address_with_the_given_opener() {
    let mut hub = open_group(vec![ChatLine::plain("1", "https://example.org")]);
    let opener = RecordingUrlOpener::default();

    hub.open_stream_link("https://example.org/plan", &opener);

    assert_eq!(opener.urls(), ["https://example.org/plan"]);
    assert_eq!(hub.shown_status_error(), None);
}

#[test]
fn anything_but_a_web_address_never_reaches_the_opener() {
    let mut hub = open_group(vec![ChatLine::plain("1", "hi")]);
    let opener = RecordingUrlOpener::default();

    for target in [
        "file:///etc/passwd",
        "mailto:ada@example.org",
        "slack://open",
        "javascript:alert(1)",
    ] {
        hub.open_stream_link(target, &opener);
    }

    assert_eq!(opener.urls(), [""; 0]);
}

/// An opener on a desktop that cannot start a browser.
struct NoBrowser;

impl xbabel_core::UrlOpener for NoBrowser {
    fn open_url(&self, _url: &str) -> Result<(), xbabel_core::ProviderError> {
        Err(xbabel_core::ProviderError::new("xdg-open is missing"))
    }
}

#[test]
fn a_link_that_does_not_open_says_so_on_the_chat_status_line() {
    let mut hub = open_group(vec![ChatLine::plain("1", "hi")]);
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("English");

    hub.open_stream_link("https://example.org", &NoBrowser);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("The link could not be opened in the browser.")
    );
}

#[test]
fn the_stream_paints_each_body_with_its_links_and_opens_them_through_the_web_opener() {
    let shell = include_str!("../../ui_calendar/chat_thread.rs");
    let body = shell
        .split("if !body_text.is_empty()")
        .nth(1)
        .expect("message body")
        .split("if let Some(mark) = item.pending")
        .next()
        .expect("body block");

    assert!(body.contains("linked_text("));
    assert!(body.contains("item.links"));
    assert!(body.contains("hub.open_stream_link(target, &XdgUrlOpener)"));
}

#[test]
fn an_address_ends_at_a_backtick() {
    assert_eq!(
        found("Try `https://example.org/x` now"),
        ["https://example.org/x"]
    );
}

#[test]
fn a_markdown_link_typed_as_text_is_two_addresses() {
    assert_eq!(
        found("[https://example.org](https://example.org)"),
        ["https://example.org", "https://example.org"]
    );
}

#[test]
fn a_very_long_run_of_closing_brackets_is_read_at_once() {
    let body = format!("https://a{}", ")".repeat(400_000));

    assert_eq!(found(&body), ["https://a"]);
}

#[test]
fn the_chat_panel_of_a_call_shows_where_a_link_leads() {
    let panel = include_str!("../../ui_call_cockpit/widgets.rs");

    assert!(panel.contains("&line.body_with_addresses(),"));
}
