use super::*;

#[test]
fn shell_geometry_calendar_column_min_width_matches_readability_floor() {
    assert_eq!(shell_geometry().calendar_column_min_width_px, 96);
}

#[test]
fn calendar_has_one_inter_semibold_page_header() {
    let header = calendar_page_header();
    assert_eq!(header.family, "Inter");
    assert_eq!(header.weight, 600);
    assert_eq!(header.color, SurfaceColor::Opaque(0xF3_F5_F8));
}

#[test]
fn calendar_title_step_is_larger_than_the_body() {
    assert_eq!(calendar_page_header().size_px, 20);
    assert_eq!(calendar_body().size_px, 14);
}

#[test]
fn calendar_body_is_inter_regular() {
    let body = calendar_body();
    assert_eq!(body.family, "Inter");
    assert_eq!(body.weight, 400);
    assert_eq!(body.size_px, 14);
    assert_eq!(body.color, SurfaceColor::Opaque(0xF3_F5_F8));
}

#[test]
fn calendar_meta_is_regular_smaller_and_muted() {
    let meta = calendar_meta();
    assert_eq!(meta.family, "Inter");
    assert_eq!(meta.weight, 400);
    assert_eq!(meta.size_px, 12);
    assert_eq!(calendar_body().size_px, 14);
    assert_eq!(meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
}

#[test]
fn calendar_cards_use_the_shared_navy_card_surface() {
    assert_eq!(calendar_card(), SurfaceColor::Opaque(0x19_1E_27));
}

#[test]
fn calendar_commit_or_enter_action_is_filled_gold() {
    let paint = calendar_action(CalendarAction::CommitOrEnter);
    assert_eq!(paint.fill, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    assert_eq!(paint.text, SurfaceColor::Opaque(0x0A_0C_0F));
}

#[test]
fn calendar_secondary_action_is_text_only() {
    let paint = calendar_action(CalendarAction::Secondary);
    assert_eq!(paint.fill, None);
    assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
}

#[test]
fn calendar_front_surface_fills_at_most_one_gold_button() {
    let paints = calendar_front_actions(&[
        CalendarAction::Secondary,
        CalendarAction::CommitOrEnter,
        CalendarAction::CommitOrEnter,
    ]);
    assert_eq!(paints[1].fill, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    assert_eq!(paints[0].fill, None);
    assert_eq!(paints[2].fill, None);
}

#[test]
fn calendar_without_a_commit_action_shows_no_filled_gold() {
    let paints = calendar_front_actions(&[CalendarAction::Secondary, CalendarAction::Secondary]);
    assert_eq!(paints.len(), 2);
    assert!(paints.iter().all(|paint| paint.fill.is_none()));
}

#[test]
fn calendar_source_color_stays_that_source_color() {
    assert_eq!(
        calendar_source_color(0x2D_D4_BF),
        SurfaceColor::Opaque(0x2D_D4_BF)
    );
    assert_eq!(
        calendar_source_color(0x60_A5_FA),
        SurfaceColor::Opaque(0x60_A5_FA)
    );
}

#[test]
fn teal_is_not_a_calendar_chrome_role() {
    let colors: Vec<SurfaceColor> = calendar_chrome().iter().map(|role| role.color()).collect();
    assert_eq!(
        colors,
        vec![
            SurfaceColor::Opaque(0x0A_0C_0F),
            SurfaceColor::Opaque(0x19_1E_27),
            SurfaceColor::Wash(0xD4A8_4B21),
            SurfaceColor::Opaque(0xF3_F5_F8),
            SurfaceColor::Opaque(0x9B_A3_B0),
            SurfaceColor::Opaque(0xD4_A8_4B),
        ]
    );
}

#[test]
fn calendar_source_color_is_not_a_chrome_role() {
    let source = calendar_source_color(0x2D_D4_BF);
    let chrome: Vec<SurfaceColor> = calendar_chrome().iter().map(|role| role.color()).collect();
    assert!(!chrome.contains(&source));
}

#[test]
fn calendar_week_reports_a_seven_day_grid_and_a_gold_today_line() {
    assert_eq!(calendar_week_grid_days(), 7);
    let line = calendar_today_line();
    assert_eq!(line.color, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_eq!(line.fill, None);
    assert_ne!(line.fill, Some(ChromeRole::FilledGold.color()));
    let source = calendar_source_color(0x2D_D4_BF);
    let chrome: Vec<SurfaceColor> = calendar_chrome().iter().map(|role| role.color()).collect();
    assert!(!chrome.contains(&source));
}

#[test]
fn calendar_event_card_preserves_source_color_with_desaturated_fill_and_3px_left_bar() {
    let idle = calendar_event_card(0x2D_D4_BF, false);
    assert_eq!(idle.left_bar_width_px, 3);
    assert_eq!(idle.left_bar_color, SurfaceColor::Opaque(0x2D_D4_BF));
    assert_eq!(idle.fill, SurfaceColor::Wash(0x2DD4_BF24));
    assert_eq!(idle.border, ObsidianBorder::Subtle.color());
    assert_eq!(idle.title_color, SurfaceColor::Opaque(0xF3_F5_F8));
    assert_eq!(idle.time_color, SurfaceColor::Opaque(0x9B_A3_B0));
    assert_eq!(idle.time_font_family, "JetBrains Mono");

    let selected = calendar_event_card(0x2D_D4_BF, true);
    assert_eq!(selected.border, SurfaceColor::Opaque(0xD4_A8_4B));
}

#[test]
fn calendar_obsidian_surface_uses_panel_sidebar_hairline_borders_and_champagne_now_line() {
    let cal = calendar_obsidian_surface();
    assert_eq!(cal.sidebar_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(cal.cell_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(cal.out_of_month_bg, SurfaceColor::Opaque(0x0E1116));
    assert_eq!(cal.grid_border, ObsidianBorder::Subtle.color());
    assert_eq!(cal.card_border, ObsidianBorder::Default.color());
    assert_eq!(cal.now_line_color, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_eq!(cal.now_line_height_px, 2);
    assert_eq!(cal.mono_font_family, "JetBrains Mono");
}

#[test]
fn calendar_period_steps_use_lucide_chevrons() {
    assert_eq!(
        calendar_step_icon(CalendarStep::Previous),
        LucideIcon::ChevronLeft
    );
    assert_eq!(
        calendar_step_icon(CalendarStep::Next),
        LucideIcon::ChevronRight
    );
}

#[test]
fn every_meeting_platform_has_its_own_logo_mark() {
    use xbabel_core::MeetingPlatform::*;
    let platforms = [
        Teams,
        Jitsi,
        GoogleMeet,
        Zoom,
        NextcloudTalk,
        BigBlueButton,
        Sip,
    ];
    let marks: Vec<MeetingPlatformMark> =
        platforms.into_iter().map(meeting_platform_mark).collect();
    for (index, mark) in marks.iter().enumerate() {
        assert!(!marks[..index].contains(mark), "{mark:?} repeats");
    }
    assert_eq!(
        meeting_platform_mark(Teams),
        MeetingPlatformMark {
            glyph: "T",
            color: SurfaceColor::Opaque(0x50_59_C9),
        }
    );
}
