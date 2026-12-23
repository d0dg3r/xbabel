use super::*;

#[test]
fn shell_geometry_calls_side_width_matches_variant_b_spike() {
    assert_eq!(shell_geometry().calls_side_width_px, 340);
}

#[test]
fn calls_idle_stage_uses_fill_layout_mode() {
    assert_eq!(
        stage_layout_mode(HubStageSurface::CallsIdle),
        StageLayoutMode::Fill
    );
}

#[test]
fn calls_idle_arrangement_stacks_directory_search_above_empty_state() {
    let arrangement = calls_idle_arrangement();
    assert_eq!(
        arrangement.main_stack,
        [
            CallsIdleMainRegion::DirectorySearch,
            CallsIdleMainRegion::EmptyState,
        ]
    );
}

#[test]
fn calls_idle_arrangement_side_width_matches_calls_side_token() {
    let arrangement = calls_idle_arrangement();
    assert_eq!(
        arrangement.side_width_px,
        shell_geometry().calls_side_width_px
    );
}

#[test]
fn calls_idle_arrangement_main_column_uses_max_measure() {
    let arrangement = calls_idle_arrangement();
    assert_eq!(arrangement.main_column_layout, StageLayoutMode::MaxMeasure);
    assert_eq!(
        arrangement.main_max_measure_px,
        shell_geometry().content_max_measure_px
    );
}

#[test]
fn calls_idle_arrangement_stage_uses_fill_layout_mode() {
    assert_eq!(calls_idle_arrangement().stage_layout, StageLayoutMode::Fill);
}

#[test]
fn calls_side_scroll_ownership_is_own_scrollbar() {
    assert_eq!(
        content_pane_scroll_ownership(ContentPaneScrollRegion::CallsSide),
        VerticalScrollOwnership::OwnScrollbar,
    );
}

#[test]
fn calls_companion_scroll_ownership_is_own_scrollbar() {
    assert_eq!(
        content_pane_scroll_ownership(ContentPaneScrollRegion::CallsCompanion),
        VerticalScrollOwnership::OwnScrollbar,
    );
}

#[test]
fn chats_person_sheet_and_calls_each_show_one_page_header() {
    for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
        assert_eq!(page_shell(page).header_count, 1);
    }
}

#[test]
fn chats_person_sheet_and_calls_use_the_three_inter_steps() {
    let steps = [ShellStep::Title, ShellStep::Body, ShellStep::Meta];
    for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
        assert_eq!(page_shell(page).steps, steps);
    }
}

#[test]
fn chats_person_sheet_and_calls_share_one_navy_card() {
    let card = SurfaceColor::Opaque(0x19_1E_27);
    for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
        assert_eq!(page_shell(page).card, card);
    }
    assert_ne!(card, ChromeRole::Navy.color());
    assert_ne!(card, SurfaceColor::Opaque(0xD4_A8_4B));
}

#[test]
fn answering_a_call_is_the_filled_gold_enter() {
    let paint = paint_actions(&[ShellAction::Answer]);
    assert_eq!(paint.len(), 1);
    assert_eq!(paint[0].action, ShellAction::Answer);
    assert_eq!(paint[0].background, Some(SurfaceColor::Opaque(0xD4_A8_4B)));
    assert_eq!(paint[0].text, ChromeRole::Navy.color());
}

#[test]
fn other_actions_on_chats_the_person_sheet_and_calls_are_text() {
    let text = SurfaceColor::Opaque(0xF3_F5_F8);
    for action in [
        ShellAction::PlaceCall,
        ShellAction::Refresh,
        ShellAction::Summarize,
        ShellAction::Translate,
        ShellAction::OpenPerson,
        ShellAction::Back,
        ShellAction::Reject,
        ShellAction::Mute,
        ShellAction::Hangup,
        ShellAction::ClosePerson,
    ] {
        let paint = paint_actions(&[action]);
        assert_eq!(paint.len(), 1);
        assert_eq!(paint[0].action, action);
        assert_eq!(paint[0].background, None);
        assert_eq!(paint[0].text, text);
    }
}

