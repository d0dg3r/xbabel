use super::*;

pub fn calendar_page_header() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 600,
        size_px: 20,
        color: chrome_color(ChromeRole::Text),
    }
}

pub fn calendar_body() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 400,
        size_px: 14,
        color: chrome_color(ChromeRole::Text),
    }
}

pub fn calendar_meta() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 400,
        size_px: 12,
        color: calendar_role(ChromeRole::Muted),
    }
}

pub fn calendar_card() -> SurfaceColor {
    calendar_role(ChromeRole::Card)
}

pub fn calendar_action(action: CalendarAction) -> ActionPaint {
    match action {
        CalendarAction::CommitOrEnter => ActionPaint {
            fill: Some(calendar_role(ChromeRole::FilledGold)),
            text: calendar_role(ChromeRole::Navy),
        },
        CalendarAction::Secondary => ActionPaint {
            fill: None,
            text: calendar_role(ChromeRole::Text),
        },
    }
}

/// The front surface keeps the first commit-or-enter action filled.
/// A later one is text, so gold stays a single button.
pub fn calendar_front_actions(actions: &[CalendarAction]) -> Vec<ActionPaint> {
    let mut filled = false;
    actions
        .iter()
        .copied()
        .map(|action| {
            if action == CalendarAction::CommitOrEnter && !filled {
                filled = true;
                calendar_action(CalendarAction::CommitOrEnter)
            } else if action == CalendarAction::CommitOrEnter {
                calendar_action(CalendarAction::Secondary)
            } else {
                calendar_action(action)
            }
        })
        .collect()
}

/// A CalendarSource color stays that source's color. It is not a chrome role.
pub fn calendar_source_color(hex: u32) -> SurfaceColor {
    SurfaceColor::Opaque(hex)
}

pub fn calendar_event_card(source_hex: u32, selected: bool) -> CalendarEventCardPaint {
    let rgb = source_hex & 0x00FF_FFFF;
    CalendarEventCardPaint {
        left_bar_width_px: 3,
        left_bar_color: SurfaceColor::Opaque(rgb),
        fill: SurfaceColor::Wash((rgb << 8) | 0x24),
        border: if selected {
            ObsidianAccent::Champagne.color()
        } else {
            ObsidianBorder::Subtle.color()
        },
        title_color: ObsidianText::Primary.color(),
        time_color: ObsidianText::Secondary.color(),
        time_font_family: "JetBrains Mono",
    }
}

/// Seven columns in the calendar week.
pub fn calendar_week_grid_days() -> u8 {
    7
}

pub fn calendar_today_line() -> TodayLinePaint {
    TodayLinePaint {
        color: ObsidianAccent::Champagne.color(),
        fill: None,
    }
}

pub fn calendar_obsidian_surface() -> CalendarObsidianSurface {
    CalendarObsidianSurface {
        sidebar_bg: ObsidianElevation::Panel.color(),
        cell_bg: ObsidianElevation::Panel.color(),
        out_of_month_bg: ObsidianElevation::Input.color(),
        grid_border: ObsidianBorder::Subtle.color(),
        card_border: ObsidianBorder::Default.color(),
        now_line_color: calendar_today_line().color,
        now_line_height_px: 2,
        mono_font_family: "JetBrains Mono",
    }
}

pub fn calendar_chrome() -> &'static [ChromeRole] {
    &[
        ChromeRole::Navy,
        ChromeRole::Card,
        ChromeRole::QuietGoldTint,
        ChromeRole::Text,
        ChromeRole::Muted,
        ChromeRole::FilledGold,
    ]
}

/// One Calendar period step in the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarStep {
    Previous,
    Next,
}

/// The chevron icon for one Calendar period step.
pub fn calendar_step_icon(step: CalendarStep) -> LucideIcon {
    match step {
        CalendarStep::Previous => LucideIcon::ChevronLeft,
        CalendarStep::Next => LucideIcon::ChevronRight,
    }
}

/// Logo mark of a meeting platform on the agenda's join icon button: the platform's
/// initial in its brand colour (no vendored brand artwork).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeetingPlatformMark {
    pub glyph: &'static str,
    pub color: SurfaceColor,
}

pub fn meeting_platform_mark(platform: xbabel_core::MeetingPlatform) -> MeetingPlatformMark {
    use xbabel_core::MeetingPlatform;
    let (glyph, hex) = match platform {
        MeetingPlatform::Teams => ("T", 0x50_59_C9),
        MeetingPlatform::Jitsi => ("J", 0x1D_76_BA),
        MeetingPlatform::GoogleMeet => ("M", 0x00_AC_47),
        MeetingPlatform::Zoom => ("Z", 0x2D_8C_FF),
        MeetingPlatform::NextcloudTalk => ("N", 0x00_82_C9),
        MeetingPlatform::BigBlueButton => ("B", 0xF1_6A_2B),
        MeetingPlatform::Sip => ("S", 0x9C_A3_AF),
    };
    MeetingPlatformMark {
        glyph,
        color: SurfaceColor::Opaque(hex),
    }
}
