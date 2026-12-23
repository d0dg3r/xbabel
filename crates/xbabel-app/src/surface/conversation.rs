use super::*;

#[cfg_attr(not(test), allow(dead_code))]
pub fn conversation_transcript() -> TranscriptLayout {
    TranscriptLayout {
        stacked_lines: true,
        line_background: None,
        content_max_measure_px: shell_geometry().content_max_measure_px,
    }
}

/// Own messages use the quiet gold wash. Other messages use the card surface.
#[cfg_attr(not(test), allow(dead_code))]
pub fn message_bubble(side: MessageSide) -> MessageBubblePaint {
    let background = match side {
        MessageSide::Own => ChromeRole::QuietGoldTint.color(),
        MessageSide::Other => ChromeRole::Card.color(),
    };
    MessageBubblePaint { background }
}

/// The code card sits on the card surface. The source is monospace.
/// A known language uses the muted syntax colors. An unknown language stays plain.
#[cfg_attr(not(test), allow(dead_code))]
pub fn code_block_card(language: Option<&str>) -> CodeBlockCardPaint {
    CodeBlockCardPaint {
        surface: ChromeRole::Card.color(),
        source_family: "monospace",
        syntax_colors: if language.is_some() { CODE_SYNTAX } else { &[] },
        copy_fill: None,
        copy_text: ChromeRole::Text.color(),
    }
}

/// Splits a known-language source into muted syntax spans.
/// An unknown language stays one plain span.
pub fn code_syntax_spans(source: &str, language: Option<&str>) -> Vec<CodeSyntaxSpan> {
    if language.is_none() {
        return vec![CodeSyntaxSpan {
            text: source.to_string(),
            color: None,
        }];
    }
    let mut spans = Vec::new();
    let mut rest = source;
    while !rest.is_empty() {
        let ch = rest.chars().next().expect("remaining source");
        let (kind, len) = if ch.is_ascii_alphabetic() || ch == '_' {
            (
                0,
                rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .unwrap_or(rest.len()),
            )
        } else if ch.is_ascii_digit() {
            (
                1,
                rest.find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(rest.len()),
            )
        } else {
            (
                2,
                rest.find(|c: char| c.is_ascii_alphanumeric() || c == '_')
                    .unwrap_or(rest.len()),
            )
        };
        let (text, tail) = rest.split_at(len);
        spans.push(CodeSyntaxSpan {
            text: text.to_string(),
            color: Some(CODE_SYNTAX[kind]),
        });
        rest = tail;
    }
    spans
}

/// The syntax spans of `source`, one row per source line: a row lays out side by side, the
/// rows stack, so a newline never sits inside a span of a wrapping row.
pub fn code_syntax_lines(source: &str, language: Option<&str>) -> Vec<Vec<CodeSyntaxSpan>> {
    let mut lines = vec![Vec::new()];
    for span in code_syntax_spans(source, language) {
        for (at, piece) in span.text.split('\n').enumerate() {
            if at > 0 {
                lines.push(Vec::new());
            }
            if !piece.is_empty() {
                lines
                    .last_mut()
                    .expect("a current line")
                    .push(CodeSyntaxSpan {
                        text: piece.to_string(),
                        color: span.color,
                    });
            }
        }
    }
    lines
}

/// A message column with no commit or enter exposes no filled gold role.
#[cfg_attr(not(test), allow(dead_code))]
pub fn message_column_actions(actions: &[MessageColumnAction]) -> Vec<ActionPaint> {
    actions
        .iter()
        .map(|action| match action {
            MessageColumnAction::Other => ActionPaint {
                fill: None,
                text: ChromeRole::Text.color(),
            },
        })
        .collect()
}