#[test]
fn call_cockpit_lucide_icons_expose_valid_svgs_and_paths() {
    let call_lucide = [
        (LucideIcon::MicOff, "icons/lucide/mic-off.svg"),
        (LucideIcon::VideoOff, "icons/lucide/video-off.svg"),
        (LucideIcon::MonitorUp, "icons/lucide/monitor-up.svg"),
        (LucideIcon::PhoneOff, "icons/lucide/phone-off.svg"),
        (LucideIcon::ChevronUp, "icons/lucide/chevron-up.svg"),
        (LucideIcon::ChevronDown, "icons/lucide/chevron-down.svg"),
        (LucideIcon::Signal, "icons/lucide/signal.svg"),
        (LucideIcon::UserPlus, "icons/lucide/user-plus.svg"),
        (LucideIcon::Mail, "icons/lucide/mail.svg"),
        (LucideIcon::RotateCcw, "icons/lucide/rotate-ccw.svg"),
        (LucideIcon::GripVertical, "icons/lucide/grip-vertical.svg"),
        (LucideIcon::Clock, "icons/lucide/clock.svg"),
        (LucideIcon::CalendarPlus, "icons/lucide/calendar-plus.svg"),
        (LucideIcon::Send, "icons/lucide/send.svg"),
    ];
    let all = LucideIcon::all();
    for (icon, expected_path) in call_lucide {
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

    let mini_dock = [
        (LucideIcon::DockBottom, "icons/lucide/dock-bottom.svg"),
        (LucideIcon::DockRightTop, "icons/lucide/dock-right-top.svg"),
        (
            LucideIcon::DockRightBottom,
            "icons/lucide/dock-right-bottom.svg",
        ),
    ];
    for (icon, expected_path) in mini_dock {
        assert!(
            all.contains(&icon),
            "{icon:?} missing from LucideIcon::all()"
        );
        assert_eq!(icon.asset_path(), expected_path);
        let svg = icon.svg_str();
        assert!(!svg.trim().is_empty(), "{icon:?} svg must be non-empty");
        assert!(svg.contains("<svg"), "{icon:?} missing <svg>");
        assert!(
            svg.contains("viewBox=\"0 0 16 16\""),
            "{icon:?} must use 16x16 viewBox"
        );
        assert!(
            svg.contains("currentColor"),
            "{icon:?} must use currentColor"
        );
    }
}

#[test]
fn calls_obsidian_surface_uses_panel_side_cinema_stage_and_popover_floating_dock() {
    let calls = calls_obsidian_surface();
    assert_eq!(calls.side_panel_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(calls.stage_bg, SurfaceColor::Opaque(0x0A_0C_0F));
    assert_eq!(calls.tile_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(calls.card_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(
        calls.floating_dock_bg,
        ObsidianElevation::PopoverBackdrop.color()
    );
    assert_eq!(
        calls.overlay_chip_bg,
        ObsidianElevation::PopoverBackdrop.color()
    );
    assert_eq!(calls.selected_row_bg, SurfaceColor::Opaque(0x24_2B_38));
    assert_eq!(calls.border_subtle, ObsidianBorder::Subtle.color());
    assert_eq!(calls.border_default, ObsidianBorder::Default.color());
    assert_eq!(calls.active_border, SurfaceColor::Opaque(0xD4_A8_4B));
    assert_eq!(calls.timer_font_family, "JetBrains Mono");
}

#[test]
fn call_signal_icon_color_maps_network_level_to_obsidian_status_colors() {
    assert_eq!(
        call_signal_icon_color(xbabel_core::NetworkLevel::Good),
        PresenceStatusRole::Online.color()
    );
    assert_eq!(
        call_signal_icon_color(xbabel_core::NetworkLevel::Poor),
        PresenceStatusRole::Away.color()
    );
    assert_eq!(
        call_signal_icon_color(xbabel_core::NetworkLevel::Bad),
        PresenceStatusRole::Busy.color()
    );
}

#[test]
fn call_cockpit_header_uses_36px_height_and_lucide_widget_icons() {
    assert_eq!(calls_obsidian_surface().header_height_px, 36);
    assert_eq!(
        call_cockpit_widget_icon(xbabel_core::CompanionWidget::Chat),
        LucideIcon::MessageSquare
    );
    assert_eq!(
        call_cockpit_widget_icon(xbabel_core::CompanionWidget::Kalender),
        LucideIcon::Calendar
    );
    assert_eq!(
        call_cockpit_widget_icon(xbabel_core::CompanionWidget::Mails),
        LucideIcon::Mail
    );
}

#[test]
fn call_control_dock_surface_uses_obsidian_glass_rose_mute_champagne_share_and_red_hangup() {
    let dock = call_control_dock_surface();
    assert_eq!(dock.dock_bg, SurfaceColor::Wash(0x191E_27D9));
    assert_eq!(dock.dock_hover_bg, ObsidianElevation::Elevated.color());
    assert_eq!(dock.dock_border, ObsidianBorder::Default.color());
    assert_eq!(dock.dock_hover_border, ObsidianBorder::Strong.color());
    assert_eq!(dock.divider, ObsidianBorder::Default.color());
    assert_eq!(dock.muted_bg, SurfaceColor::Wash(0xE05D_5D24));
    assert_eq!(dock.muted_icon, SurfaceColor::Opaque(0xF5_7C_7C));
    assert_eq!(dock.share_active_bg, ObsidianAccent::Tint.color());
    assert_eq!(dock.share_live_dot, ObsidianAccent::Champagne.color());
    assert_eq!(dock.hangup_bg, PresenceStatusRole::Busy.color());
    assert_eq!(dock.hangup_icon, ObsidianText::Primary.color());
    assert!(dock.idle_opacity > 0.7 && dock.idle_opacity < 1.0);
}

#[test]
fn call_cockpit_slot_icon_maps_each_slot_to_schematic_dock_icon() {
    assert_eq!(
        call_cockpit_slot_icon(xbabel_core::CockpitSlot::Bottom),
        LucideIcon::DockBottom
    );
    assert_eq!(
        call_cockpit_slot_icon(xbabel_core::CockpitSlot::RightTop),
        LucideIcon::DockRightTop
    );
    assert_eq!(
        call_cockpit_slot_icon(xbabel_core::CockpitSlot::RightBottom),
        LucideIcon::DockRightBottom
    );
}

/// Where the dock of a stage begins, as the stage lays it out.
fn dock_top(stage_top: f32, stage_height: f32) -> f32 {
    stage_top + stage_height - 16. - 46.
}

#[test]
fn a_call_menu_grows_with_the_stage_and_stays_inside_a_tall_one() {
    let small = call_menu_max_height_px(140., 480., 46.);
    let large = call_menu_max_height_px(140., 900., 46.);

    assert_eq!(large - small, 420.);
    assert!(dock_top(140., 480.) - small > 140., "{small}");
}

#[test]
fn a_call_menu_in_a_compact_stage_ends_under_the_title_bar() {
    let title_bar = f32::from(inset_workspace_geometry().topbar_height_px);
    for stage_height in [0., 120., 202., 300.] {
        let menu = call_menu_max_height_px(140., stage_height, 46.);
        let space = dock_top(140., stage_height) - title_bar;
        assert!(
            menu >= 0. && menu <= space.max(0.),
            "{stage_height}: {menu}"
        );
    }
    let menu = call_menu_max_height_px(140., 202., 46.);
    assert!(
        menu > 202. - 16. - 46.,
        "it borrows the space over the strip: {menu}"
    );
}
