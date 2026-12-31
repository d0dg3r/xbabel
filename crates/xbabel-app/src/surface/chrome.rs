use super::*;

/// A `#RRGGBB` (or `RRGGBB`) color as `0xRRGGBB`; the brand gold when it does not parse.
pub fn parse_hex_color(hex: &str) -> u32 {
    let trimmed = hex.trim().trim_start_matches('#');
    u32::from_str_radix(trimmed, 16).unwrap_or(0xD4_A8_4B)
}

/// Map a domain **PresenceStatus** to its canonical Obsidian Craft status color (ADR-0025).
pub fn presence_status_color(status: xbabel_core::PresenceStatus) -> SurfaceColor {
    let role = match status {
        xbabel_core::PresenceStatus::Available => PresenceStatusRole::Online,
        xbabel_core::PresenceStatus::Away => PresenceStatusRole::Away,
        xbabel_core::PresenceStatus::Busy | xbabel_core::PresenceStatus::InCall => {
            PresenceStatusRole::Busy
        }
        xbabel_core::PresenceStatus::Offline => PresenceStatusRole::Offline,
    };
    role.color()
}

pub fn topbar_live_pill_surface() -> TopbarLivePillSurface {
    TopbarLivePillSurface {
        active_bg: SurfaceColor::Wash(0x3FB9_7C1A),
        active_border: SurfaceColor::Wash(0x3FB9_7C52),
        muted_bg: SurfaceColor::Wash(0xE05D_5D24),
        danger_bg: SurfaceColor::Wash(0xE05D_5D2E),
        danger_text: SurfaceColor::Opaque(0xF5_7C_7C),
        hover_wash: SurfaceColor::Wash(0xFFFF_FF14),
    }
}

pub fn rail_and_filter_chrome() -> &'static [ChromeRole] {
    &[
        ChromeRole::Navy,
        ChromeRole::QuietGoldTint,
        ChromeRole::Text,
    ]
}

pub fn inter_regular() -> &'static [u8] {
    include_bytes!("../../../../assets/fonts/Inter-Regular.ttf")
}

pub fn inter_medium() -> &'static [u8] {
    include_bytes!("../../../../assets/fonts/Inter-Medium.ttf")
}

pub fn inter_semibold() -> &'static [u8] {
    include_bytes!("../../../../assets/fonts/Inter-SemiBold.ttf")
}

pub fn jetbrains_mono_regular() -> &'static [u8] {
    include_bytes!("../../../../assets/fonts/JetBrainsMono-Regular.ttf")
}

pub fn jetbrains_mono_medium() -> &'static [u8] {
    include_bytes!("../../../../assets/fonts/JetBrainsMono-Medium.ttf")
}

/// All bundled Obsidian Craft font faces loaded at GPUI startup (ADR-0025).
pub fn bundled_fonts() -> [&'static [u8]; 5] {
    [
        inter_regular(),
        inter_medium(),
        inter_semibold(),
        jetbrains_mono_regular(),
        jetbrains_mono_medium(),
    ]
}

/// Ships beside the face. The shell loads the bytes; this text is the license.
#[allow(dead_code)]
pub fn inter_license() -> &'static str {
    include_str!("../../../../assets/fonts/LICENSE.txt")
}

/// SIL Open Font License for bundled JetBrains Mono faces.
#[allow(dead_code)]
pub fn jetbrains_mono_license() -> &'static str {
    include_str!("../../../../assets/fonts/JETBRAINS_MONO_LICENSE.txt")
}

/// ISC License notice shipped with bundled Lucide SVG icons.
#[allow(dead_code)]
pub fn lucide_license() -> &'static str {
    include_str!("../../../../assets/icons/lucide/LICENSE.txt")
}

