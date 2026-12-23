//! The Hub start reads `XBABEL_SCREEN` once and hands it to the Hub.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const MAIN: &str = concat!(
    include_str!("../../main.rs"),
    include_str!("../../hub_services.rs"),
);

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

fn compact(source: &str) -> String {
    source.split_whitespace().collect()
}

#[test]
fn hub_start_hands_xbabel_screen_to_the_hub_once() {
    let read = "std::env::var(\"XBABEL_SCREEN\")";
    assert_eq!(MAIN.matches(read).count(), 1);
    assert!(calls(
        MAIN,
        "let screen = std::env::var(\"XBABEL_SCREEN\").ok();"
    ));
    assert!(calls(
        MAIN,
        "hub.apply_named_screen_state(screen.as_deref());"
    ));
}

/// The dev fixtures join through the same start, before the screen state, and only in a
/// build with the `screenshot-fixtures` feature.
#[test]
fn hub_start_attaches_the_dev_fixtures_before_the_screen_state_only_with_the_feature() {
    let main = compact(MAIN);
    let attach = compact(
        "#[cfg(feature = \"screenshot-fixtures\")]
        hub.attach_dev_fixtures(screen.as_deref(),",
    );
    let apply = compact("hub.apply_named_screen_state(screen.as_deref());");
    assert_eq!(main.matches("attach_dev_fixtures").count(), 1);
    let attach_at = main.find(&attach).expect("feature-gated attach in main.rs");
    let apply_at = main.find(&apply).expect("screen state in main.rs");
    assert!(attach_at < apply_at);
}
