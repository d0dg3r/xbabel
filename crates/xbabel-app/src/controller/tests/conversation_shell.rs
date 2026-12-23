//! The open **Conversation** shell draws the sentences the Hub catalog hands it.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const CHAT_THREAD: &str = include_str!("../../ui_calendar/chat_thread.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn stream_shell_draws_the_hub_fallback_for_an_adaptive_card_without_summary() {
    assert!(calls(
        CHAT_THREAD,
        "let PreparedPart::CardWithoutText(word) = prepared_part {
            card_box = card_box.child(Self::shell_text(meta, word"
    ));
}
