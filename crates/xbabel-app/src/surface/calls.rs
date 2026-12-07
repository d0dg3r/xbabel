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
