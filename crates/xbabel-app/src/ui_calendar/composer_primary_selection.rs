//! The text field of a composer with the Linux primary selection: text selected with the mouse
//! lands there, and a middle-click inserts it (hub-upstream-ui-ports ticket 12). The toolkit's
//! field knows only the normal clipboard.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::gpui::{App, ClipboardItem, MouseButton, RenderOnce};

use super::*;

#[derive(IntoElement)]
pub(crate) struct ComposerTextarea {
    pub(crate) draft: Entity<TextareaState>,
    /// What a screen reader calls the field.
    pub(crate) name: SharedString,
}

impl RenderOnce for ComposerTextarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Whether the left button went down in this field and is still held.
        let key = ("composer-textarea", self.draft.entity_id());
        let held = window
            .use_keyed_state(key, cx, |_, _| Rc::new(Cell::new(false)))
            .read(cx)
            .clone();
        let (pressed, released, released_out) = (held.clone(), held.clone(), held);
        let (selected, selected_out) = (self.draft.clone(), self.draft.clone());
        let pasted = self.draft.clone();
        div()
            .w_full()
            // no-role: the field inside is the control.
            .on_mouse_down(MouseButton::Left, move |_, _, _| pressed.set(true))
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                if released.take() {
                    publish_selection(&selected, cx);
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                if released_out.take() {
                    publish_selection(&selected_out, cx);
                }
            })
            .on_mouse_down(MouseButton::Middle, move |_, window, cx| {
                insert_primary(&pasted, window, cx);
            })
            .child(
                Textarea::new(&self.draft)
                    .appearance(false)
                    .aria_label(self.name),
            )
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn publish_selection(draft: &Entity<TextareaState>, cx: &mut App) {
    let selected = draft.read(cx).selected_text().to_string();
    if !selected.is_empty() {
        cx.write_to_primary(ClipboardItem::new_string(selected));
    }
}

/// At the cursor, not at the pointer: the toolkit does not tell which character is there.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn insert_primary(draft: &Entity<TextareaState>, window: &mut Window, cx: &mut App) {
    let Some(text) = cx
        .read_from_primary()
        .and_then(|item| item.text())
        .filter(|text| !text.is_empty())
    else {
        return;
    };
    draft.update(cx, |draft, cx| {
        if draft.is_editable() {
            draft.focus(window, cx);
            draft.insert(text, window, cx);
        }
    });
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn publish_selection(_: &Entity<TextareaState>, _: &mut App) {}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn insert_primary(_: &Entity<TextareaState>, _: &mut Window, _: &mut App) {}

