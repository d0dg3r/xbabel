/// Active or idle rail item, and the same states of the Context filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationState {
    Active,
    Inactive,
}

/// A chrome color. A wash keeps its alpha, so it is not a solid fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceColor {
    Opaque(u32),
    Wash(u32),
}

/// How the shell paints one rail item or one Context filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationPaint {
    pub background: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

/// Chrome the rail and the Context filter are allowed to paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeRole {
    Navy,
    QuietGoldTint,
    Text,
}

impl ChromeRole {
    pub fn color(self) -> SurfaceColor {
        match self {
            Self::Navy => SurfaceColor::Opaque(0x09_10_24),
            Self::QuietGoldTint => SurfaceColor::Wash(0xF5C5_4233),
            Self::Text => SurfaceColor::Opaque(0xF8_FA_FC),
        }
    }
}

pub fn rail_and_filter_chrome() -> &'static [ChromeRole] {
    &[
        ChromeRole::Navy,
        ChromeRole::QuietGoldTint,
        ChromeRole::Text,
    ]
}

fn chrome_color(role: ChromeRole) -> SurfaceColor {
    rail_and_filter_chrome()
        .iter()
        .copied()
        .find(|candidate| *candidate == role)
        .expect("rail and filter chrome")
        .color()
}

/// Type for rail labels and Context filter labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailCopy {
    pub family: &'static str,
    pub weight: u16,
    pub pad_x_px: u16,
    pub pad_y_px: u16,
    pub size_px: u16,
    pub line_px: u16,
}

pub fn inter_regular() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/Inter-Regular.ttf")
}

pub fn inter_semibold() -> &'static [u8] {
    include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf")
}

/// Ships beside the face. The shell loads the bytes; this text is the license.
#[allow(dead_code)]
pub fn inter_license() -> &'static str {
    include_str!("../../../assets/fonts/LICENSE.txt")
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

/// One Inter step. The page header is the title step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypePaint {
    pub family: &'static str,
    pub weight: u16,
    pub size_px: u16,
    pub color: SurfaceColor,
}

/// One Inter step on the Drafts shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeRole {
    pub family: &'static str,
    pub weight: u16,
    pub size_px: u16,
    pub color: SurfaceColor,
}

/// Body and meta. The page header stays `today_page_header`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeStep {
    Body,
    Meta,
}

pub fn type_step(step: TypeStep) -> TypePaint {
    match step {
        TypeStep::Body => TypePaint {
            family: "Inter",
            weight: 400,
            size_px: 14,
            color: SurfaceColor::Opaque(0xF8_FA_FC),
        },
        TypeStep::Meta => TypePaint {
            family: "Inter",
            weight: 400,
            size_px: 12,
            color: SurfaceColor::Opaque(0x94_A3_B8),
        },
    }
}

/// The single page header on Today.
pub fn today_page_header() -> TypePaint {
    TypePaint {
        family: "Inter",
        weight: 600,
        size_px: 20,
        color: SurfaceColor::Opaque(0xF8_FA_FC),
    }
}

/// One card surface, a step above the rail navy. Not a second brand color.
pub fn today_card() -> SurfaceColor {
    SurfaceColor::Opaque(0x11_1C_3D)
}

/// An action on Today. Only a commit or enter may take the filled gold role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TodayAction {
    CommitOrEnter,
    Other,
}

/// How one Today action is painted. No fill means text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionPaint {
    pub fill: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

pub fn today_action_paints(actions: &[TodayAction]) -> Vec<ActionPaint> {
    let mut filled = false;
    actions
        .iter()
        .map(|action| match action {
            TodayAction::CommitOrEnter if !filled => {
                filled = true;
                ActionPaint {
                    fill: Some(SurfaceColor::Opaque(0xF5_C5_42)),
                    text: SurfaceColor::Opaque(0x09_10_24),
                }
            }
            TodayAction::CommitOrEnter | TodayAction::Other => ActionPaint {
                fill: None,
                text: SurfaceColor::Opaque(0xF8_FA_FC),
            },
        })
        .collect()
}

