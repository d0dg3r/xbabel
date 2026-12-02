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

/// Chats, the person sheet opened from a participant, and Calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellPage {
    Chats,
    PersonSheet,
    Calls,
}

/// Inter steps the shell paints. Title is Semibold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeStep {
    Title,
    Body,
    Meta,
}

/// One Inter step the shell can paint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeFace {
    pub family: &'static str,
    pub weight: u16,
    pub size_px: u16,
    pub muted: bool,
    pub color: SurfaceColor,
}

pub fn type_step(step: TypeStep) -> TypeFace {
    let ink = SurfaceColor::Opaque(0xF8_FA_FC);
    match step {
        TypeStep::Title => TypeFace {
            family: "Inter",
            weight: 600,
            size_px: 20,
            muted: false,
            color: ink,
        },
        TypeStep::Body => TypeFace {
            family: "Inter",
            weight: 400,
            size_px: 14,
            muted: false,
            color: ink,
        },
        TypeStep::Meta => TypeFace {
            family: "Inter",
            weight: 400,
            size_px: 12,
            muted: true,
            color: SurfaceColor::Opaque(0x94_A3_B8),
        },
    }
}

/// Chrome for one of those pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageShell {
    pub header_count: u8,
    pub header: TypeFace,
    pub steps: [TypeStep; 3],
    pub card: SurfaceColor,
}

pub fn page_shell(_page: ShellPage) -> PageShell {
    PageShell {
        header_count: 1,
        header: type_step(TypeStep::Title),
        steps: [TypeStep::Title, TypeStep::Body, TypeStep::Meta],
        card: SurfaceColor::Opaque(0x16_24_4C),
    }
}

/// An action on Chats, the person sheet, or Calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellAction {
    Send,
    PlaceCall,
    Refresh,
    Summarize,
    Translate,
    OpenPerson,
    Back,
    Answer,
    Reject,
    Mute,
    Hangup,
    ClosePerson,
}

/// How one of those actions is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionPaint {
    pub action: ShellAction,
    pub background: Option<SurfaceColor>,
    pub text: SurfaceColor,
}

pub fn paint_actions(actions: &[ShellAction]) -> Vec<ActionPaint> {
    let gold = SurfaceColor::Opaque(0xF5_C5_42);
    let on_gold = SurfaceColor::Opaque(0x0B_13_2B);
    let text = SurfaceColor::Opaque(0xF8_FA_FC);
    let mut filled = false;
    actions
        .iter()
        .copied()
        .map(|action| {
            let commit = matches!(action, ShellAction::Send | ShellAction::Answer);
            if commit && !filled {
                filled = true;
                ActionPaint {
                    action,
                    background: Some(gold),
                    text: on_gold,
                }
            } else {
                ActionPaint {
                    action,
                    background: None,
                    text,
                }
            }
        })
        .collect()
}

/// The chat thread stays a stack of lines. This pass does not put it on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscriptLayout {
    pub stacked_lines: bool,
    pub line_background: Option<SurfaceColor>,
}

pub fn conversation_transcript() -> TranscriptLayout {
    TranscriptLayout {
        stacked_lines: true,
        line_background: None,
    }
}

/// Warning and error mark the state. They are not a filled button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusRole {
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusPaint {
    pub color: SurfaceColor,
    pub button_background: Option<SurfaceColor>,
}

pub fn status(role: StatusRole) -> StatusPaint {
    match role {
        StatusRole::Warning => StatusPaint {
            color: SurfaceColor::Opaque(0xFB_BF_24),
            button_background: None,
        },
        StatusRole::Error => StatusPaint {
            color: SurfaceColor::Opaque(0x7F_1D_1D),
            button_background: None,
        },
    }
}