#[allow(dead_code)]
pub fn provider_micro_icon(kind: &xbabel_core::ProviderKind) -> ProviderMicroIcon {
    use xbabel_core::ProviderKind;
    let (code, accent) = match kind {
        ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal => {
            ("T", SurfaceColor::Opaque(0x8C_9B_F0))
        }
        ProviderKind::Slack => ("S", SurfaceColor::Opaque(0xD9_8A_A8)),
        ProviderKind::Matrix => ("M", SurfaceColor::Opaque(0x7C_C7_A4)),
        ProviderKind::NextcloudTalk => ("N", SurfaceColor::Opaque(0x78_B7_E6)),
        ProviderKind::Sip => ("P", ObsidianAccent::Champagne.color()),
        ProviderKind::Jitsi => ("J", SurfaceColor::Opaque(0x78_B7_E6)),
        ProviderKind::GoogleMeet => ("G", SurfaceColor::Opaque(0x7C_C7_A4)),
        ProviderKind::Zoom => ("Z", SurfaceColor::Opaque(0x5B_8D_EF)),
        ProviderKind::BigBlueButton => ("B", SurfaceColor::Opaque(0x8C_9B_F0)),
        ProviderKind::ExternalPlugin(_) => ("E", ObsidianText::Secondary.color()),
    };
    ProviderMicroIcon {
        code,
        accent,
        size_px: 15,
    }
}

pub fn rail_and_filter_copy() -> RailCopy {
    RailCopy {
        family: "Inter",
        weight: 400,
        pad_x_px: 8,
        pad_y_px: 4,
        size_px: 13,
        line_px: 18,
    }
}

pub fn shell_type(step: ShellStep) -> TypeFace {
    let size_px = match step {
        ShellStep::Title => 20,
        ShellStep::Body => 14,
        ShellStep::Meta => 12,
    };
    shell_type_px(step, size_px)
}

/// Inter step at a **HubTextSize** the controller already chose.
pub fn shell_type_px(step: ShellStep, size_px: u16) -> TypeFace {
    let ink = ObsidianText::Primary.color();
    match step {
        ShellStep::Title => TypeFace {
            family: "Inter",
            weight: 600,
            size_px,
            muted: false,
            color: ink,
        },
        ShellStep::Body => TypeFace {
            family: "Inter",
            weight: 400,
            size_px,
            muted: false,
            color: ink,
        },
        ShellStep::Meta => TypeFace {
            family: "Inter",
            weight: 400,
            size_px,
            muted: true,
            color: ObsidianText::Secondary.color(),
        },
    }
}

pub fn page_shell(_page: ShellPage) -> PageShell {
    PageShell {
        header_count: 1,
        header: shell_type(ShellStep::Title),
        steps: [ShellStep::Title, ShellStep::Body, ShellStep::Meta],
        card: ObsidianElevation::Elevated.color(),
    }
}

pub fn paint_actions(actions: &[ShellAction]) -> Vec<ShellActionPaint> {
    let gold = ObsidianAccent::Champagne.color();
    let gold_hover = ObsidianAccent::ChampagneHover.color();
    let on_gold = ObsidianAccent::OnChampagne.color();
    let text = ObsidianText::Primary.color();
    let hover = ObsidianElevation::Hover.color();
    let mut filled = false;
    actions
        .iter()
        .copied()
        .map(|action| {
            let commit = matches!(action, ShellAction::Send | ShellAction::Answer);
            if commit && !filled {
                filled = true;
                ShellActionPaint {
                    action,
                    background: Some(gold),
                    text: on_gold,
                    hover: Some(gold_hover),
                }
            } else {
                ShellActionPaint {
                    action,
                    background: None,
                    text,
                    hover: Some(hover),
                }
            }
        })
        .collect()
}

pub fn type_step(step: TypeStep) -> TypePaint {
    match step {
        TypeStep::Body => TypePaint {
            family: "Inter",
            weight: 400,
            size_px: 14,
            color: ObsidianText::Primary.color(),
        },
        TypeStep::Meta => TypePaint {
            family: "Inter",
            weight: 400,
            size_px: 12,
            color: ObsidianText::Secondary.color(),
        },
    }
}

/// Filled gold on the command palette, stage bar, or reminder banner.
/// Only the front section's commit-or-enter action takes it.
pub fn chrome_commit(
    piece: ShellChrome,
    front: FrontSurface,
    commit: Commit,
    section_has_commit: bool,
) -> Option<ActionRole> {
    let reminder_on_front_section = matches!(
        (piece, front, commit),
        (
            ShellChrome::ReminderBanner,
            FrontSurface::Section,
            Commit::Present
        )
    );
    if reminder_on_front_section && section_has_commit {
        return None;
    }
    reminder_on_front_section.then_some(ActionRole {
        fill: Some(ChromeRole::FilledGold.color()),
        text: ChromeRole::Navy.color(),
    })
}