/// Slot, then agenda, in the main column. Unread stays beside them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TodayRegion {
    Slot,
    Agenda,
    Unread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TodayArrangement {
    pub main: [TodayRegion; 2],
    pub beside: TodayRegion,
}

pub fn today_arrangement() -> TodayArrangement {
    TodayArrangement {
        main: [TodayRegion::Slot, TodayRegion::Agenda],
        beside: TodayRegion::Unread,
    }
}

/// Whether Drafts has an action that commits or enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftsFront {
    Enter,
    Idle,
}

/// A button on the Drafts shell. No fill means a text action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionRole {
    pub fill: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

/// Chrome the Drafts page asks the surface system to paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftsShell {
    pub page_header: TypeRole,
    pub body: TypeRole,
    pub meta: TypeRole,
    pub card: SurfaceColor,
    pub filled_gold: Option<ActionRole>,
    pub secondary: ActionRole,
}

pub fn drafts_shell(front: DraftsFront) -> DraftsShell {
    let text = SurfaceColor::Opaque(0xF8_FA_FC);
    let filled_gold = match front {
        DraftsFront::Enter => Some(ActionRole {
            fill: Some(SurfaceColor::Opaque(0xF5_C5_42)),
            text: ChromeRole::Navy.color(),
        }),
        DraftsFront::Idle => None,
    };
    DraftsShell {
        page_header: TypeRole {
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
            color: SurfaceColor::Opaque(0x94_A3_B8),
        },
        card: SurfaceColor::Opaque(0x16_24_4C),
        filled_gold,
        secondary: ActionRole {
            fill: None,
            text: ChromeRole::Text.color(),
        },
    }
}

/// Settings shows one page header, in the title step.
pub fn settings_page_headers() -> &'static [TypeRole] {
    &[TypeRole {
        family: "Inter",
        weight: 600,
        size_px: 18,
        color: SurfaceColor::Opaque(0xF8_FA_FC),
    }]
}

pub fn settings_body() -> TypeRole {
    TypeRole {
        family: "Inter",
        weight: 400,
        size_px: 14,
        color: SurfaceColor::Opaque(0xF8_FA_FC),
    }
}

pub fn settings_meta() -> TypeRole {
    TypeRole {
        family: "Inter",
        weight: 400,
        size_px: 12,
        color: SurfaceColor::Opaque(0x94_A3_B8),
    }
}

/// One card step on the navy family. Not a second brand color.
pub fn settings_card() -> SurfaceColor {
    SurfaceColor::Opaque(0x16_24_4C)
}

