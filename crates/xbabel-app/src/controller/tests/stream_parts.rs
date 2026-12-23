//! Cards and **CodeBlock**s in the prepared stream (hub-upstream-ui-ports ticket 06).

use super::stream_time::open_group;
use super::*;
use crate::controller::stream_parts::PreparedPart;
use crate::surface::code_syntax_colours;
use xbabel_core::{InterfaceLanguage, MessagePart};

fn card(id: &str, json: &str) -> ChatLine {
    let mut line = ChatLine::plain(id, "");
    line.parts = vec![MessagePart::AdaptiveCard {
        card_id: "c".into(),
        content_json: json.into(),
    }];
    line
}

fn code(id: &str, source: &str) -> ChatLine {
    let mut line = ChatLine::plain(id, "see");
    line.parts = vec![MessagePart::CodeBlock {
        source: source.into(),
        language: Some("rust".into()),
    }];
    line
}

const REPORT: &str = r#"{"body":[{"text":"Build"},{"facts":[{"title":"Step","value":"ok"}]}]}"#;

/// The prepared parts of each message of the open stream.
fn prepared(hub: &HubController) -> Vec<Arc<[PreparedPart]>> {
    let stream = hub.prepared_stream().expect("stream");
    stream.messages.into_iter().map(|m| m.prepared).collect()
}

fn lines_of(part: &PreparedPart) -> Vec<&str> {
    match part {
        PreparedPart::Card(lines) => lines.iter().map(|line| &**line).collect(),
        other => panic!("no card with text: {other:?}"),
    }
}

fn shown_lines(hub: &mut HubController) -> &mut Vec<ChatLine> {
    &mut hub.open_thread.as_mut().expect("open").lines
}

#[test]
fn a_card_carries_the_lines_its_json_gives_and_code_its_colours() {
    let hub = open_group(vec![card("1", REPORT), code("2", "fn a() {\n}")]);
    let parts = prepared(&hub);
    assert_eq!(lines_of(&parts[0][0]), ["Build", "Step: ok"]);
    assert_eq!(
        parts[1][0],
        PreparedPart::Code {
            source: "fn a() {\n}".into(),
            colours: code_syntax_colours("fn a() {\n}", Some("rust")),
        }
    );
}

#[test]
fn preparing_the_unchanged_stream_again_reads_no_card_and_no_code_again() {
    let hub = open_group(vec![card("1", REPORT), code("2", "let a = 1;")]);
    for (first, second) in prepared(&hub).iter().zip(prepared(&hub)) {
        assert!(Arc::ptr_eq(first, &second));
    }
}

#[test]
fn an_edited_card_and_a_new_message_show_their_content() {
    let mut hub = open_group(vec![card("1", REPORT), code("2", "let a = 1;")]);
    let before = prepared(&hub);
    shown_lines(&mut hub)[0] = card("1", r#"{"text":"Build failed"}"#);
    shown_lines(&mut hub).push(card("3", r#"{"text":"New"}"#));
    let after = prepared(&hub);
    assert_eq!(lines_of(&after[0][0]), ["Build failed"]);
    assert_eq!(lines_of(&after[2][0]), ["New"]);
    assert!(Arc::ptr_eq(&before[1], &after[1]), "the code stays read");
}

#[test]
fn edited_code_shows_its_new_source() {
    let mut hub = open_group(vec![code("1", "let a = 1;")]);
    prepared(&hub);
    shown_lines(&mut hub)[0] = code("1", "let b = 22;");
    match &prepared(&hub)[0][0] {
        PreparedPart::Code { source, .. } => assert_eq!(&**source, "let b = 22;"),
        other => panic!("no code: {other:?}"),
    }
}

#[test]
fn a_card_without_text_shows_its_stand_in_in_the_interface_language() {
    let mut hub = open_group(vec![card("1", "{}"), card("2", "no json")]);
    for (language, word) in [
        (InterfaceLanguage::German, "Karte"),
        (InterfaceLanguage::English, "Card"),
    ] {
        hub.set_interface_language(language).expect("language");
        for parts in prepared(&hub) {
            assert_eq!(parts[0], PreparedPart::CardWithoutText(word.into()));
        }
    }
}

#[test]
fn the_stream_reads_no_card_and_colours_no_code_while_painting() {
    let paint = concat!(
        include_str!("../../ui_calendar/chat_thread.rs"),
        include_str!("../../ui_calendar/mod.rs"),
    );
    let code_text = include_str!("../../ui_calendar/code_text.rs");
    let (code_paint, _) = code_text.split_once("#[cfg(test)]").expect("its tests");
    assert!(!code_paint.contains("code_syntax_"));
    assert!(!paint.contains("summarize_adaptive_card"));
    assert!(!paint.contains("content_json"));
    assert!(!paint.contains("code_syntax_"));
}