#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, Modifiers,
        MouseButton, ParentElement, Pixels, Point, Render, Styled, Subscription, TestAppContext,
        VisualTestContext, Window, div, point, px,
    };
    use gpui_kit::component::input::{InputEvent, TextareaState};

    use super::ComposerTextarea;

    struct Stage {
        draft: Entity<TextareaState>,
        _enter: Subscription,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(div().debug_selector(|| "field".into()).w(px(400.)).child(
                    ComposerTextarea {
                        name: "Draft".into(),
                        draft: self.draft.clone(),
                    },
                ))
                .child(div().debug_selector(|| "beside".into()).size(px(60.)))
        }
    }

    /// A composer that sends on Enter, as both in the **Hub** do, holding `text`.
    fn on_stage(
        text: &'static str,
        check: impl FnOnce(Entity<TextareaState>, Rc<Cell<usize>>, &mut VisualTestContext),
    ) {
        let mut app = TestAppContext::single();
        app.update(gpui_kit::component::init);
        let sent = Rc::new(Cell::new(0));
        let counted = Rc::clone(&sent);
        let (stage, window) = app.add_window_view(|window, cx| {
            let draft = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(1, 8)
                    .submit_on_enter(true)
                    .default_value(text)
            });
            let enter = cx.subscribe(&draft, move |_, _, event: &InputEvent, _| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    counted.set(counted.get() + 1);
                }
            });
            Stage {
                draft,
                _enter: enter,
            }
        });
        window.run_until_parked();
        window.update(|_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string("clipboard".into()));
            cx.write_to_primary(ClipboardItem::new_string("before".into()));
        });
        let draft = stage.read_with(window, |stage, _| stage.draft.clone());
        check(draft, sent, window);
    }

    fn primary(window: &mut VisualTestContext) -> Option<String> {
        window.update(|_, cx| cx.read_from_primary().and_then(|item| item.text()))
    }

    fn clipboard(window: &mut VisualTestContext) -> Option<String> {
        window.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
    }

    fn value(draft: &Entity<TextareaState>, window: &VisualTestContext) -> String {
        draft.read_with(window, |draft, _| draft.value().to_string())
    }

    fn left_edge(window: &mut VisualTestContext) -> Point<Pixels> {
        let field = window.debug_bounds("field").expect("field");
        point(field.left() + px(1.), field.center().y)
    }

    fn drag(window: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
        window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        window.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
        window.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        window.run_until_parked();
    }

    fn middle_click(window: &mut VisualTestContext) {
        let at = window.debug_bounds("field").expect("field").center();
        window.simulate_mouse_down(at, MouseButton::Middle, Modifiers::default());
        window.simulate_mouse_up(at, MouseButton::Middle, Modifiers::default());
        window.run_until_parked();
    }

    #[test]
    fn text_selected_with_the_mouse_lands_on_the_primary_selection_only() {
        on_stage("hallo welt", |draft, _, window| {
            let from = left_edge(window);
            drag(window, from, from + point(px(300.), px(0.)));

            assert_eq!(primary(window).as_deref(), Some("hallo welt"));
            assert_eq!(clipboard(window).as_deref(), Some("clipboard"));
            assert_eq!(value(&draft, window), "hallo welt");
        });
    }

    #[test]
    fn a_drag_that_ends_beside_the_field_counts_too() {
        on_stage("hallo welt", |_, _, window| {
            let from = left_edge(window);
            window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
            let inside = from + point(px(300.), px(0.));
            window.simulate_mouse_move(inside, Some(MouseButton::Left), Modifiers::default());
            let beside = window.debug_bounds("beside").expect("beside").center();
            window.simulate_mouse_up(beside, MouseButton::Left, Modifiers::default());
            window.run_until_parked();

            let selected = primary(window).expect("primary selection");
            assert!(selected.starts_with("hallo"), "{selected}");
        });
    }

    #[test]
    fn a_click_without_a_selection_leaves_the_primary_selection() {
        on_stage("hallo welt", |_, _, window| {
            let at = left_edge(window);
            window.simulate_click(at, Modifiers::default());
            window.run_until_parked();
            assert_eq!(primary(window).as_deref(), Some("before"));
        });
    }

    /// Another program took the primary selection meanwhile; the text still marked here must not
    /// take it back on a click somewhere else.
    #[test]
    fn a_click_beside_the_field_leaves_the_primary_selection() {
        on_stage("hallo welt", |draft, _, window| {
            window.update(|window, cx| {
                draft.update(cx, |draft, cx| draft.select_all(window, cx));
            });
            let beside = window.debug_bounds("beside").expect("beside").center();
            window.simulate_click(beside, Modifiers::default());
            window.run_until_parked();
            assert_eq!(primary(window).as_deref(), Some("before"));
        });
    }

    #[test]
    fn a_middle_click_inserts_at_the_cursor_and_sends_nothing() {
        on_stage("hallo welt", |draft, sent, window| {
            window.update(|window, cx| {
                cx.write_to_primary(ClipboardItem::new_string("eins\nzwei\n".into()));
                draft.update(cx, |draft, cx| {
                    draft.set_cursor_position(
                        gpui_kit::component::input::Position::new(0, 5),
                        window,
                        cx,
                    );
                });
            });
            middle_click(window);

            assert_eq!(value(&draft, window), "halloeins\nzwei\n welt");
            assert_eq!(sent.get(), 0);
            assert_eq!(clipboard(window).as_deref(), Some("clipboard"));
            window.update(|window, cx| {
                assert!(gpui::Focusable::focus_handle(draft.read(cx), cx).is_focused(window));
            });
        });
    }

    #[test]
    fn a_middle_click_without_a_primary_selection_changes_nothing() {
        on_stage("hallo welt", |draft, sent, window| {
            window.update(|_, cx| cx.write_to_primary(ClipboardItem::new_string(String::new())));
            middle_click(window);
            assert_eq!(value(&draft, window), "hallo welt");
            assert_eq!(sent.get(), 0);
        });
    }

    /// Both composers of the **Hub** use this field.
    #[test]
    fn chats_and_the_call_chat_use_this_field() {
        for (shell, draft) in [
            (include_str!("chat_thread.rs"), "chat_draft"),
            (
                include_str!("../ui_call_cockpit/widgets.rs"),
                "call_chat_draft",
            ),
        ] {
            assert!(shell.contains("ComposerTextarea {"), "{draft}");
            assert!(shell.contains(&format!("draft: self.{draft}.clone()")));
            assert!(!shell.contains(&format!("Textarea::new(&self.{draft})")));
        }
    }
}
