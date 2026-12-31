//! The avatar beside a message of somebody else: a click opens the card of who wrote it.
//! Hovering does nothing (hub-upstream-ui-ports 39).

use super::*;

/// `avatar` with its click. The click stays here: the message row around it would be selected.
pub(super) fn author_avatar(
    message_id: &str,
    name: String,
    avatar: AnyElement,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Spoken {
    let id = SharedString::from(format!("chat-author-{message_id}"));
    let painted = id.to_string();
    div()
        .spoken(id, Role::Button, name)
        .debug_selector(move || painted)
        .cursor_pointer()
        .child(avatar)
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::author_avatar;
    use gpui::{
        Context, InteractiveElement, IntoElement, Modifiers, ParentElement, Render,
        StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, Window, div, px,
    };

    struct Row {
        opened: Rc<Cell<usize>>,
        selected: Rc<Cell<usize>>,
    }

    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (opened, selected) = (Rc::clone(&self.opened), Rc::clone(&self.selected));
            div()
                .id("row")
                .w(px(300.))
                .h(px(60.))
                .on_click(move |_, _, _| selected.set(selected.get() + 1))
                .child(author_avatar(
                    "1000",
                    "Card of Ada".into(),
                    div().size(px(32.)).into_any_element(),
                    move |_, _| opened.set(opened.get() + 1),
                ))
        }
    }

    #[test]
    fn a_click_opens_the_card_once_and_hovering_does_not() {
        let (opened, selected) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let mut app = TestAppContext::single();
        let window = app.add_window(|_, _| Row {
            opened: Rc::clone(&opened),
            selected: Rc::clone(&selected),
        });
        let mut cx = VisualTestContext::from_window(window.into(), &app);
        cx.run_until_parked();
        let at = cx
            .debug_bounds("chat-author-1000")
            .expect("painted")
            .center();

        cx.simulate_mouse_move(at, None, Modifiers::default());
        assert_eq!((opened.get(), selected.get()), (0, 0));

        cx.simulate_click(at, Modifiers::default());
        assert_eq!((opened.get(), selected.get()), (1, 0));
    }
}
