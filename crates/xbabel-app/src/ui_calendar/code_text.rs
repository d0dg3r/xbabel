//! The source of a **CodeBlock** as one text with coloured ranges. One element for the whole
//! source: an element for each word made a stream with much code slow to lay out.

use std::ops::Range;
use std::sync::Arc;

use crate::gpui::{HighlightStyle, SharedString, StyledText};
use crate::surface::SurfaceColor;

pub(super) fn code_text(source: &Arc<str>, colours: &[(Range<usize>, SurfaceColor)]) -> StyledText {
    StyledText::new(SharedString::from(Arc::clone(source))).with_highlights(
        colours
            .iter()
            .map(|(range, colour)| {
                let style = HighlightStyle {
                    color: Some(super::surface_rgba(*colour).into()),
                    ..HighlightStyle::default()
                };
                (range.clone(), style)
            })
            .collect::<Vec<_>>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpui::{
        Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, TestAppContext,
        Window, div,
    };

    struct Sources;

    impl Render for Sources {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let drawn = |name: &'static str, source: &str| {
                let colours = crate::surface::code_syntax_colours(source, Some("rust"));
                div()
                    .debug_selector(move || name.into())
                    .child(code_text(&source.into(), &colours))
            };
            div()
                .flex()
                .flex_col()
                .child(drawn("one", "if ok {"))
                .child(drawn("three", "if ok {\n    go();\n}"))
        }
    }

    #[test]
    fn a_code_block_draws_one_row_per_source_line() {
        let mut app = TestAppContext::single();
        app.update(gpui_kit::init);
        let (_, window) = app.add_window_view(|_, _| Sources);
        window.run_until_parked();
        let one = window.debug_bounds("one").expect("drawn").size.height;
        let three = window.debug_bounds("three").expect("drawn").size.height;
        assert_eq!(three, one * 3.);
    }
}
