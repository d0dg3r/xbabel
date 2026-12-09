use super::*;

#[test]
fn settings_area_navigation_scroll_ownership_is_never() {
    assert_eq!(
        shell_chrome_scroll_ownership(ShellChromeScrollRegion::SettingsAreaNavigation),
        VerticalScrollOwnership::Never,
    );
}

#[test]
fn settings_area_navigation_uses_overflow_hidden_not_scroll_owner() {
    assert!(shell_chrome_overflow_hidden(
        ShellChromeScrollRegion::SettingsAreaNavigation
    ));
}

#[test]
fn settings_master_scroll_ownership_is_own_scrollbar() {
    assert_eq!(
        content_pane_scroll_ownership(ContentPaneScrollRegion::SettingsMaster),
        VerticalScrollOwnership::OwnScrollbar,
    );
}

#[test]
fn settings_detail_scroll_ownership_is_own_scrollbar() {
    assert_eq!(
        content_pane_scroll_ownership(ContentPaneScrollRegion::SettingsDetail),
        VerticalScrollOwnership::OwnScrollbar,
    );
}

#[test]
fn settings_studio_chrome_never_scrolls_but_panes_own_vertical_overflow() {
    assert!(!vertical_scrollbar_owned(shell_chrome_scroll_ownership(
        ShellChromeScrollRegion::SettingsAreaNavigation,
    )));
    assert!(!vertical_scrollbar_owned(shell_chrome_scroll_ownership(
        ShellChromeScrollRegion::StageHeader,
    )));
    assert!(vertical_scrollbar_owned(content_pane_scroll_ownership(
        ContentPaneScrollRegion::SettingsMaster,
    )));
    assert!(vertical_scrollbar_owned(content_pane_scroll_ownership(
        ContentPaneScrollRegion::SettingsDetail,
    )));
}

#[test]
fn settings_shows_one_page_header_in_the_title_step() {
    let headers = settings_page_headers();
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].family, "Inter");
    assert_eq!(headers[0].weight, 600);
    assert_eq!(headers[0].size_px, 20);
    assert_eq!(headers[0].color, SurfaceColor::Opaque(0xF3_F5_F8));
}

#[test]
fn settings_body_is_inter_regular() {
    let body = settings_body();
    assert_eq!(body.family, "Inter");
    assert_eq!(body.weight, 400);
}

#[test]
fn settings_meta_is_inter_regular_smaller_and_muted() {
    let meta = settings_meta();
    assert_eq!(meta.family, "Inter");
    assert_eq!(meta.weight, 400);
    assert_eq!(meta.size_px, 12);
    assert_eq!(settings_body().size_px, 14);
    assert_eq!(meta.color, SurfaceColor::Opaque(0x9B_A3_B0));
    assert_eq!(settings_body().color, SurfaceColor::Opaque(0xF3_F5_F8));
}

