//! Title-bar chrome for the Today loop. Source scans name `main.rs` and the
//! title-bar sibling; whitespace is dropped first so rustfmt line breaks do not matter.

const MAIN: &str = include_str!("../../main.rs");
const TITLEBAR: &str = include_str!("../../shell_titlebar.rs");

fn compact(source: &str) -> String {
    source.split_whitespace().collect()
}

#[test]
fn shell_does_not_paint_the_nine_icon_rail() {
    let main = compact(MAIN);
    assert!(
        !main.contains("self.render_rail(cx)"),
        "main.rs still paints the nine-icon rail"
    );
    assert!(
        !main.contains("fnrender_rail"),
        "main.rs still holds the rail painter"
    );
}

#[test]
fn shell_paints_the_title_bar_today_target() {
    let chrome = compact(&format!("{MAIN}{TITLEBAR}"));
    assert!(
        chrome.contains("title_bar_today_target"),
        "title-bar chrome reads the Today target from the Hub"
    );
    assert!(
        chrome.contains("open_title_bar_today"),
        "title-bar chrome opens Today from the visible target"
    );
    assert!(
        MAIN.contains("shell_titlebar") || MAIN.contains("render_titlebar"),
        "main.rs names the title-bar chrome"
    );
}

#[test]
fn shell_title_bar_overflow_opens_the_browse_jobs() {
    let chrome = compact(TITLEBAR);
    assert!(
        chrome.contains("title_bar_overflow_jobs"),
        "title-bar chrome reads overflow jobs from the Hub"
    );
    assert!(
        chrome.contains("open_title_bar_overflow_job"),
        "title-bar chrome opens a browse job from the overflow"
    );
    assert!(
        chrome.contains("titlebar-overflow"),
        "title-bar chrome paints the overflow control"
    );
}

#[test]
fn shell_title_bar_keeps_the_context_filter_visible() {
    let chrome = compact(TITLEBAR);
    assert!(
        chrome.contains("title_bar_context_filters"),
        "title-bar chrome reads the Context filter from the Hub"
    );
    assert!(chrome.contains("ctx-all"), "title-bar chrome paints All");
    assert!(chrome.contains("ctx-work"), "title-bar chrome paints Work");
    assert!(
        chrome.contains("ctx-pers"),
        "title-bar chrome paints Personal"
    );
    assert!(
        MAIN.contains("render_titlebar"),
        "main.rs still draws the title-bar chrome"
    );
}

#[test]
fn shell_keeps_digit_shortcuts_on_main() {
    let main = compact(MAIN);
    assert!(
        main.contains("switch_section_by_shortcut"),
        "main.rs still wires shortcuts 1-9"
    );
    assert!(
        main.contains("any_text_input_focused"),
        "main.rs still ignores digits while a text input is focused"
    );
}
