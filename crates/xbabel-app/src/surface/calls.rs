use super::*;

pub fn meeting_stage_surface() -> MeetingStageSurface {
    MeetingStageSurface {
        provider_page: true,
        hub_card: None,
    }
}

pub fn calls_idle_arrangement() -> CallsIdleArrangement {
    let geometry = shell_geometry();
    CallsIdleArrangement {
        side_width_px: geometry.calls_side_width_px,
        main_max_measure_px: geometry.content_max_measure_px,
        main_stack: [
            CallsIdleMainRegion::DirectorySearch,
            CallsIdleMainRegion::EmptyState,
        ],
        stage_layout: stage_layout_mode(HubStageSurface::CallsIdle),
        main_column_layout: StageLayoutMode::MaxMeasure,
    }
}

pub fn calls_obsidian_surface() -> CallsObsidianSurface {
    CallsObsidianSurface {
        side_panel_bg: ObsidianElevation::Panel.color(),
        stage_bg: ObsidianElevation::ShellCanvas.color(),
        tile_bg: ObsidianElevation::Panel.color(),
        card_bg: ObsidianElevation::Elevated.color(),
        floating_dock_bg: ObsidianElevation::PopoverBackdrop.color(),
        overlay_chip_bg: ObsidianElevation::PopoverBackdrop.color(),
        selected_row_bg: ObsidianElevation::Active.color(),
        border_subtle: ObsidianBorder::Subtle.color(),
        border_default: ObsidianBorder::Default.color(),
        active_border: ObsidianAccent::Champagne.color(),
        header_height_px: 36,
        timer_font_family: "JetBrains Mono",
    }
}

/// Map **NetworkLevel** to its Obsidian Craft signal icon color (Good=emerald, Poor=amber, Bad=red).
pub fn call_signal_icon_color(level: xbabel_core::NetworkLevel) -> SurfaceColor {
    match level {
        xbabel_core::NetworkLevel::Good => PresenceStatusRole::Online.color(),
        xbabel_core::NetworkLevel::Poor => PresenceStatusRole::Away.color(),
        xbabel_core::NetworkLevel::Bad => PresenceStatusRole::Busy.color(),
    }
}

/// Map a **CompanionWidget** to its Lucide icon in the Call cockpit header and panel chrome.
pub fn call_cockpit_widget_icon(widget: xbabel_core::CompanionWidget) -> LucideIcon {
    match widget {
        xbabel_core::CompanionWidget::Chat => LucideIcon::MessageSquare,
        xbabel_core::CompanionWidget::Kalender => LucideIcon::Calendar,
        xbabel_core::CompanionWidget::Mails => LucideIcon::Mail,
    }
}

/// Map a **CockpitSlot** to its schematic mini-dock Lucide icon in widget panel headers.
pub fn call_cockpit_slot_icon(slot: xbabel_core::CockpitSlot) -> LucideIcon {
    match slot {
        xbabel_core::CockpitSlot::Bottom => LucideIcon::DockBottom,
        xbabel_core::CockpitSlot::RightTop => LucideIcon::DockRightTop,
        xbabel_core::CockpitSlot::RightBottom => LucideIcon::DockRightBottom,
    }
}

pub fn call_control_dock_surface() -> CallControlDockSurface {
    CallControlDockSurface {
        dock_bg: SurfaceColor::Wash(0x191E_27D9),
        dock_hover_bg: ObsidianElevation::Elevated.color(),
        dock_border: ObsidianBorder::Default.color(),
        dock_hover_border: ObsidianBorder::Strong.color(),
        divider: ObsidianBorder::Default.color(),
        button_hover_bg: ObsidianElevation::SubtleHover.color(),
        muted_bg: SurfaceColor::Wash(0xE05D_5D24),
        muted_border: SurfaceColor::Wash(0xE05D_5D4D),
        muted_icon: SurfaceColor::Opaque(0xF5_7C_7C),
        share_active_bg: ObsidianAccent::Tint.color(),
        share_active_border: ObsidianAccent::Border.color(),
        share_live_dot: ObsidianAccent::Champagne.color(),
        hangup_bg: PresenceStatusRole::Busy.color(),
        hangup_hover_bg: SurfaceColor::Opaque(0xEB_6B_6B),
        hangup_icon: ObsidianText::Primary.color(),
        idle_opacity: 0.85,
    }
}

/// Between the lower edge of the stage and the control dock of the **Call**.
pub const CALL_DOCK_INSET_PX: f32 = 16.;
/// Between the control dock and an open menu.
pub const CALL_DOCK_MENU_GAP_PX: f32 = 8.;
/// What stays free above the tallest menu.
const CALL_MENU_MARGIN_PX: f32 = 8.;
/// A stage too short for a menu this tall lends it the space above the stage.
const CALL_MENU_SHORT_STAGE_PX: f32 = 320.;

/// The greatest height of a menu over the control dock of the **Call**. It stays inside the stage.
/// Over a compact stage it may rise further, but never into the title bar: the workspace below
/// that bar cuts off what stands out.
pub fn call_menu_max_height_px(
    stage_top_px: f32,
    stage_height_px: f32,
    dock_height_px: f32,
) -> f32 {
    let in_stage = stage_height_px
        - CALL_DOCK_INSET_PX
        - dock_height_px
        - CALL_DOCK_MENU_GAP_PX
        - CALL_MENU_MARGIN_PX;
    let title_bar = f32::from(inset_workspace_geometry().topbar_height_px);
    let under_title_bar = stage_top_px + in_stage - title_bar;
    in_stage
        .max(under_title_bar.min(CALL_MENU_SHORT_STAGE_PX))
        .max(0.)
}
