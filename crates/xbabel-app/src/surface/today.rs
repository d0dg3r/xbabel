use super::*;
use xbabel_core::ContextKind;

/// The single page header on Today.
pub fn today_page_header() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 600,
        size_px: 20,
        color: ObsidianText::Primary.color(),
    }
}

/// One card surface, a step above the rail navy. Not a second brand color.
pub fn today_card() -> SurfaceColor {
    ChromeRole::Card.color()
}

pub fn today_obsidian_surface() -> TodayObsidianSurface {
    TodayObsidianSurface {
        hero_bg: ObsidianElevation::Panel.color(),
        card_bg: ObsidianElevation::Panel.color(),
        elevated_bg: today_card(),
        card_border: ObsidianBorder::Subtle.color(),
        hero_border: ObsidianBorder::Default.color(),
        agenda_bar_width_px: 3,
        time_font_family: "JetBrains Mono",
    }
}

pub fn today_hero_slot_surface() -> TodayHeroSlotSurface {
    let live = topbar_live_pill_surface();
    TodayHeroSlotSurface {
        empty_height_px: 44,
        empty_bg: ObsidianElevation::Panel.color(),
        empty_border: ObsidianBorder::Subtle.color(),
        empty_check_color: PresenceStatusRole::Online.color(),
        event_bg: ObsidianElevation::Elevated.color(),
        event_border: ObsidianAccent::Border.color(),
        event_badge_bg: ObsidianAccent::Tint.color(),
        event_badge_text: ObsidianAccent::Champagne.color(),
        live_bg: live.active_bg,
        live_border: live.active_border,
        live_dot: PresenceStatusRole::Online.color(),
        muted_bg: live.muted_bg,
        danger_bg: live.danger_bg,
        danger_text: live.danger_text,
    }
}

pub fn today_agenda_surface() -> TodayAgendaSurface {
    TodayAgendaSurface {
        panel_bg: ObsidianElevation::Panel.color(),
        panel_border: ObsidianBorder::Subtle.color(),
        row_bg: ObsidianElevation::Elevated.color(),
        row_hover_bg: ObsidianElevation::Hover.color(),
        row_border: ObsidianBorder::Subtle.color(),
        now_bg: ObsidianAccent::SubtleWash.color(),
        now_border: ObsidianAccent::Border.color(),
        now_badge_bg: ObsidianAccent::Tint.color(),
        now_badge_text: ObsidianAccent::Champagne.color(),
        inspector_bg: ObsidianElevation::Elevated.color(),
        inspector_border: ObsidianAccent::Border.color(),
        past_opacity_percent: 55,
        past_hover_opacity_percent: 85,
    }
}

pub fn today_unread_surface() -> TodayUnreadSurface {
    TodayUnreadSurface {
        panel_bg: ObsidianElevation::Panel.color(),
        panel_border: ObsidianBorder::Subtle.color(),
        row_bg: ObsidianElevation::Elevated.color(),
        row_hover_bg: ObsidianElevation::Hover.color(),
        row_border: ObsidianBorder::Subtle.color(),
        avatar_bg: ObsidianElevation::Active.color(),
        avatar_border: ObsidianBorder::Default.color(),
        count_pill_bg: ObsidianAccent::Tint.color(),
        count_pill_border: ObsidianAccent::Border.color(),
        count_pill_text: ObsidianAccent::Champagne.color(),
        muted_pill_bg: ObsidianElevation::Elevated.color(),
        muted_pill_border: ObsidianBorder::Subtle.color(),
        muted_pill_text: ObsidianText::Muted.color(),
    }
}

/// The coloured **Context** mark at the right edge of a reply-needed row.
pub fn today_context_mark(context: ContextKind) -> TodayContextMark {
    let (bg, text) = match context {
        ContextKind::Work => (0x78_B7_E6_1F, 0x78_B7_E6),
        ContextKind::Personal => (0xD9_8A_A8_1F, 0xD9_8A_A8),
    };
    TodayContextMark {
        bg: SurfaceColor::Wash(bg),
        text: SurfaceColor::Opaque(text),
    }
}

pub fn today_action_paints(actions: &[TodayAction]) -> Vec<ActionPaint> {
    let mut filled = false;
    actions
        .iter()
        .map(|action| match action {
            TodayAction::CommitOrEnter if !filled => {
                filled = true;
                ActionPaint {
                    fill: Some(ObsidianAccent::Champagne.color()),
                    text: ObsidianAccent::OnChampagne.color(),
                }
            }
            TodayAction::CommitOrEnter | TodayAction::Other => ActionPaint {
                fill: None,
                text: ObsidianText::Primary.color(),
            },
        })
        .collect()
}

pub fn today_arrangement() -> TodayArrangement {
    TodayArrangement {
        first_glance: [TodayRegion::Slot, TodayRegion::Agenda, TodayRegion::Unread],
    }
}
