//! The **In-Call-Chat** column in a companion widget: the message lines scroll inside the
//! widget, and the composer below them stays in view whatever the widget's height.

use super::*;

/// The body under a companion widget header: it takes the height the widget has left and
/// hands that height on to its column, so a scroll inside it ends at the widget's edge.
pub(super) fn cockpit_widget_body(tag: &str, body: AnyElement) -> impl IntoElement {
    v_flex()
        .id(format!("cockpit-body-{tag}"))
        .flex_1()
        .min_h_0()
        .min_w_0()
        .child(body)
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
/// and the **In-Call-Chat** scroll with the line count it showed last.
#[derive(Default)]
pub(crate) struct CockpitUiState {
    pub(crate) camera_strip_collapsed: bool,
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
    use super::{ChatReader, cockpit_chat_column, cockpit_widget_body, follows_newest_line};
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

    #[test]
    fn a_new_line_brings_a_reader_at_the_newest_line_along() {
        assert!(follows_newest_line(4, 5, ChatReader::AtNewestLine));
    }

    #[test]
    fn a_new_line_leaves_a_reader_who_scrolled_up_in_place() {
        assert!(!follows_newest_line(4, 5, ChatReader::ScrolledUp));
    }
}