/// Warning and error on the palette, stage bar, and reminder banner.
/// They are status colors, not a filled gold button.
pub fn chrome_status(piece: ShellChrome, role: StatusRole) -> StatusPaint {
    let _ = piece;
    match role {
        StatusRole::Warning => StatusPaint {
            color: PresenceStatusRole::Away.color(),
            button_background: None,
        },
        StatusRole::Error => StatusPaint {
            color: PresenceStatusRole::Busy.color(),
            button_background: None,
        },
    }
}

pub fn shell_chrome(piece: ShellChrome) -> ChromeFace {
    let _ = piece;
    let text = ObsidianText::Primary.color();
    ChromeFace {
        title: TypeRole {
            family: "Inter",
            weight: 600,
            size_px: 20,
            color: text,
        },
        body: TypeRole {
            family: "Inter",
            weight: 400,
            size_px: 14,
            color: text,
        },
        meta: TypeRole {
            family: "Inter",
            weight: 400,
            size_px: 12,
            color: ObsidianText::Secondary.color(),
        },
        card: ObsidianElevation::Elevated.color(),
        button: ActionRole { fill: None, text },
    }
}

pub fn inset_workspace_geometry() -> InsetWorkspaceGeometry {
    InsetWorkspaceGeometry {
        topbar_height_px: 44,
        rail_width_px: 52,
        workspace_radius_px: 10,
        active_rail_indicator_width_px: 2,
        workspace_inset_right_px: 8,
        workspace_inset_bottom_px: 8,
    }
}

/// Icon rail column. Narrower than the labeled rail it replaces (`shell_geometry().rail_width_px`).
/// The Today-loop shell does not paint that column; tests still lock the token.
#[cfg(test)]
pub fn icon_rail_width_px() -> u16 {
    inset_workspace_geometry().rail_width_px
}

pub fn title_bar_leading_cluster() -> TitleBarLeadingCluster {
    TitleBarLeadingCluster {
        forced_width_px: None,
    }
}

pub fn shell_geometry() -> &'static ShellGeometry {
    static GEOMETRY: ShellGeometry = ShellGeometry {
        rail_width_px: 220,
        inspector_width_px: 300,
        drafts_list_width_px: 300,
        calls_side_width_px: 340,
        content_max_measure_px: 920,
        calendar_column_min_width_px: 96,
        pad_px: 18,
        gap_px: 14,
    };
    &GEOMETRY
}

/// Header row of the command palette: title left, key hint right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteHeader {
    /// Space that always stays between the title and the key hint.
    pub title_key_hint_gap_px: u16,
    /// The key hint gives way (shrinks, then ellipsis) before it touches the title;
    /// the title keeps its full width.
    pub key_hint_truncates: bool,
    /// Normal width of the palette card.
    pub card_width_px: u16,
    /// Inner padding of the card on each side.
    pub card_pad_px: u16,
    /// Search icon left of the title, and the space after it.
    pub title_icon_px: u16,
    pub title_icon_gap_px: u16,
    pub title_text_px: u16,
    pub key_hint_text_px: u16,
}

pub fn palette_header() -> PaletteHeader {
    PaletteHeader {
        title_key_hint_gap_px: 16,
        key_hint_truncates: true,
        card_width_px: 660,
        card_pad_px: 16,
        title_icon_px: 15,
        title_icon_gap_px: 8,
        title_text_px: 14,
        key_hint_text_px: 11,
    }
}

/// Estimated advance per character in em. JetBrains Mono (key hint) is exactly 0.6 em;
/// the semibold title face is held to the same 0.6 em, which over-estimates it.
/// The shell does not measure text; the Hub tests check the catalog wording against it.
#[cfg(test)]
const PALETTE_HEADER_EM_PER_CHAR: f32 = 0.6;

