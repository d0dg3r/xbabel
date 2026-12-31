use super::*;
use xbabel_core::ContextKind;

#[test]
fn today_page_header_is_inter_semibold() {
    let header = today_page_header();
    assert_eq!(header.family, "Inter");
    assert_eq!(header.weight, 600);
}

#[test]
fn today_body_is_inter_regular() {
    let body = type_step(TypeStep::Body);
    assert_eq!(body.family, "Inter");
    assert_eq!(body.weight, 400);
}

#[test]
fn today_meta_is_inter_regular_smaller_and_muted() {
    let meta = type_step(TypeStep::Meta);
    assert_eq!(meta.family, "Inter");
    assert_eq!(meta.weight, 400);
    assert_eq!(meta.size_px, 12);
    assert_eq!(meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
    assert!(meta.size_px < type_step(TypeStep::Body).size_px);
}

#[test]
fn today_cards_are_one_navy_surface_step() {
    assert_eq!(today_card(), ChromeRole::Card.color());
    assert_ne!(today_card(), SurfaceColor::Opaque(0xD4_A8_4B));
    assert_ne!(today_card(), SurfaceColor::Opaque(0x2D_D4_BF));
    assert_ne!(today_card(), ChromeRole::Navy.color());
}

#[test]
fn today_commit_action_is_a_filled_gold_button() {
    let paints = today_action_paints(&[TodayAction::CommitOrEnter]);
    assert_eq!(
        paints,
        vec![ActionPaint {
            fill: Some(SurfaceColor::Opaque(0xD4_A8_4B)),
            text: SurfaceColor::Opaque(0x0A_0C_0F),
        }]
    );
}

#[test]
fn today_other_actions_are_text() {
    let paints = today_action_paints(&[TodayAction::Other]);
    assert_eq!(
        paints,
        vec![ActionPaint {
            fill: None,
            text: SurfaceColor::Opaque(0xF3_F5_F8),
        }]
    );
}

#[test]
fn today_without_a_commit_action_has_no_filled_gold() {
    let paints = today_action_paints(&[TodayAction::Other, TodayAction::Other]);
    assert_eq!(
        paints,
        vec![
            ActionPaint {
                fill: None,
                text: SurfaceColor::Opaque(0xF3_F5_F8),
            },
            ActionPaint {
                fill: None,
                text: SurfaceColor::Opaque(0xF3_F5_F8),
            },
        ]
    );
}

#[test]
fn today_shows_at_most_one_filled_gold_button() {
    let paints = today_action_paints(&[
        TodayAction::CommitOrEnter,
        TodayAction::Other,
        TodayAction::CommitOrEnter,
    ]);
    assert_eq!(
        paints,
        vec![
            ActionPaint {
                fill: Some(SurfaceColor::Opaque(0xD4_A8_4B)),
                text: SurfaceColor::Opaque(0x0A_0C_0F),
            },
            ActionPaint {
                fill: None,
                text: SurfaceColor::Opaque(0xF3_F5_F8),
            },
            ActionPaint {
                fill: None,
                text: SurfaceColor::Opaque(0xF3_F5_F8),
            },
        ]
    );
}

#[test]
fn today_first_glance_is_interrupt_then_agenda_film_then_reply_needed() {
    let arrangement = today_arrangement();
    assert_eq!(
        arrangement.first_glance,
        [TodayRegion::Slot, TodayRegion::Agenda, TodayRegion::Unread]
    );
}

#[test]
fn today_lucide_icons_expose_valid_svgs_and_paths() {
    let today_icons = [
        (LucideIcon::Check, "icons/lucide/check.svg"),
        (LucideIcon::ArrowLeft, "icons/lucide/arrow-left.svg"),
        (LucideIcon::ExternalLink, "icons/lucide/external-link.svg"),
        (LucideIcon::Plus, "icons/lucide/plus.svg"),
    ];
    let all = LucideIcon::all();
    for (icon, expected_path) in today_icons {
        assert!(
            all.contains(&icon),
            "{icon:?} missing from LucideIcon::all()"
        );
        assert_eq!(icon.asset_path(), expected_path);
        let svg = icon.svg_str();
        assert!(!svg.trim().is_empty(), "{icon:?} svg must be non-empty");
        assert!(svg.contains("<svg"), "{icon:?} missing <svg>");
        assert!(
            svg.contains("viewBox=\"0 0 24 24\""),
            "{icon:?} must use 24x24 viewBox"
        );
        assert!(
            svg.contains("stroke=\"currentColor\""),
            "{icon:?} must use currentColor stroke"
        );
        assert!(
            svg.contains("stroke-width=\"1.5\""),
            "{icon:?} must use 1.5px stroke"
        );
    }
}

#[test]
fn today_obsidian_surface_uses_obsidian_cards_hairline_borders_and_3px_agenda_bar() {
    let today = today_obsidian_surface();
    assert_eq!(today.hero_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(today.card_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(today.elevated_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(today.card_border, ObsidianBorder::Subtle.color());
    assert_eq!(today.hero_border, ObsidianBorder::Default.color());
    assert_eq!(today.agenda_bar_width_px, 3);
    assert_eq!(today.time_font_family, "JetBrains Mono");
}

#[test]
fn today_hero_slot_surface_uses_compact_empty_height_and_obsidian_state_roles() {
    let slot = today_hero_slot_surface();
    assert_eq!(slot.empty_height_px, 44);
    assert_eq!(slot.empty_bg, ObsidianElevation::Panel.color());
    assert_eq!(slot.empty_border, ObsidianBorder::Subtle.color());
    assert_eq!(slot.empty_check_color, PresenceStatusRole::Online.color());
    assert_eq!(slot.event_bg, ObsidianElevation::Elevated.color());
    assert_eq!(slot.event_border, ObsidianAccent::Border.color());
    assert_eq!(slot.event_badge_bg, ObsidianAccent::Tint.color());
    assert_eq!(slot.event_badge_text, ObsidianAccent::Champagne.color());
    assert_eq!(slot.live_bg, topbar_live_pill_surface().active_bg);
    assert_eq!(slot.live_border, topbar_live_pill_surface().active_border);
    assert_eq!(slot.live_dot, PresenceStatusRole::Online.color());
    assert_eq!(slot.danger_bg, topbar_live_pill_surface().danger_bg);
    assert_eq!(slot.danger_text, topbar_live_pill_surface().danger_text);
}

#[test]
fn today_agenda_surface_uses_panel_elevated_rows_champagne_now_and_past_opacity() {
    let agenda = today_agenda_surface();
    assert_eq!(agenda.panel_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(agenda.row_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(agenda.row_hover_bg, SurfaceColor::Opaque(0x1E_24_30));
    assert_eq!(agenda.now_bg, ObsidianAccent::SubtleWash.color());
    assert_eq!(agenda.now_border, ObsidianAccent::Border.color());
    assert_eq!(agenda.now_badge_bg, ObsidianAccent::Tint.color());
    assert_eq!(agenda.now_badge_text, ObsidianAccent::Champagne.color());
    assert_eq!(agenda.inspector_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(agenda.inspector_border, ObsidianAccent::Border.color());
    assert_eq!(agenda.past_opacity_percent, 55);
    assert_eq!(agenda.past_hover_opacity_percent, 85);
}

#[test]
fn today_unread_surface_separates_panel_elevated_hover_and_avatar_tokens() {
    let unread = today_unread_surface();
    assert_eq!(unread.panel_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(unread.row_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(unread.row_hover_bg, SurfaceColor::Opaque(0x1E_24_30));
    assert_eq!(unread.avatar_bg, SurfaceColor::Opaque(0x24_2B_38));
    assert_eq!(unread.avatar_border, ObsidianBorder::Default.color());
    assert_eq!(unread.count_pill_text, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_eq!(unread.muted_pill_text, SurfaceColor::Opaque(0x63_6B_78));
}

#[test]
fn today_context_marks_tell_work_from_personal_and_stay_off_the_brand_gold() {
    let work = today_context_mark(ContextKind::Work);
    let personal = today_context_mark(ContextKind::Personal);
    assert_eq!(work.text, SurfaceColor::Opaque(0x78_B7_E6));
    assert_eq!(personal.text, SurfaceColor::Opaque(0xD9_8A_A8));
    assert_ne!(work.bg, personal.bg);
}
