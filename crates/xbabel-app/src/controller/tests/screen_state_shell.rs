//! The Hub start reads `XBABEL_SCREEN` once and hands it to the Hub.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const MAIN: &str = include_str!("../../main.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn hub_start_hands_xbabel_screen_to_the_hub_once() {
    let read = "std::env::var(\"XBABEL_SCREEN\")";
    assert_eq!(MAIN.matches(read).count(), 1);
    assert!(calls(
        MAIN,
        "hub.apply_named_screen_state(std::env::var(\"XBABEL_SCREEN\").ok().as_deref());"
    ));
}
