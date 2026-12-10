use super::*;

/// Settings shows one page header, in the title step.
pub fn settings_page_headers() -> &'static [TypeRole] {
    &[TypeRole {
        family: "Inter",
        weight: 600,
        size_px: 20,
        color: SurfaceColor::Opaque(0xF3_F5_F8),
    }]
}

pub fn settings_body() -> TypeRole {
    TypeRole {
        family: "Inter",
        weight: 400,
        size_px: 14,
        color: ObsidianText::Primary.color(),
    }
}

pub fn settings_meta() -> TypeRole {
    TypeRole {
        family: "Inter",
        weight: 400,
        size_px: 12,
        color: ObsidianText::Secondary.color(),
    }
}

/// Width policy of a **Settings** card: the available width, capped by the **Today** measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsCardMeasure {
    pub layout: StageLayoutMode,
    pub max_measure_px: u16,
}

pub fn settings_card_measure() -> SettingsCardMeasure {
    SettingsCardMeasure {
        layout: StageLayoutMode::MaxMeasure,
        max_measure_px: today_content_measure_px(),
    }
}

/// One card step on the Obsidian elevation ladder. Not a second brand color.
pub fn settings_card() -> SurfaceColor {
    ObsidianElevation::Elevated.color()
}

pub fn settings_obsidian_surface() -> SettingsObsidianSurface {
    SettingsObsidianSurface {
        nav_panel_bg: ObsidianElevation::Panel.color(),
        detail_canvas_bg: ObsidianElevation::Workspace.color(),
        card_bg: settings_card(),
        border_subtle: ObsidianBorder::Subtle.color(),
        border_default: ObsidianBorder::Default.color(),
        active_tint: ObsidianAccent::Tint.color(),
        active_border: ObsidianAccent::Border.color(),
    }
}

pub fn settings_switch_paint(enabled: bool) -> SettingsSwitchPaint {
    if enabled {
        SettingsSwitchPaint {
            track_bg: ObsidianAccent::Champagne.color(),
            thumb_bg: ObsidianAccent::OnChampagne.color(),
            border: ObsidianAccent::Champagne.color(),
        }
    } else {
        SettingsSwitchPaint {
            track_bg: ObsidianElevation::Active.color(),
            thumb_bg: ObsidianText::Secondary.color(),
            border: ObsidianBorder::Default.color(),
        }
    }
}

pub fn settings_action(action: SettingsAction) -> ButtonPaint {
    match action {
        SettingsAction::CommitOrEnter => ButtonPaint {
            background: Some(ObsidianAccent::Champagne.color()),
            text: ObsidianAccent::OnChampagne.color(),
        },
        SettingsAction::Other => ButtonPaint {
            background: None,
            text: ObsidianText::Primary.color(),
        },
    }
}

/// The front surface keeps the first commit-or-enter action filled. Later ones are text.
pub fn settings_front_actions(actions: &[SettingsAction]) -> Vec<ButtonPaint> {
    let mut filled = false;
    actions
        .iter()
        .map(|action| {
            if *action == SettingsAction::CommitOrEnter && filled {
                return settings_action(SettingsAction::Other);
            }
            if *action == SettingsAction::CommitOrEnter {
                filled = true;
            }
            settings_action(*action)
        })
        .collect()
}

/// Front-surface actions for the **Babelfish** studio card: one filled-gold save.
pub fn settings_babelfish_studio_actions() -> &'static [SettingsAction] {
    &[SettingsAction::CommitOrEnter]
}

/// Front-surface actions for the **HubBackup** studio when sealing (no pending replace).
///
/// Create/seal is the only filled-gold commit; restore, save-aside, import, and delete stay text.
pub fn settings_hub_backup_studio_actions() -> &'static [SettingsAction] {
    &[
        SettingsAction::CommitOrEnter,
        SettingsAction::Other,
        SettingsAction::Other,
        SettingsAction::Other,
        SettingsAction::Other,
    ]
}

pub fn settings_status(status: SettingsStatus) -> SurfaceColor {
    match status {
        SettingsStatus::Warning => PresenceStatusRole::Away.color(),
        SettingsStatus::Error => PresenceStatusRole::Busy.color(),
    }
}

/// Area, preset, and field choices. Active is a quiet gold tint, not a filled button.
pub fn settings_choice(state: NavigationState) -> NavigationPaint {
    navigation(state)
}

/// Colors Settings chrome may paint. Teal is not one of them.
pub fn settings_chrome() -> &'static [SurfaceColor] {
    &[
        SurfaceColor::Opaque(0x0A_0C_0F),
        SurfaceColor::Opaque(0x11_14_19),
        SurfaceColor::Opaque(0x14_18_1F),
        SurfaceColor::Opaque(0x19_1E_27),
        SurfaceColor::Opaque(0x1E_24_30),
        SurfaceColor::Opaque(0x24_2B_38),
        SurfaceColor::Opaque(0x000E_1116),
        SurfaceColor::Opaque(0xF3_F5_F8),
        SurfaceColor::Opaque(0x9B_A3_B0),
        SurfaceColor::Opaque(0x63_6B_78),
        SurfaceColor::Wash(0xFFFF_FF0E),
        SurfaceColor::Wash(0xFFFF_FF17),
        SurfaceColor::Wash(0xFFFF_FF29),
        SurfaceColor::Wash(0xD4A8_4B21),
        SurfaceColor::Wash(0xD4A8_4B4D),
        SurfaceColor::Opaque(0xD4_A8_4B),
        SurfaceColor::Opaque(0xE0_B6_5B),
        SurfaceColor::Opaque(0x3F_B9_7C),
        SurfaceColor::Opaque(0xE0_9F_3E),
        SurfaceColor::Wash(0xE09F_3E1F),
        SurfaceColor::Wash(0xE09F_3E4D),
        SurfaceColor::Opaque(0xE0_5D_5D),
    ]
}

/// Geräte is a flat page. The Account studio stays master-detail.
pub fn settings_page_arrangement(page: SettingsSurfacePage) -> SettingsPageArrangement {
    match page {
        SettingsSurfacePage::AccountStudio => SettingsPageArrangement::MasterDetail,
        SettingsSurfacePage::Devices => SettingsPageArrangement::Flat,
        SettingsSurfacePage::Studio => SettingsPageArrangement::Studio,
    }
}

/// A filled gold button on the section behind the front surface becomes text.
pub fn section_button(
    front: FrontSurface,
    fill: Option<SurfaceColor>,
    text: SurfaceColor,
) -> (Option<SurfaceColor>, SurfaceColor) {
    let gold = ChromeRole::FilledGold.color();
    match front {
        FrontSurface::Section => (fill, text),
        FrontSurface::Cover(_) => {
            if fill == Some(gold) {
                (None, ChromeRole::Text.color())
            } else {
                (fill, text)
            }
        }
    }
}

/// The front surface's filled gold button, when it commits or enters.
pub fn front_commit(front: FrontSurface, commit: Commit) -> Option<ActionRole> {
    match (front, commit) {
        (FrontSurface::Section, _) | (_, Commit::Absent) => None,
        (FrontSurface::Cover(_), Commit::Present) => Some(ActionRole {
            fill: Some(ChromeRole::FilledGold.color()),
            text: ChromeRole::Navy.color(),
        }),
    }
}
