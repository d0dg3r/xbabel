//! A message body in the stream with its links: underlined, the target on hover, one click opens.

use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use crate::gpui::{
    AnyElement, App, HighlightStyle, Hsla, InteractiveElement, InteractiveText, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement as _, Styled as _, StyledText,
    UnderlineStyle, Window, div, px,
};
use crate::spoken::Speak as _;
use xbabel_core::MessageLink;

/// `body` with each of `links` underlined in `color`. Hovering one shows its target; a click on
/// it calls `on_open` with that target and reaches nothing around the text.
pub(super) fn linked_text(
    id: SharedString,
    body: SharedString,
    links: Arc<[MessageLink]>,
    color: Hsla,
    on_open: impl Fn(&str, &mut Window, &mut App) + 'static,
) -> AnyElement {
    if links.is_empty() {
        return body.into_any_element();
    }
    let underlined = HighlightStyle {
        color: Some(color),
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color: Some(color),
            wavy: false,
        }),
        ..HighlightStyle::default()
    };
    let ranges: Vec<Range<usize>> = links.iter().map(|link| link.range.clone()).collect();
    let text = StyledText::new(body.clone()).with_highlights(
        ranges
            .iter()
            .map(|range| (range.clone(), underlined))
            .collect::<Vec<_>>(),
    );
    let hovered = Arc::clone(&links);
    let on_open = Rc::new(on_open);
    // A link inside a text is no element of its own, so a screen reader gets one beside it.
    let stops: Vec<_> = links
        .iter()
        .enumerate()
        .map(|(at, link)| {
            let (target, open) = (link.target.clone(), Rc::clone(&on_open));
            div()
                .spoken(
                    SharedString::from(format!("{id}-link-{at}")),
                    Role::Link,
                    body.get(link.range.clone())
                        .unwrap_or(&link.target)
                        .to_owned(),
                )
                .absolute()
                .top_0()
                .left(px(at as f32))
                .size(px(1.))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    open(&target, window, cx);
                })
        })
        .collect();
    let text = InteractiveText::new(id, text)
        // no-role: `stops` has a control for each link.
        .on_click(ranges, move |clicked, window, cx| {
            cx.stop_propagation();
            on_open(&links[clicked].target, window, cx);
        })
        .tooltip(move |at, window, cx| {
            let target = hovered
                .iter()
                .find(|link| link.range.contains(&at))?
                .target
                .clone();
            Some(
                gpui_kit::component::tooltip::Tooltip::element(move |_, _| {
                    let shown = target.clone();
                    div()
                        .debug_selector(move || format!("stream-link-target {shown}"))
                        .child(target.clone())
                })
                .build(window, cx),
            )
        });
    div()
        .relative()
        .child(text)
        .children(stops)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::Arc;

    use super::linked_text;
    use gpui::{
        Context, InteractiveElement, IntoElement, Modifiers, ParentElement, Render,
        StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, Window, div, point,
        px, rgb,
    };
    use xbabel_core::MessageLink;

    /// A selectable row holding one body whose first word is a link.
    struct Row {
        opened: Rc<RefCell<Vec<String>>>,
        selected: Rc<Cell<usize>>,
    }

    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let links: Arc<[MessageLink]> = Arc::from([MessageLink {
                range: 0..9,
                target: "https://example.org/a".into(),
            }]);
            let opened = Rc::clone(&self.opened);
            let selected = Rc::clone(&self.selected);
            div()
                .id("row")
                .w(px(600.))
                .h(px(100.))
                .on_click(move |_, _, _| selected.set(selected.get() + 1))
                .child(linked_text(
                    "body".into(),
                    "Übersicht und mehr".into(),
                    links,
                    rgb(0xffffff).into(),
                    move |target, _, _| opened.borrow_mut().push(target.to_string()),
                ))
        }
    }

    /// What the links of the row opened.
    type Opened = Rc<RefCell<Vec<String>>>;

    /// The row on screen, what its links opened and how often it was selected.
    fn row(app: &mut TestAppContext) -> (Opened, Rc<Cell<usize>>, &mut VisualTestContext) {
        app.update(gpui_kit::component::init);
        let opened = Rc::new(RefCell::new(Vec::new()));
        let selected = Rc::new(Cell::new(0));
        let view = Row {
            opened: Rc::clone(&opened),
            selected: Rc::clone(&selected),
        };
        let (_, window) = app.add_window_view(|_, _| view);
        window.run_until_parked();
        (opened, selected, window)
    }

    #[test]
    fn a_click_on_a_link_opens_it_and_does_not_select_the_message() {
        let mut app = TestAppContext::single();
        let (opened, selected, window) = row(&mut app);

        window.simulate_click(point(px(8.), px(8.)), Modifiers::default());

        assert_eq!(*opened.borrow(), ["https://example.org/a"]);
        assert_eq!(selected.get(), 0);
    }

    #[test]
    fn a_click_beside_a_link_selects_the_message_and_opens_nothing() {
        let mut app = TestAppContext::single();
        let (opened, selected, window) = row(&mut app);

        window.simulate_click(point(px(500.), px(8.)), Modifiers::default());

        assert_eq!(*opened.borrow(), [""; 0]);
        assert_eq!(selected.get(), 1);
    }

    #[test]
    fn a_link_is_a_control_of_its_own_that_can_be_pressed() {
        let mut app = TestAppContext::single();
        let (opened, selected, window) = row(&mut app);

        crate::spoken::heard::press(window, "Übersich");

        assert_eq!(*opened.borrow(), ["https://example.org/a"]);
        assert_eq!(selected.get(), 0);
    }

    #[test]
    fn hovering_a_link_shows_where_it_leads() {
        let mut app = TestAppContext::single();
        let (_, _, window) = row(&mut app);
        let target = "stream-link-target https://example.org/a";
        assert_eq!(window.debug_bounds(target), None);

        window.simulate_mouse_move(point(px(8.), px(8.)), None, Modifiers::default());
        window
            .executor()
            .advance_clock(std::time::Duration::from_secs(1));
        window.run_until_parked();

        assert!(window.debug_bounds(target).is_some());
    }
}
