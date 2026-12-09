use super::*;

#[test]
fn shell_geometry_rail_width_matches_variant_b_spike() {
    assert_eq!(shell_geometry().rail_width_px, 220);
}

#[test]
fn shell_geometry_inspector_width_matches_variant_b_spike() {
    assert_eq!(shell_geometry().inspector_width_px, 300);
}

#[test]
fn shell_geometry_content_max_measure_matches_variant_b_spike() {
    assert_eq!(shell_geometry().content_max_measure_px, 920);
}

#[test]
fn shell_geometry_pad_and_gap_match_variant_b_spike() {
    let geometry = shell_geometry();
    assert_eq!(geometry.pad_px, 18);
    assert_eq!(geometry.gap_px, 14);
}

#[test]
fn shell_geometry_px_matches_direct_gpui_conversion() {
    let gap = shell_geometry().gap_px;
    assert_eq!(
        format!("{:?}", shell_geometry_px(gap)),
        format!("{:?}", gpui_kit::px(f32::from(gap))),
    );
}

#[test]
fn shell_stage_uses_fill_layout_mode() {
    assert_eq!(
        stage_layout_mode(HubStageSurface::Shell),
        StageLayoutMode::Fill
    );
}

#[test]
fn palette_header_keeps_a_sixteen_px_gap_between_title_and_key_hint() {
    assert_eq!(palette_header().title_key_hint_gap_px, 16);
}

#[test]
fn palette_header_key_hint_is_the_part_that_truncates() {
    assert_eq!(palette_header().truncates, PaletteHeaderPart::KeyHint);
}
