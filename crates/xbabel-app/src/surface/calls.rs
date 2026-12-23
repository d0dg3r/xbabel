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
/// What stays free at the far end of the tallest menu.
const CALL_MENU_MARGIN_PX: f32 = 8.;
/// With this much room in the stage above the dock, a menu opens there.
const CALL_MENU_ROOMY_PX: f32 = 320.;

/// Where the stage and its control dock are in the window.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CallDockRoom {
    pub stage_top_px: f32,
    pub stage_height_px: f32,
    pub dock_height_px: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CallMenuPlacement {
    pub below_dock: bool,
    pub max_height_px: f32,
}

/// Where a menu of the control dock opens and how tall it may be. In a tall stage it stays inside
/// the stage, above the dock. A compact stage has no room there, so the menu takes the larger side:
/// up to the title bar, or down over the widget below, to the lower edge of the workspace.
/// Before the first measure of stage and dock the menu has no height.
pub fn call_menu_placement(room: CallDockRoom, window_height_px: f32) -> CallMenuPlacement {
    if room.stage_height_px <= 0. || room.dock_height_px <= 0. {
        return CallMenuPlacement {
            below_dock: false,
            max_height_px: 0.,
        };
    }
    let workspace = inset_workspace_geometry();
    let spacing = CALL_DOCK_MENU_GAP_PX + CALL_MENU_MARGIN_PX;
    let dock_bottom = room.stage_height_px - CALL_DOCK_INSET_PX;
    let in_stage = dock_bottom - room.dock_height_px - spacing;
    let above = room.stage_top_px + in_stage - f32::from(workspace.topbar_height_px);
    let below = window_height_px
        - f32::from(workspace.workspace_inset_bottom_px)
        - room.stage_top_px
        - dock_bottom
        - spacing;
    let (below_dock, max_height_px) = if in_stage >= CALL_MENU_ROOMY_PX {
        (false, in_stage)
    } else {
        (below > above, above.max(below))
    };
    CallMenuPlacement {
        below_dock,
        max_height_px: max_height_px.max(0.),
    }
}