/// One Inter step on the Drafts shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeRole {
    pub family: &'static str,
    pub weight: u16,
    pub size_px: u16,
    pub color: SurfaceColor,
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
    fn chats_person_sheet_and_calls_each_show_one_page_header() {
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).header_count, 1);
        }
    }

    #[test]
    fn page_header_is_the_inter_semibold_title_step() {
        let title = type_step(TypeStep::Title);
        assert_eq!(title.family, "Inter");
        assert_eq!(title.weight, 600);
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).header, title);
        }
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
        let semibold_utf16_be = [
            0x00, b'S', 0x00, b'e', 0x00, b'm', 0x00, b'i', 0x00, b'B', 0x00, b'o', 0x00, b'l',
            0x00, b'd',
        ];
        assert!(
            bytes
                .windows(semibold_utf16_be.len())
                .any(|window| window == semibold_utf16_be),
            "bundled face names SemiBold"
        );
        assert!(inter_license().contains("SIL Open Font License"));
    }

    #[test]
    fn body_step_is_inter_regular() {
        let body = type_step(TypeStep::Body);
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
        assert!(!body.muted);
    }

    #[test]
    fn meta_step_is_inter_regular_smaller_and_muted() {
        let body = type_step(TypeStep::Body);
        let meta = type_step(TypeStep::Meta);
        assert_eq!(meta.family, "Inter");
        assert_eq!(meta.weight, 400);
        assert_eq!(body.size_px, 14);
        assert_eq!(meta.size_px, 12);
        assert!(meta.muted);
        assert_eq!(meta.color, SurfaceColor::Opaque(0x94_A3_B8));
    }

    #[test]
    fn chats_person_sheet_and_calls_use_the_three_inter_steps() {
        let steps = [TypeStep::Title, TypeStep::Body, TypeStep::Meta];
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).steps, steps);
        }
    }

    #[test]
    fn chats_person_sheet_and_calls_share_one_navy_card() {
        let card = SurfaceColor::Opaque(0x16_24_4C);
        for page in [ShellPage::Chats, ShellPage::PersonSheet, ShellPage::Calls] {
            assert_eq!(page_shell(page).card, card);
        }
        assert_ne!(card, ChromeRole::Navy.color());
        assert_ne!(card, SurfaceColor::Opaque(0xF5_C5_42));
    }

    #[test]
    fn sending_a_chat_is_the_filled_gold_commit() {
        let paint = paint_actions(&[ShellAction::Send]);
        assert_eq!(paint.len(), 1);
        assert_eq!(paint[0].action, ShellAction::Send);
        assert_eq!(paint[0].background, Some(SurfaceColor::Opaque(0xF5_C5_42)));
        assert_eq!(paint[0].text, SurfaceColor::Opaque(0x0B_13_2B));
    }

    #[test]
    fn answering_a_call_is_the_filled_gold_enter() {
        let paint = paint_actions(&[ShellAction::Answer]);
        assert_eq!(paint.len(), 1);
        assert_eq!(paint[0].action, ShellAction::Answer);
        assert_eq!(paint[0].background, Some(SurfaceColor::Opaque(0xF5_C5_42)));
        assert_eq!(paint[0].text, SurfaceColor::Opaque(0x0B_13_2B));
    }

    #[test]
    fn other_actions_on_chats_the_person_sheet_and_calls_are_text() {
        let text = SurfaceColor::Opaque(0xF8_FA_FC);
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
    fn a_surface_shows_at_most_one_filled_gold_button() {
        let gold = SurfaceColor::Opaque(0xF5_C5_42);
        let paint = paint_actions(&[ShellAction::Answer, ShellAction::Send]);
        assert_eq!(paint.len(), 2);
        let filled = paint
            .iter()
            .filter(|item| item.background == Some(gold))
            .count();
        assert_eq!(filled, 1);
        assert_eq!(paint[0].action, ShellAction::Answer);
        assert_eq!(paint[0].background, Some(gold));
        assert_eq!(paint[1].background, None);
        assert_eq!(paint[1].text, SurfaceColor::Opaque(0xF8_FA_FC));
    }

    #[test]
    fn conversation_transcript_keeps_its_layout() {
        let transcript = conversation_transcript();
        assert!(transcript.stacked_lines);
        assert_eq!(transcript.line_background, None);
    }

    #[test]
    fn warning_on_these_surfaces_stays_a_status_color() {
        let warning = status(StatusRole::Warning);
        assert_eq!(warning.color, SurfaceColor::Opaque(0xFB_BF_24));
        assert_eq!(warning.button_background, None);
    }

    #[test]
    fn error_on_these_surfaces_stays_a_status_color() {
        let error = status(StatusRole::Error);
        assert_eq!(error.color, SurfaceColor::Opaque(0x7F_1D_1D));
        assert_eq!(error.button_background, None);
    }

    #[test]
    fn drafts_page_header_is_inter_semibold() {
        let header = drafts_shell(DraftsFront::Enter).page_header;
        assert_eq!(header.family, "Inter");
        assert_eq!(header.weight, 600);
    }

    #[test]
    fn drafts_body_is_inter_regular() {
        let body = drafts_shell(DraftsFront::Enter).body;
        assert_eq!(body.family, "Inter");
        assert_eq!(body.weight, 400);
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
