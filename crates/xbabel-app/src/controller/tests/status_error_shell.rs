//! Chats, Calls and the **Call** cockpit draw the status sentence the Hub hands them.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const CHAT_LIST_COLUMN: &str = include_str!("../../ui_calendar/chat_list_column.rs");
const CALLS: &str = include_str!("../../ui_calendar/calls.rs");
const COCKPIT_WIDGETS: &str = include_str!("../../ui_call_cockpit/widgets.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

fn draws_the_hub_status_sentence(source: &str) -> bool {
    calls(
        source,
        ".children(self.hub.shown_status_error().map(|sentence| {",
    ) && calls(source, ".child(sentence) }))")
}

#[test]
fn chat_list_shell_draws_the_hub_status_sentence() {
    assert!(draws_the_hub_status_sentence(CHAT_LIST_COLUMN));
}

#[test]
fn calls_shell_draws_the_hub_status_sentence() {
    assert!(draws_the_hub_status_sentence(CALLS));
}

#[test]
fn call_cockpit_shell_draws_the_hub_status_sentence() {
    assert!(draws_the_hub_status_sentence(COCKPIT_WIDGETS));
}