pub fn status(role: StatusRole) -> StatusPaint {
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

pub fn status_banner_paint(role: StatusRole) -> StatusBannerPaint {
    let text = status(role).color;
    let rgb = match text {
        SurfaceColor::Opaque(hex) => hex & 0x00FF_FFFF,
        SurfaceColor::Wash(hex) => (hex >> 8) & 0x00FF_FFFF,
    };
    StatusBannerPaint {
        background: SurfaceColor::Wash((rgb << 8) | 0x1F),
        border: SurfaceColor::Wash((rgb << 8) | 0x4D),
        text,
    }
}

pub fn chat_list_pane_geometry() -> ChatListPaneGeometry {
    ChatListPaneGeometry {
        width_px: 300,
        panel_bg: ObsidianElevation::Panel.color(),
        selected_row_bg: ObsidianElevation::Elevated.color(),
        selected_indicator_width_px: 2,
        selected_indicator_color: ObsidianAccent::Champagne.color(),
        unread_dot_size_px: 7,
        unread_dot_color: ObsidianAccent::Champagne.color(),
        avatar_size_px: 34,
        provider_micro_badge_size_px: 15,
        presence_dot_size_px: 8,
        timestamp_font_family: "JetBrains Mono",
    }
}

pub fn pro_stream_layout() -> ProStreamLayout {
    ProStreamLayout {
        left_aligned: true,
        max_measure_px: 880,
        canvas_bg: ObsidianElevation::Workspace.color(),
        gutter_width_px: 30,
        row_gap_px: 2,
        grouped_pad_top_px: 2,
        grouped_pad_bottom_px: 4,
        avatar_size_px: 30,
        timestamp_font_family: "JetBrains Mono",
    }
}

pub fn pro_stream_message(side: MessageSide) -> ProStreamMessagePaint {
    match side {
        MessageSide::Own => ProStreamMessagePaint {
            background: Some(ObsidianAccent::SubtleWash.color()),
            accent_bar_width_px: 2,
            accent_bar_color: Some(ObsidianAccent::Champagne.color()),
            author_color: ObsidianAccent::Champagne.color(),
            body_color: SurfaceColor::Opaque(0xE2_E7_EF),
            timestamp_color: ObsidianText::Muted.color(),
        },
        MessageSide::Other => ProStreamMessagePaint {
            background: None,
            accent_bar_width_px: 2,
            accent_bar_color: None,
            author_color: ObsidianText::Primary.color(),
            body_color: SurfaceColor::Opaque(0xE2_E7_EF),
            timestamp_color: ObsidianText::Muted.color(),
        },
    }
}

pub fn pro_stream_code_card(language: Option<&str>) -> ProStreamCodeCardPaint {
    ProStreamCodeCardPaint {
        body_bg: ObsidianElevation::CodeBody.color(),
        header_bg: ObsidianElevation::Elevated.color(),
        border: ObsidianBorder::Default.color(),
        header_divider: ObsidianBorder::Subtle.color(),
        source_family: "JetBrains Mono",
        language_color: ObsidianText::Muted.color(),
        copy_text: ObsidianText::Secondary.color(),
        copied_text: ObsidianAccent::Champagne.color(),
        syntax_colors: if language.is_some() { CODE_SYNTAX } else { &[] },
    }
}

pub fn composer_surface(focused: bool) -> ComposerSurfacePaint {
    ComposerSurfacePaint {
        background: ObsidianElevation::Elevated.color(),
        border: if focused {
            ObsidianAccent::Border.color()
        } else {
            ObsidianBorder::Default.color()
        },
        focus_ring: focused.then(|| ObsidianAccent::SubtleWash.color()),
        identity_divider: ObsidianBorder::Subtle.color(),
        identity_text: ObsidianText::Muted.color(),
        identity_account_text: ObsidianText::Secondary.color(),
        send_fill: ObsidianAccent::Champagne.color(),
        send_text: ObsidianAccent::OnChampagne.color(),
        draft_banner_bg: ObsidianElevation::Elevated.color(),
        draft_banner_border: ObsidianAccent::Border.color(),
        draft_badge_bg: ObsidianAccent::Tint.color(),
        draft_badge_text: ObsidianAccent::Champagne.color(),
    }
}

pub fn context_inspector_surface() -> ContextInspectorSurface {
    ContextInspectorSurface {
        width_px: 304,
        panel_bg: ObsidianElevation::Panel.color(),
        card_bg: ObsidianElevation::Elevated.color(),
        card_hover_bg: ObsidianElevation::Hover.color(),
        border_left: ObsidianBorder::Subtle.color(),
        card_border: ObsidianBorder::Subtle.color(),
        card_hover_border: ObsidianBorder::Default.color(),
        header_height_px: 52,
        avatar_size_px: 42,
        event_bar_width_px: 3,
        default_event_bar_color: ObsidianAccent::Champagne.color(),
        mono_font_family: "JetBrains Mono",
    }
}

/// When a message in the stream folds behind «Show more».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamMessageFold {
    /// Rendered lines shown before the fold.
    pub max_lines: usize,
    /// Characters of a body line at the stream measure before it wraps.
    pub chars_per_line: usize,
}

pub fn stream_message_fold() -> StreamMessageFold {
    StreamMessageFold {
        max_lines: 12,
        chars_per_line: 110,
    }
}

