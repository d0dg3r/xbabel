//! The **In-Call-Chat** column in a companion widget: the message lines scroll inside the
//! widget, and the composer below them stays in view whatever the widget's height.

use super::*;

/// How tall the slot of a companion widget is, and so how its body is sized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WidgetBodyHeight {
    /// The slot has a height of its own (the bottom slot, a single widget on the right): the
    /// body fills the height left under the header.
    Slot,
    /// The slot is as tall as its content (two widgets on the right): so is the body.
    Content,
}

/// The body under a companion widget header. In a slot of its own height the body is laid
/// out at that height without measuring its content first, so a scroll inside it ends at the
/// widget's edge; measuring the content of every docked widget doubled the draw time of Calls.
pub(super) fn cockpit_widget_body(
    tag: &str,
    body: AnyElement,
    height: WidgetBodyHeight,
) -> impl IntoElement {
    let name = format!("cockpit-body-{tag}");
    let frame = div()
        .id(name.clone())
        .debug_selector(move || name.clone())
        .flex_1()
        .min_h_0()
        .min_w_0();
    match height {
        WidgetBodyHeight::Slot => frame
            .relative()
            .child(v_flex().absolute().top_0().left_0().size_full().child(body)),
        WidgetBodyHeight::Content => frame.child(body),
    }
}

/// The **In-Call-Chat** column: `notes` above the lines (meeting chat link, error, typing),
/// the lines in a scroll owned by `scroll`, and the composer at the bottom.
pub(super) fn cockpit_chat_column(
    notes: AnyElement,
    lines: Vec<AnyElement>,
    scroll: &ScrollHandle,
    composer: AnyElement,
) -> Div {
    v_flex()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(div().flex_none().child(notes))
        .child(
            v_flex()
                .id("cockpit-chat-lines")
                .flex_1()
                .min_h_0()
                .gap_1()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .children(lines),
        )
        .child(
            div()
                .flex_none()
                .debug_selector(|| "cockpit-chat-composer".into())
                .child(composer),
        )
}

/// What the **Call** cockpit view keeps between frames: whether the camera strip is collapsed,
/// how large the tiles were painted,
/// and the **In-Call-Chat** scroll with the line count it showed last.
#[derive(Default)]
pub(crate) struct CockpitUiState {
    pub(crate) camera_strip_collapsed: bool,
    pub(super) timer_choices_open: bool,
    pub(super) drawn_tiles: super::drawn_tiles::DrawnTiles,
    chat_scroll: ScrollHandle,
    chat_shown_lines: usize,
}

impl CockpitUiState {
    /// The chat scroll for a frame showing `line_count` lines. Lines that arrived while the
    /// reader stood at the newest line scroll the chat down to them.
    pub(super) fn chat_scroll(&mut self, line_count: usize) -> ScrollHandle {
        let below = self.chat_scroll.max_offset().y + self.chat_scroll.offset().y;
        let reader = if below <= px(1.) {
            ChatReader::AtNewestLine
        } else {
            ChatReader::ScrolledUp
        };
        if follows_newest_line(self.chat_shown_lines, line_count, reader) {
            self.chat_scroll.scroll_to_bottom();
        }
        self.chat_shown_lines = line_count;
        self.chat_scroll.clone()
    }
}

/// Where the reader of the **In-Call-Chat** stood in the last frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChatReader {
    AtNewestLine,
    ScrolledUp,
}

/// Whether the chat scrolls to its newest line this frame: when lines arrived and the reader
/// stood at the newest line.
pub(super) fn follows_newest_line(
    shown_lines: usize,
    line_count: usize,
    reader: ChatReader,
) -> bool {
    line_count > shown_lines && reader == ChatReader::AtNewestLine
}

#[cfg(test)]
mod tests {
    use super::{
        ChatReader, WidgetBodyHeight, cockpit_chat_column, cockpit_widget_body, follows_newest_line,
    };
    use gpui::{
        AnyElement, Context, IntoElement, ParentElement, Render, ScrollHandle, Styled,
        TestAppContext, Window, div, px,
    };

    const PANEL_HEIGHT: f32 = 200.;

    /// A chat widget `PANEL_HEIGHT` tall holding `line_count` lines of 40px each.
    struct ShortChatWidget {
        line_count: usize,
        scroll: ScrollHandle,
    }

    impl Render for ShortChatWidget {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let lines: Vec<AnyElement> = (0..self.line_count)
                .map(|_| div().h(px(40.)).into_any_element())
                .collect();
            div()
                .flex()
                .flex_col()
                .w(px(400.))
                .h(px(PANEL_HEIGHT))
                .child(cockpit_widget_body(
                    "chat",
                    cockpit_chat_column(
                        div().into_any_element(),
                        lines,
                        &self.scroll,
                        div().h(px(30.)).into_any_element(),
                    )
                    .into_any_element(),
                    WidgetBodyHeight::Slot,
                ))
        }
    }

    #[test]
    fn the_composer_stays_inside_a_short_chat_widget_with_many_lines() {
        let mut app = TestAppContext::single();
        let (_, window) = app.add_window_view(|_, _| ShortChatWidget {
            line_count: 30,
            scroll: ScrollHandle::new(),
        });
        window.run_until_parked();

        let composer = window
            .debug_bounds("cockpit-chat-composer")
            .expect("composer drawn");
        assert!(
            composer.bottom() <= px(PANEL_HEIGHT),
            "composer at {composer:?}"
        );
    }

    const CONTENT_HEIGHT: f32 = 120.;

    /// Two widgets on the right: the slot has no height of its own, so the panel and its body
    /// take the content's height, inside a column `PANEL_HEIGHT` tall.
    struct ContentHeightWidget;

    impl Render for ContentHeightWidget {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w(px(330.))
                .h(px(PANEL_HEIGHT))
                .child(
                    div().min_h_0().flex().flex_col().child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .child(cockpit_widget_body(
                                "mails",
                                div().h(px(CONTENT_HEIGHT)).into_any_element(),
                                WidgetBodyHeight::Content,
                            )),
                    ),
                )
        }
    }

    #[test]
    fn a_widget_body_in_a_slot_as_tall_as_its_content_is_as_tall_as_its_content() {
        let mut app = TestAppContext::single();
        let (_, window) = app.add_window_view(|_, _| ContentHeightWidget);
        window.run_until_parked();

        let body = window
            .debug_bounds("cockpit-body-mails")
            .expect("body drawn");
        assert_eq!(body.size.height, px(CONTENT_HEIGHT));
    }

    #[test]
    fn a_new_line_brings_a_reader_at_the_newest_line_along() {
        assert!(follows_newest_line(4, 5, ChatReader::AtNewestLine));
    }

    #[test]
    fn a_new_line_leaves_a_reader_who_scrolled_up_in_place() {
        assert!(!follows_newest_line(4, 5, ChatReader::ScrolledUp));
    }
}
