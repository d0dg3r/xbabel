//! The **Settings** page shell files draw the controls and view data the Hub hands them.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const PAGES: &str = include_str!("../../ui_settings/pages.rs");
const SWITCH: &str = include_str!("../../ui_calendar/switch.rs");
const STUDIO: &str = include_str!("../../ui_settings/studio.rs");
const STUDIO_CARDS: &str = include_str!("../../ui_settings/studio_cards.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn on_off_rows_on_the_settings_pages_draw_the_shared_switch() {
    assert!(calls(PAGES, "self.obsidian_switch((id, 0usize), enabled,"));
}

#[test]
fn transcription_per_account_rows_draw_the_shared_switch() {
    assert!(calls(
        PAGES,
        "self.obsidian_switch((\"transcription-account\", index), allowed,"
    ));
}

#[test]
fn babelfish_opt_in_draws_the_shared_switch() {
    assert!(calls(
        STUDIO_CARDS,
        "self.obsidian_switch(\"babelfish-toggle\", babelfish_enabled,"
    ));
}

#[test]
fn connected_chat_accounts_draw_the_shared_switch() {
    assert!(calls(
        STUDIO,
        "self.obsidian_switch((\"chat-toggle\", idx), enabled,"
    ));
}

#[test]
fn shared_switch_draws_its_focus_ring_under_keyboard_focus() {
    assert!(calls(
        SWITCH,
        "surface::switch_paint(state, surface::ControlInteraction::Focus)"
    ));
    assert!(calls(SWITCH, ".focus_visible(move |s|"));
}