/// Rendered lines of a message body: each paragraph wraps at the stream measure.
pub fn stream_message_rendered_lines(body: &str) -> usize {
    let per_line = stream_message_fold().chars_per_line;
    body.lines()
        .map(|line| line.chars().count().div_ceil(per_line).max(1))
        .sum()
}

/// A body longer than the fold threshold folds until the user expands it.
pub fn stream_message_folds(body: &str) -> bool {
    stream_message_rendered_lines(body) > stream_message_fold().max_lines
}

/// Largest box an image in the stream may take.
pub const STREAM_IMAGE_MAX_WIDTH_PX: f32 = 480.0;
pub const STREAM_IMAGE_MAX_HEIGHT_PX: f32 = 360.0;

/// The whole image at its own aspect ratio, scaled down to fit 480 × 360 and never scaled up.
pub fn stream_image_size(width: u32, height: u32) -> (f32, f32) {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let scale = (STREAM_IMAGE_MAX_WIDTH_PX / w)
        .min(STREAM_IMAGE_MAX_HEIGHT_PX / h)
        .min(1.0);
    (w * scale, h * scale)
}

/// A button of the open **Conversation**'s header, in the order they stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConversationHeaderAction {
    Call,
    Video,
    Summary,
    Translate,
    Mails,
    Inspector,
}

/// Measures of the header; the view paints with the same numbers the layout counts with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConversationHeaderGeometry {
    pub height_px: f32,
    pub pad_px: f32,
    /// Side padding once every action that may move has moved and the title still lacks room.
    pub tight_pad_px: f32,
    pub button_px: f32,
    pub button_gap_px: f32,
    pub avatar_px: f32,
    /// Between back, avatar and title.
    pub lead_gap_px: f32,
    /// Between the title and the buttons.
    pub side_gap_px: f32,
    pub title_min_px: f32,
}

pub fn conversation_header_geometry() -> ConversationHeaderGeometry {
    ConversationHeaderGeometry {
        height_px: 52.,
        pad_px: 20.,
        tight_pad_px: 12.,
        button_px: 26.,
        button_gap_px: 6.,
        avatar_px: 30.,
        lead_gap_px: 10.,
        side_gap_px: 12.,
        title_min_px: 160.,
    }
}

/// Which header actions show as buttons and which stand in the overflow menu.
#[derive(Clone, Debug, PartialEq)]
pub struct ConversationHeaderLayout {
    pub direct: Vec<ConversationHeaderAction>,
    pub menu: Vec<ConversationHeaderAction>,
    pub pad_px: f32,
}

/// The header at `header_width_px` with a title that is `title_width_px` long. The title keeps
/// `title_min_px`, or its own width if that is shorter. **Babelfish** gives way first, then the
/// mails of the person, then the inspector switch; back, call and video always stay.
pub fn conversation_header_layout(
    header_width_px: f32,
    title_width_px: f32,
    actions: &[ConversationHeaderAction],
) -> ConversationHeaderLayout {
    use ConversationHeaderAction::{Inspector, Mails, Summary, Translate};
    let geometry = conversation_header_geometry();
    let wanted = title_width_px.min(geometry.title_min_px);
    let with_moved = |moved: &[ConversationHeaderAction]| {
        let (menu, direct) = actions
            .iter()
            .copied()
            .partition(|action| moved.contains(action));
        ConversationHeaderLayout {
            direct,
            menu,
            pad_px: geometry.pad_px,
        }
    };
    let steps: [&[ConversationHeaderAction]; 4] = [
        &[],
        &[Summary, Translate],
        &[Summary, Translate, Mails],
        &[Summary, Translate, Mails, Inspector],
    ];
    steps
        .into_iter()
        .map(with_moved)
        .find(|layout| geometry.title_room_px(header_width_px, layout) >= wanted)
        .unwrap_or_else(|| ConversationHeaderLayout {
            pad_px: geometry.tight_pad_px,
            ..with_moved(steps[3])
        })
}

impl ConversationHeaderGeometry {
    /// What padding, back, avatar, gaps and buttons leave for the title.
    fn title_room_px(&self, header_width_px: f32, layout: &ConversationHeaderLayout) -> f32 {
        let buttons = layout.direct.len() + usize::from(!layout.menu.is_empty());
        let buttons_px =
            buttons as f32 * (self.button_px + self.button_gap_px) - self.button_gap_px;
        let lead_px = self.button_px + self.avatar_px + 2. * self.lead_gap_px;
        header_width_px - 2. * layout.pad_px - lead_px - self.side_gap_px - buttons_px
    }
}
