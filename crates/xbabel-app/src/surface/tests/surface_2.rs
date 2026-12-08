use super::*;

#[test]
fn provider_micro_icon_exposes_15px_badge_for_each_provider() {
    use xbabel_core::ProviderKind;

    let teams = provider_micro_icon(&ProviderKind::TeamsOrg);
    assert_eq!(teams.code, "T");
    assert_eq!(teams.accent, SurfaceColor::Opaque(0x8C_9B_F0));
    assert_eq!(teams.size_px, 15);

    let slack = provider_micro_icon(&ProviderKind::Slack);
    assert_eq!(slack.code, "S");
    assert_eq!(slack.accent, SurfaceColor::Opaque(0xD9_8A_A8));
    assert_eq!(slack.size_px, 15);

    let matrix = provider_micro_icon(&ProviderKind::Matrix);
    assert_eq!(matrix.code, "M");
    assert_eq!(matrix.accent, SurfaceColor::Opaque(0x7C_C7_A4));

    let talk = provider_micro_icon(&ProviderKind::NextcloudTalk);
    assert_eq!(talk.code, "N");
    assert_eq!(talk.accent, SurfaceColor::Opaque(0x78_B7_E6));

    let sip = provider_micro_icon(&ProviderKind::Sip);
    assert_eq!(sip.code, "P");
    assert_eq!(sip.accent, ObsidianAccent::Champagne.color());

    for kind in [
        ProviderKind::TeamsPersonal,
        ProviderKind::Jitsi,
        ProviderKind::GoogleMeet,
        ProviderKind::Zoom,
        ProviderKind::BigBlueButton,
        ProviderKind::ExternalPlugin("custom".into()),
    ] {
        let badge = provider_micro_icon(&kind);
        assert!(!badge.code.is_empty());
        assert!((14..=15).contains(&badge.size_px));
    }
}

#[test]
fn inset_workspace_geometry_exposes_obsidian_craft_frame_tokens() {
    let inset = inset_workspace_geometry();
    assert_eq!(inset.topbar_height_px, 44);
    assert_eq!(inset.rail_width_px, 52);
    assert_eq!(icon_rail_width_px(), 52);
    assert_eq!(inset.workspace_radius_px, 10);
    assert_eq!(inset.active_rail_indicator_width_px, 2);
    assert_eq!(inset.workspace_inset_right_px, 8);
    assert_eq!(inset.workspace_inset_bottom_px, 8);
    assert_eq!(
        min_window_size(),
        MinWindowSize {
            width_px: 1024,
            height_px: 640,
        }
    );
}

#[test]
fn chat_list_pane_geometry_matches_obsidian_craft_tokens() {
    let pane = chat_list_pane_geometry();
    assert_eq!(pane.width_px, 300);
    assert_eq!(pane.panel_bg, ObsidianElevation::Panel.color());
    assert_eq!(pane.selected_row_bg, ObsidianElevation::Elevated.color());
    assert_eq!(pane.selected_indicator_width_px, 2);
    assert_eq!(
        pane.selected_indicator_color,
        ObsidianAccent::Champagne.color()
    );
    assert_eq!(pane.unread_dot_size_px, 7);
    assert_eq!(pane.unread_dot_color, ObsidianAccent::Champagne.color());
    assert_eq!(pane.avatar_size_px, 34);
    assert_eq!(pane.provider_micro_badge_size_px, 15);
    assert_eq!(pane.presence_dot_size_px, 8);
    assert_eq!(pane.timestamp_font_family, "JetBrains Mono");
}

#[test]
fn pro_stream_layout_is_left_aligned_with_880px_measure() {
    let layout = pro_stream_layout();
    assert!(layout.left_aligned);
    assert_eq!(layout.max_measure_px, 880);
    assert_eq!(layout.canvas_bg, ObsidianElevation::Workspace.color());
    assert_eq!(layout.gutter_width_px, 30);
    assert_eq!(layout.avatar_size_px, 30);
    assert_eq!(layout.timestamp_font_family, "JetBrains Mono");
}

#[test]
fn pro_stream_own_message_uses_champagne_bar_and_subtle_wash() {
    let own = pro_stream_message(MessageSide::Own);
    assert_eq!(own.accent_bar_width_px, 2);
    assert_eq!(
        own.accent_bar_color,
        Some(ObsidianAccent::Champagne.color())
    );
    assert_eq!(own.background, Some(ObsidianAccent::SubtleWash.color()));
    assert_eq!(own.author_color, ObsidianAccent::Champagne.color());

    let other = pro_stream_message(MessageSide::Other);
    assert_eq!(other.accent_bar_width_px, 2);
    assert_eq!(other.accent_bar_color, None);
    assert_eq!(other.background, None);
    assert_eq!(other.author_color, ObsidianText::Primary.color());
}