/// Whether title and key hint fit side by side, untruncated, in the card at its normal width.
#[cfg(test)]
pub fn palette_header_fits(title: &str, key_hint: &str) -> bool {
    let header = palette_header();
    let text_px = |text: &str, size_px: u16| {
        text.chars().count() as f32 * f32::from(size_px) * PALETTE_HEADER_EM_PER_CHAR
    };
    let needed = f32::from(header.title_icon_px)
        + f32::from(header.title_icon_gap_px)
        + text_px(title, header.title_text_px)
        + f32::from(header.title_key_hint_gap_px)
        + text_px(key_hint, header.key_hint_text_px);
    let available = f32::from(header.card_width_px) - 2.0 * f32::from(header.card_pad_px);
    needed <= available
}

/// Logical px cap for max-measure columns (`w_full` + `max_w`): min(available, 920).
pub fn content_max_measure_column_cap_px() -> u16 {
    shell_geometry().content_max_measure_px
}

/// Single GPUI length conversion for shell geometry tokens (ADR-0020).
pub fn shell_geometry_px(length_px: u16) -> gpui_kit::Pixels {
    gpui_kit::px(f32::from(length_px))
}

#[allow(dead_code)]
pub fn stage_layout_mode(surface: HubStageSurface) -> StageLayoutMode {
    match surface {
        HubStageSurface::Shell
        | HubStageSurface::DraftProposalDrafts
        | HubStageSurface::CallsIdle => StageLayoutMode::Fill,
        HubStageSurface::ChatLikeReading => StageLayoutMode::MaxMeasure,
    }
}

pub fn min_window_size() -> MinWindowSize {
    MinWindowSize {
        width_px: 1024,
        height_px: 640,
    }
}

#[allow(dead_code)]
pub fn shell_chrome_scroll_ownership(region: ShellChromeScrollRegion) -> VerticalScrollOwnership {
    match region {
        ShellChromeScrollRegion::HubRail
        | ShellChromeScrollRegion::Titlebar
        | ShellChromeScrollRegion::SettingsAreaNavigation
        | ShellChromeScrollRegion::StageHeader => VerticalScrollOwnership::Never,
    }
}

#[allow(dead_code)]
pub fn content_pane_scroll_ownership(region: ContentPaneScrollRegion) -> VerticalScrollOwnership {
    match region {
        ContentPaneScrollRegion::SettingsMaster
        | ContentPaneScrollRegion::SettingsDetail
        | ContentPaneScrollRegion::DraftProposalDraftsList
        | ContentPaneScrollRegion::DraftProposalDraftsPreview
        | ContentPaneScrollRegion::CallsSide
        | ContentPaneScrollRegion::CallsCompanion => VerticalScrollOwnership::OwnScrollbar,
    }
}

pub fn vertical_scrollbar_owned(ownership: VerticalScrollOwnership) -> bool {
    matches!(ownership, VerticalScrollOwnership::OwnScrollbar)
}

/// Fixed shell chrome should clip overflow instead of owning a vertical scrollbar.
pub fn shell_chrome_overflow_hidden(region: ShellChromeScrollRegion) -> bool {
    !vertical_scrollbar_owned(shell_chrome_scroll_ownership(region))
}

/// Whether a rejected scroll policy is the product default (always false for Variant A).
#[allow(dead_code)]
pub fn rejected_scroll_policy_is_product_default(_policy: RejectedScrollPolicy) -> bool {
    false
}

#[cfg(test)]
pub fn icon_rail_icon(state: NavigationState) -> IconRailPaint {
    match state {
        NavigationState::Active => IconRailPaint {
            tint: Some(ChromeRole::QuietGoldTint.color()),
            card: None,
        },
        NavigationState::Inactive => IconRailPaint {
            tint: None,
            card: None,
        },
    }
}

pub fn navigation(state: NavigationState) -> NavigationPaint {
    let text = chrome_color(ChromeRole::Text);
    match state {
        NavigationState::Active => NavigationPaint {
            background: Some(chrome_color(ChromeRole::QuietGoldTint)),
            text,
        },
        NavigationState::Inactive => NavigationPaint {
            background: None,
            text,
        },
    }
}
