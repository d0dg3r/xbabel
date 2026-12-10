//! The command palette shell draws its header with the geometry `surface` hands it.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const PALETTE: &str = include_str!("../../ui_palette.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn palette_header_shell_keeps_the_surface_gap_between_title_and_key_hint() {
    assert!(calls(PALETTE, "let header = surface::palette_header();"));
    assert!(calls(
        PALETTE,
        ".gap(surface::shell_geometry_px(header.title_key_hint_gap_px))"
    ));
}

#[test]
fn palette_header_shell_truncates_the_key_hint_and_keeps_the_title_whole() {
    assert!(calls(PALETTE, ".when(header.key_hint_truncates, |hint|"));
    assert!(calls(PALETTE, "hint.min_w_0().truncate()"));
    assert!(calls(
        PALETTE,
        ".when(header.key_hint_truncates, |title| title.flex_shrink_0())"
    ));
}

#[test]
fn palette_shell_draws_the_card_at_the_surface_width_and_padding() {
    assert!(calls(
        PALETTE,
        ".w(surface::shell_geometry_px(header.card_width_px))"
    ));
    assert!(calls(
        PALETTE,
        ".p(surface::shell_geometry_px(header.card_pad_px))"
    ));
}

#[test]
fn palette_header_shell_draws_title_and_key_hint_at_the_measured_sizes() {
    assert!(calls(
        PALETTE,
        ".size(surface::shell_geometry_px(header.title_icon_px))"
    ));
    assert!(calls(
        PALETTE,
        ".gap(surface::shell_geometry_px(header.title_icon_gap_px))"
    ));
    assert!(calls(
        PALETTE,
        ".text_size(surface::shell_geometry_px(header.title_text_px"
    ));
    assert!(calls(
        PALETTE,
        ".text_size(surface::shell_geometry_px(header.key_hint_text_px))"
    ));
}

/// The `palette` screen state: the shell takes the pending query once at start and opens
/// the palette with it. Without one, the palette starts closed as before.
#[test]
fn hub_start_opens_the_palette_with_the_pending_query_once() {
    const MAIN: &str = include_str!("../../main.rs");
    let main: String = MAIN.split_whitespace().collect();
    assert!(calls(MAIN, "palette_open: false,"));
    let built = main
        .find("letmutview=Self{")
        .expect("view built in main.rs");
    let open = main
        .find("view.open_pending_palette(window,cx);")
        .expect("main.rs opens the pending palette");
    assert!(built < open);
    assert_eq!(PALETTE.matches("take_pending_palette_query").count(), 1);
    assert!(calls(
        PALETTE,
        "if let Some(query) = self.hub.take_pending_palette_query() {"
    ));
    assert!(calls(PALETTE, "input.set_value(query, window, cx)"));
}