#[test]
fn pro_stream_code_card_uses_obsidian_code_body_elevated_header_and_jetbrains_mono() {
    let rust_card = pro_stream_code_card(Some("rust"));
    assert_eq!(rust_card.body_bg, ObsidianElevation::CodeBody.color());
    assert_eq!(rust_card.header_bg, ObsidianElevation::Elevated.color());
    assert_eq!(rust_card.border, ObsidianBorder::Default.color());
    assert_eq!(rust_card.header_divider, ObsidianBorder::Subtle.color());
    assert_eq!(rust_card.source_family, "JetBrains Mono");
    assert_eq!(rust_card.copy_text, ObsidianText::Secondary.color());
    assert_eq!(rust_card.copied_text, ObsidianAccent::Champagne.color());
    assert!(!rust_card.syntax_colors.is_empty());

    let plain_card = pro_stream_code_card(None);
    assert_eq!(plain_card.source_family, "JetBrains Mono");
    assert!(plain_card.syntax_colors.is_empty());
}

#[test]
fn composer_surface_elevates_box_with_focus_ring_and_champagne_send() {
    let idle = composer_surface(false);
    assert_eq!(idle.background, ObsidianElevation::Elevated.color());
    assert_eq!(idle.border, ObsidianBorder::Default.color());
    assert_eq!(idle.focus_ring, None);
    assert_eq!(idle.send_fill, ObsidianAccent::Champagne.color());
    assert_eq!(idle.send_text, ObsidianAccent::OnChampagne.color());
    assert_eq!(idle.draft_banner_bg, ObsidianElevation::Elevated.color());
    assert_eq!(idle.draft_banner_border, ObsidianAccent::Border.color());

    let focused = composer_surface(true);
    assert_eq!(focused.border, ObsidianAccent::Border.color());
    assert_eq!(focused.focus_ring, Some(ObsidianAccent::SubtleWash.color()));
}

#[test]
fn context_inspector_surface_exposes_304px_obsidian_panel_and_elevated_cards() {
    let inspector = context_inspector_surface();
    assert_eq!(inspector.width_px, 304);
    assert_eq!(inspector.panel_bg, SurfaceColor::Opaque(0x14_18_1F));
    assert_eq!(inspector.card_bg, SurfaceColor::Opaque(0x19_1E_27));
    assert_eq!(inspector.border_left, ObsidianBorder::Subtle.color());
    assert_eq!(inspector.card_border, ObsidianBorder::Subtle.color());
    assert_eq!(inspector.mono_font_family, "JetBrains Mono");
}

#[test]
fn status_banner_paint_uses_desaturated_obsidian_washes_not_legacy_amber() {
    let warn = status_banner_paint(StatusRole::Warning);
    assert_eq!(warn.background, SurfaceColor::Wash(0xE09F_3E1F));
    assert_eq!(warn.border, SurfaceColor::Wash(0xE09F_3E4D));
    assert_eq!(warn.text, SurfaceColor::Opaque(0xE0_9F_3E));

    let err = status_banner_paint(StatusRole::Error);
    assert_eq!(err.background, SurfaceColor::Wash(0xE05D_5D1F));
    assert_eq!(err.border, SurfaceColor::Wash(0xE05D_5D4D));
    assert_eq!(err.text, SurfaceColor::Opaque(0xE0_5D_5D));
}

#[test]
fn presence_status_color_maps_all_presence_variants() {
    use xbabel_core::PresenceStatus;
    assert_eq!(
        presence_status_color(PresenceStatus::Available),
        PresenceStatusRole::Online.color()
    );
    assert_eq!(
        presence_status_color(PresenceStatus::Away),
        PresenceStatusRole::Away.color()
    );
    assert_eq!(
        presence_status_color(PresenceStatus::Busy),
        PresenceStatusRole::Busy.color()
    );
    assert_eq!(
        presence_status_color(PresenceStatus::InCall),
        PresenceStatusRole::Busy.color()
    );
    assert_eq!(
        presence_status_color(PresenceStatus::Offline),
        PresenceStatusRole::Offline.color()
    );
}

#[test]
fn lucide_set_carries_the_remaining_screen_icons() {
    for icon in [
        LucideIcon::ChevronLeft,
        LucideIcon::ChevronRight,
        LucideIcon::Bell,
        LucideIcon::Rss,
        LucideIcon::Power,
        LucideIcon::RefreshCw,
    ] {
        assert!(LucideIcon::all().contains(&icon), "{icon:?} not in all()");
        assert!(icon.svg_str().contains("stroke-width=\"1.5\""), "{icon:?}");
        assert!(icon.asset_path().starts_with("icons/lucide/"), "{icon:?}");
    }
}