/// How one Settings action is painted. Filled gold is only the commit or enter action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsAction {
    CommitOrEnter,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonPaint {
    pub background: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

pub fn settings_action(action: SettingsAction) -> ButtonPaint {
    match action {
        SettingsAction::CommitOrEnter => ButtonPaint {
            background: Some(SurfaceColor::Opaque(0xF5_C5_42)),
            text: SurfaceColor::Opaque(0x09_10_24),
        },
        SettingsAction::Other => ButtonPaint {
            background: None,
            text: SurfaceColor::Opaque(0xF8_FA_FC),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsStatus {
    Warning,
    Error,
}

pub fn settings_status(status: SettingsStatus) -> SurfaceColor {
    match status {
        SettingsStatus::Warning => SurfaceColor::Opaque(0xFB_BF_24),
        SettingsStatus::Error => SurfaceColor::Opaque(0xF8_71_71),
    }
}

/// Area, preset, and field choices. Active is a quiet gold tint, not a filled button.
pub fn settings_choice(state: NavigationState) -> NavigationPaint {
    navigation(state)
}

/// Colors Settings chrome may paint. Teal is not one of them.
pub fn settings_chrome() -> &'static [SurfaceColor] {
    &[
        SurfaceColor::Opaque(0x09_10_24),
        SurfaceColor::Opaque(0x16_24_4C),
        SurfaceColor::Opaque(0xF8_FA_FC),
        SurfaceColor::Opaque(0x94_A3_B8),
        SurfaceColor::Wash(0xF5C5_4233),
        SurfaceColor::Opaque(0xF5_C5_42),
        SurfaceColor::Opaque(0xFB_BF_24),
        SurfaceColor::Opaque(0xF8_71_71),
    ]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_navigation_is_a_quiet_gold_tint() {
        let paint = navigation(NavigationState::Active);
        assert_eq!(paint.background, Some(SurfaceColor::Wash(0xF5C5_4233)));
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn inactive_navigation_is_text_only() {
        let paint = navigation(NavigationState::Inactive);
        assert_eq!(paint.background, None);
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn teal_is_not_a_rail_or_filter_chrome_role() {
        let colors: Vec<SurfaceColor> = rail_and_filter_chrome()
            .iter()
            .map(|role| role.color())
            .collect();
        assert_eq!(
            colors,
            vec![
                SurfaceColor::Opaque(0x09_10_24),
                SurfaceColor::Wash(0xF5C5_4233),
                SurfaceColor::Opaque(0xF8_FA_FC),
            ]
        );
    }

    #[test]
    fn rail_and_filter_copy_uses_inter() {
        let copy = rail_and_filter_copy();
        assert_eq!(copy.family, "Inter");
        assert_eq!(copy.weight, 400);
    }

    #[test]
    fn rail_and_filter_copy_is_denser_than_pills_and_still_readable() {
        let copy = rail_and_filter_copy();
        // Today's pills: 12px horizontal, 8px vertical, 12px type.
        assert_eq!(copy.pad_x_px, 8);
        assert_eq!(copy.pad_y_px, 4);
        assert_eq!(copy.size_px, 13);
        assert_eq!(copy.line_px, 18);
    }

    #[test]
    fn today_page_header_is_inter_semibold() {
        let header = today_page_header();
        assert_eq!(header.family, "Inter");
        assert_eq!(header.weight, 600);
    }

    #[test]
    fn drafts_page_header_is_inter_semibold() {
        let header = drafts_shell(DraftsFront::Enter).page_header;
        assert_eq!(header.family, "Inter");
        assert_eq!(header.weight, 600);
    }

    #[test]
    fn today_body_is_inter_regular() {
        let body = type_step(TypeStep::Body);
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
    }

    #[test]
    fn drafts_body_is_inter_regular() {
        let body = drafts_shell(DraftsFront::Enter).body;
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
    }

    #[test]
    fn today_meta_is_inter_regular_smaller_and_muted() {
        let meta = type_step(TypeStep::Meta);
        assert_eq!(meta.family, "Inter");
        assert_eq!(meta.weight, 400);
        assert_eq!(meta.size_px, 12);
        assert_eq!(meta.color, SurfaceColor::Opaque(0x94_A3_B8));
        assert!(meta.size_px < type_step(TypeStep::Body).size_px);
    }

    #[test]
    fn drafts_without_a_commit_action_has_no_filled_gold() {
        assert_eq!(drafts_shell(DraftsFront::Idle).filled_gold, None);
    }

    #[test]
    fn drafts_other_actions_are_text() {
        let secondary = drafts_shell(DraftsFront::Enter).secondary;
        assert_eq!(secondary.fill, None);
        assert_eq!(secondary.text, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn drafts_commit_or_enter_is_the_filled_gold_button() {
        let action = drafts_shell(DraftsFront::Enter)
            .filled_gold
            .expect("enter action");
        assert_eq!(action.fill, Some(SurfaceColor::Opaque(0xF5_C5_42)));
        assert_eq!(action.text, SurfaceColor::Opaque(0x09_10_24));
    }

    #[test]
    fn drafts_card_is_a_step_on_the_navy_surface() {
        assert_eq!(
            drafts_shell(DraftsFront::Enter).card,
            SurfaceColor::Opaque(0x16_24_4C)
        );
        assert_ne!(
            drafts_shell(DraftsFront::Enter).card,
            ChromeRole::Navy.color()
        );
    }

    #[test]
    fn drafts_meta_is_regular_smaller_and_muted() {
        let shell = drafts_shell(DraftsFront::Enter);
        assert_eq!(shell.meta.family, "Inter");
        assert_eq!(shell.meta.weight, 400);
        assert_eq!(shell.meta.size_px, 12);
        assert!(shell.meta.size_px < shell.body.size_px);
        assert_eq!(shell.meta.color, SurfaceColor::Opaque(0x94_A3_B8));
        assert_eq!(shell.body.color, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn inter_semibold_ships_with_the_app_under_the_open_font_license() {
        let bytes = inter_semibold();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled face is an OpenType font"
        );
        let inter_utf16_be = [0x00, b'I', 0x00, b'n', 0x00, b't', 0x00, b'e', 0x00, b'r'];
        assert!(
            bytes
                .windows(inter_utf16_be.len())
                .any(|window| window == inter_utf16_be),
            "bundled face names Inter"
        );
        let semibold_utf16_be = [
            0x00, b'S', 0x00, b'e', 0x00, b'm', 0x00, b'i', 0x00, b'B', 0x00, b'o', 0x00, b'l',
            0x00, b'd',
        ];
        assert!(
            bytes
                .windows(semibold_utf16_be.len())
                .any(|window| window == semibold_utf16_be),
            "bundled face is Semibold"
        );
        assert_ne!(bytes, inter_regular());
        assert!(inter_license().contains("SIL Open Font License"));
    }

    #[test]
    fn drafts_title_ships_inter_semibold() {
        let bytes = inter_semibold();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled face is an OpenType font"
        );
        let semibold = [
            0x00, b'S', 0x00, b'e', 0x00, b'm', 0x00, b'i', 0x00, b'B', 0x00, b'o', 0x00, b'l',
            0x00, b'd',
        ];
        assert!(
            bytes
                .windows(semibold.len())
                .any(|window| window == semibold),
            "bundled face names SemiBold"
        );
        assert!(inter_license().contains("SIL Open Font License"));
    }

    #[test]
    fn settings_shows_one_page_header_in_the_title_step() {
        let headers = settings_page_headers();
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].family, "Inter");
        assert_eq!(headers[0].weight, 600);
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
        assert_eq!(meta.color, SurfaceColor::Opaque(0x94_A3_B8));
        assert_eq!(settings_body().color, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn settings_cards_are_one_navy_family_surface() {
        let card = settings_card();
        assert_eq!(card, SurfaceColor::Opaque(0x16_24_4C));
        assert_ne!(card, SurfaceColor::Opaque(0xF5_C5_42));
        assert_ne!(card, SurfaceColor::Opaque(0x2D_D4_BF));
    }

    #[test]
    fn settings_commit_or_enter_is_the_filled_gold_button() {
        let paint = settings_action(SettingsAction::CommitOrEnter);
        assert_eq!(paint.background, Some(SurfaceColor::Opaque(0xF5_C5_42)));
        assert_eq!(paint.text, SurfaceColor::Opaque(0x09_10_24));
    }

    #[test]
    fn other_settings_actions_are_text() {
        let paint = settings_action(SettingsAction::Other);
        assert_eq!(paint.background, None);
        assert_eq!(paint.text, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn settings_front_surface_shows_at_most_one_filled_gold_button() {
        let paints = settings_front_actions(&[
            SettingsAction::CommitOrEnter,
            SettingsAction::Other,
            SettingsAction::CommitOrEnter,
        ]);
        assert_eq!(paints[0].background, Some(SurfaceColor::Opaque(0xF5_C5_42)));
        assert_eq!(paints[1].background, None);
        assert_eq!(paints[2].background, None);
    }

    #[test]
    fn settings_warning_stays_a_status_color() {
        assert_eq!(
            settings_status(SettingsStatus::Warning),
            SurfaceColor::Opaque(0xFB_BF_24)
        );
        assert_ne!(
            settings_status(SettingsStatus::Warning),
            SurfaceColor::Opaque(0xF5_C5_42)
        );
    }

    #[test]
    fn settings_error_stays_a_status_color() {
        assert_eq!(
            settings_status(SettingsStatus::Error),
            SurfaceColor::Opaque(0xF8_71_71)
        );
        assert_ne!(
            settings_status(SettingsStatus::Error),
            SurfaceColor::Opaque(0xF5_C5_42)
        );
    }

    #[test]
    fn selected_settings_choice_is_a_quiet_gold_tint() {
        let paint = settings_choice(NavigationState::Active);
        assert_eq!(paint.background, Some(SurfaceColor::Wash(0xF5C5_4233)));
        assert_ne!(paint.background, Some(SurfaceColor::Opaque(0xF5_C5_42)));
    }

    #[test]
    fn teal_is_not_a_settings_chrome_role() {
        assert_eq!(
            settings_chrome(),
            &[
                SurfaceColor::Opaque(0x09_10_24),
                SurfaceColor::Opaque(0x16_24_4C),
                SurfaceColor::Opaque(0xF8_FA_FC),
                SurfaceColor::Opaque(0x94_A3_B8),
                SurfaceColor::Wash(0xF5C5_4233),
                SurfaceColor::Opaque(0xF5_C5_42),
                SurfaceColor::Opaque(0xFB_BF_24),
                SurfaceColor::Opaque(0xF8_71_71),
            ]
        );
    }

    #[test]
    fn today_cards_are_one_navy_surface_step() {
        assert_eq!(today_card(), SurfaceColor::Opaque(0x11_1C_3D));
        assert_ne!(today_card(), SurfaceColor::Opaque(0xF5_C5_42));
        assert_ne!(today_card(), SurfaceColor::Opaque(0x2D_D4_BF));
        assert_ne!(today_card(), ChromeRole::Navy.color());
    }

    #[test]
    fn today_commit_action_is_a_filled_gold_button() {
        let paints = today_action_paints(&[TodayAction::CommitOrEnter]);
        assert_eq!(
            paints,
            vec![ActionPaint {
                fill: Some(SurfaceColor::Opaque(0xF5_C5_42)),
                text: SurfaceColor::Opaque(0x09_10_24),
            }]
        );
    }

    #[test]
    fn today_other_actions_are_text() {
        let paints = today_action_paints(&[TodayAction::Other]);
        assert_eq!(
            paints,
            vec![ActionPaint {
                fill: None,
                text: SurfaceColor::Opaque(0xF8_FA_FC),
            }]
        );
    }

    #[test]
    fn today_without_a_commit_action_has_no_filled_gold() {
        let paints = today_action_paints(&[TodayAction::Other, TodayAction::Other]);
        assert_eq!(
            paints,
            vec![
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF8_FA_FC),
                },
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF8_FA_FC),
                },
            ]
        );
    }

    #[test]
    fn today_shows_at_most_one_filled_gold_button() {
        let paints = today_action_paints(&[
            TodayAction::CommitOrEnter,
            TodayAction::Other,
            TodayAction::CommitOrEnter,
        ]);
        assert_eq!(
            paints,
            vec![
                ActionPaint {
                    fill: Some(SurfaceColor::Opaque(0xF5_C5_42)),
                    text: SurfaceColor::Opaque(0x09_10_24),
                },
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF8_FA_FC),
                },
                ActionPaint {
                    fill: None,
                    text: SurfaceColor::Opaque(0xF8_FA_FC),
                },
            ]
        );
    }

    #[test]
    fn today_keeps_the_slot_agenda_and_unread_column() {
        let arrangement = today_arrangement();
        assert_eq!(arrangement.main, [TodayRegion::Slot, TodayRegion::Agenda]);
        assert_eq!(arrangement.beside, TodayRegion::Unread);
    }

    #[test]
    fn inter_ships_with_the_app_under_the_open_font_license() {
        let bytes = inter_regular();
        assert!(bytes.len() > 20_000);
        let magic = &bytes[..4];
        assert!(
            magic == [0x00, 0x01, 0x00, 0x00] || magic == *b"OTTO",
            "bundled face is an OpenType font"
        );
        let inter_utf16_be = [0x00, b'I', 0x00, b'n', 0x00, b't', 0x00, b'e', 0x00, b'r'];
        assert!(
            bytes
                .windows(inter_utf16_be.len())
                .any(|window| window == inter_utf16_be),
            "bundled face names Inter"
        );
        assert!(inter_license().contains("SIL Open Font License"));
    }
}
