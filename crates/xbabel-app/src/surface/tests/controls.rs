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
