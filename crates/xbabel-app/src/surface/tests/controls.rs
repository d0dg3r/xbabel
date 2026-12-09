use super::*;

#[test]
fn switch_track_is_28_by_16_with_a_12px_thumb_inset_2px() {
    let geometry = switch_geometry();
    assert_eq!(geometry.track_width_px, 28);
    assert_eq!(geometry.track_height_px, 16);
    assert_eq!(geometry.thumb_px, 12);
    assert_eq!(geometry.thumb_inset_px, 2);
}

#[test]
fn switch_on_at_rest_fills_the_track_champagne_with_an_ink_thumb() {
    let paint = switch_paint(SwitchState::On, ControlInteraction::Rest);
    assert_eq!(paint.track_bg, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_eq!(paint.thumb_bg, SurfaceColor::Opaque(0x0A_0C_0F));
    assert_eq!(paint.border, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_eq!(paint.focus_ring, None);
}

#[test]
fn switch_hover_lifts_the_on_track_and_the_off_border() {
    let on = switch_paint(SwitchState::On, ControlInteraction::Hover);
    assert_eq!(on.track_bg, SurfaceColor::Opaque(0xE0_B6_5B));
    let off = switch_paint(SwitchState::Off, ControlInteraction::Hover);
    assert_eq!(off.track_bg, SurfaceColor::Opaque(0x24_2B_38));
    assert_eq!(off.border, SurfaceColor::Wash(0xFFFF_FF29));
}

#[test]
fn switch_focus_draws_the_champagne_accent_ring_in_both_states() {
    for state in [SwitchState::On, SwitchState::Off] {
        let paint = switch_paint(state, ControlInteraction::Focus);
        assert_eq!(paint.focus_ring, Some(SurfaceColor::Wash(0xD4A8_4B4D)));
    }
}

#[test]
fn switch_off_at_rest_sits_on_the_active_elevation_with_a_secondary_thumb() {
    let paint = switch_paint(SwitchState::Off, ControlInteraction::Rest);
    assert_eq!(paint.track_bg, SurfaceColor::Opaque(0x24_2B_38));
    assert_eq!(paint.thumb_bg, SurfaceColor::Opaque(0x9B_A3_B0));
    assert_eq!(paint.border, SurfaceColor::Wash(0xFFFF_FF17));
    assert_eq!(paint.focus_ring, None);
}

#[test]
fn segmented_control_is_26px_high_on_a_recessed_track_inset_2px() {
    let geometry = segmented_geometry();
    assert_eq!(geometry.height_px, 26);
    assert_eq!(geometry.track_inset_px, 2);
    assert_eq!(geometry.segment_padding_x_px, 10);
    assert_eq!(geometry.track_radius_px, 7);
    assert_eq!(geometry.segment_radius_px, 5);
    let track = segmented_track_paint();
    assert_eq!(track.background, SurfaceColor::Opaque(0x0E_11_16));
    assert_eq!(track.border, SurfaceColor::Wash(0xFFFF_FF0E));
}

#[test]
fn segmented_active_segment_is_raised_primary_medium_text() {
    let paint = segment_paint(NavigationState::Active);
    assert_eq!(paint.background, Some(SurfaceColor::Opaque(0x24_2B_38)));
    assert_eq!(paint.border, Some(SurfaceColor::Wash(0xFFFF_FF17)));
    assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
    assert_eq!(paint.weight, 500);
}

#[test]
fn segmented_inactive_segment_sits_on_the_track_with_secondary_text_and_a_hover_wash() {
    let paint = segment_paint(NavigationState::Inactive);
    assert_eq!(paint.background, None);
    assert_eq!(paint.border, None);
    assert_eq!(
        paint.hover_background,
        Some(SurfaceColor::Wash(0xFFFF_FF0D))
    );
    assert_eq!(paint.text, SurfaceColor::Opaque(0x9B_A3_B0));
    assert_eq!(paint.weight, 400);
}

#[test]
fn row_card_height_is_54px_with_and_without_a_secondary_line() {
    assert_eq!(row_card_geometry(RowCardLines::NameOnly).height_px, 54);
    assert_eq!(
        row_card_geometry(RowCardLines::NameAndSecondary).height_px,
        54
    );
}

#[test]
fn row_card_avatar_is_34px_inside_the_card_with_a_2px_active_bar() {
    let geometry = row_card_geometry(RowCardLines::NameAndSecondary);
    assert_eq!(geometry.avatar_px, 34);
    assert_eq!(geometry.active_bar_width_px, 2);
    assert_eq!(geometry.padding_x_px, 10);
}

#[test]
fn row_card_active_bar_is_champagne_over_an_accent_border() {
    let paint = row_card_paint(NavigationState::Active);
    assert_eq!(paint.active_bar, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    assert_eq!(paint.border, SurfaceColor::Wash(0xD4A8_4B4D));
}

#[test]
fn row_card_idle_is_an_elevated_card_with_a_hover_wash_and_a_medium_name() {
    let paint = row_card_paint(NavigationState::Inactive);
    assert_eq!(paint.background, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(paint.hover_background, SurfaceColor::Opaque(0x1E_24_30));
    assert_eq!(paint.border, SurfaceColor::Wash(0xFFFF_FF0E));
    assert_eq!(paint.active_bar, None);
    assert_eq!(paint.name_weight, 500);
    assert_eq!(paint.secondary_text, SurfaceColor::Opaque(0x63_6B_78));
}