#[test]
fn settings_cards_are_one_navy_family_surface() {
    let card = settings_card();
    assert_eq!(card, SurfaceColor::Opaque(0x19_1E_27));
    assert_ne!(card, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_ne!(card, SurfaceColor::Opaque(0x2D_D4_BF));
}

#[test]
fn settings_commit_or_enter_is_the_filled_gold_button() {
    let paint = settings_action(SettingsAction::CommitOrEnter);
    assert_eq!(paint.background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    assert_eq!(paint.text, SurfaceColor::Opaque(0x0A_0C_0F));
}

#[test]
fn other_settings_actions_are_text() {
    let paint = settings_action(SettingsAction::Other);
    assert_eq!(paint.background, None);
    assert_eq!(paint.text, SurfaceColor::Opaque(0xF3_F5_F8));
}

#[test]
fn settings_front_surface_shows_at_most_one_filled_gold_button() {
    let paints = settings_front_actions(&[
        SettingsAction::CommitOrEnter,
        SettingsAction::Other,
        SettingsAction::CommitOrEnter,
    ]);
    assert_eq!(paints[0].background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    assert_eq!(paints[1].background, None);
    assert_eq!(paints[2].background, None);
}

#[test]
fn settings_warning_stays_a_status_color() {
    assert_eq!(
        settings_status(SettingsStatus::Warning),
        SurfaceColor::Opaque(0xE0_9F_3E)
    );
    assert_ne!(
        settings_status(SettingsStatus::Warning),
        SurfaceColor::Opaque(0xD4_A8_4B)
    );
}

#[test]
fn settings_error_stays_a_status_color() {
    assert_eq!(
        settings_status(SettingsStatus::Error),
        SurfaceColor::Opaque(0xE0_5D_5D)
    );
    assert_ne!(
        settings_status(SettingsStatus::Error),
        SurfaceColor::Opaque(0xD4_A8_4B)
    );
}

#[test]
fn selected_settings_choice_is_a_quiet_gold_tint() {
    let paint = settings_choice(NavigationState::Active);
    assert_eq!(paint.background, Some(SurfaceColor::Wash(0xD4A8_4B21)));
    assert_ne!(paint.background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
}

#[test]
fn teal_is_not_a_settings_chrome_role() {
    let teal = SurfaceColor::Opaque(0x14_B8_A6);
    assert!(!settings_chrome().contains(&teal));
    assert!(settings_chrome().contains(&ObsidianElevation::Panel.color()));
    assert!(settings_chrome().contains(&ObsidianText::Muted.color()));
}

#[test]
fn devices_settings_page_is_flat_not_master_detail() {
    assert_eq!(
        settings_page_arrangement(SettingsSurfacePage::Devices),
        SettingsPageArrangement::Flat
    );
    assert_eq!(
        settings_page_arrangement(SettingsSurfacePage::AccountStudio),
        SettingsPageArrangement::MasterDetail
    );
}

#[test]
fn settings_obsidian_surface_uses_panel_nav_elevated_cards_and_hairline_borders() {
    let settings = settings_obsidian_surface();
    assert_eq!(settings.nav_panel_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(settings.detail_canvas_bg, SurfaceColor::Opaque(0x11_14_19));
    assert_eq!(settings.card_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(settings.border_subtle, ObsidianBorder::Subtle.color());
    assert_eq!(settings.border_default, ObsidianBorder::Default.color());
    assert_eq!(settings.active_tint, ObsidianAccent::Tint.color());
    assert_eq!(settings.active_border, ObsidianAccent::Border.color());
}

#[test]
fn settings_switch_paint_uses_champagne_when_enabled_and_obsidian_active_when_disabled() {
    let on = settings_switch_paint(true);
    assert_eq!(on.track_bg, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_eq!(on.thumb_bg, SurfaceColor::Opaque(0x0A_0C_0F));
    assert_eq!(on.border, ObsidianAccent::Champagne.color());

    let off = settings_switch_paint(false);
    assert_eq!(off.track_bg, SurfaceColor::Opaque(0x24_2B_38));
    assert_eq!(off.thumb_bg, SurfaceColor::Opaque(0x9B_A3_B0));
    assert_eq!(off.border, ObsidianBorder::Default.color());
}

#[test]
fn settings_chrome_contains_every_settings_surface_color() {
    let allowed = settings_chrome();
    assert!(allowed.contains(&settings_meta().color));
    assert!(allowed.contains(&settings_body().color));
    for header in settings_page_headers() {
        assert!(allowed.contains(&header.color));
    }
    assert!(allowed.contains(&settings_card()));
    let obsidian = settings_obsidian_surface();
    for color in [
        obsidian.nav_panel_bg,
        obsidian.detail_canvas_bg,
        obsidian.card_bg,
        obsidian.border_subtle,
        obsidian.border_default,
        obsidian.active_tint,
        obsidian.active_border,
    ] {
        assert!(
            allowed.contains(&color),
            "missing {color:?} in settings_chrome"
        );
    }
    for enabled in [false, true] {
        let sw = settings_switch_paint(enabled);
        assert!(allowed.contains(&sw.track_bg));
        assert!(allowed.contains(&sw.thumb_bg));
        assert!(allowed.contains(&sw.border));
    }
    for action in [SettingsAction::CommitOrEnter, SettingsAction::Other] {
        let paint = settings_action(action);
        assert!(allowed.contains(&paint.text));
        if let Some(bg) = paint.background {
            assert!(allowed.contains(&bg));
        }
    }
}

#[test]
fn settings_chrome_contains_the_account_error_banner() {
    let allowed = settings_chrome();
    let warn = status_banner_paint(StatusRole::Warning);
    assert!(
        allowed.contains(&warn.background),
        "account error banner background {warn:?}"
    );
    assert!(allowed.contains(&warn.border));
    assert!(allowed.contains(&warn.text));
}

#[test]
fn settings_card_fills_the_available_width_capped_by_the_today_content_measure() {
    let measure = settings_card_measure();
    assert_eq!(measure.layout, StageLayoutMode::MaxMeasure);
    assert_eq!(measure.max_measure_px, 1080);
    assert_eq!(today_content_measure_px(), 1080);
}
