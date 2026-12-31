//! The stream's message actions: the bar under a selected message, the edit or reply bar
//! above the composer, the undo bar after a delete, and «Ältere Nachrichten laden». The
//! labels and the work come from the **Hub** (chat-actions-in-the-hub).

use super::*;
use crate::controller::{MessageAction, MessageActionKind};

/// A small text button of the stream.
pub(super) fn stream_link(id: SharedString, label: impl Into<SharedString>) -> Spoken {
    let label = label.into();
    div()
        .spoken(id, Role::Button, label.clone())
        .px(px(6.))
        .py(px(2.))
        .rounded(px(5.))
        .text_size(px(12.))
        .text_color(surface_rgba(surface::ObsidianAccent::Champagne.color()))
        .cursor_pointer()
        .hover(|style| style.bg(surface_rgba(surface::ObsidianElevation::Hover.color())))
        .child(label)
}

/// One action of the bar under a message, with the **Hub**'s label. A click on «Löschen» or
/// «Erinnern» stays here: the message row around the bar would drop the selection, and the
/// question with it.
/// An action that asks first ignores the later clicks of a double click: they would answer a
/// question nobody has read.
fn action_link(
    id: SharedString,
    action: MessageAction,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Spoken {
    let painted = format!("chat-action {}", action.label);
    let stays = matches!(
        action.kind,
        MessageActionKind::Delete | MessageActionKind::Remind
    );
    let asks_first = action.asks_first;
    stream_link(id, action.label)
        .debug_selector(move || painted)
        .on_click(move |click, window, cx| {
            if stays {
                cx.stop_propagation();
            }
            if asks_first && click.click_count() > 1 {
                return;
            }
            on_click(click, window, cx);
        })
}

/// «Text kopieren»: a message that went away in between leaves the clipboard as it is.
fn copy_message_text(text: Option<String>, cx: &mut App) {
    if let Some(text) = text {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }
}

/// A bar with one line and one button.
pub(super) fn stream_bar(id: &'static str, text: String, button: Spoken) -> Spoken {
    h_flex()
        .spoken(id, Role::Status, text.clone())
        .w_full()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .px(px(12.))
        .py(px(6.))
        .rounded(px(8.))
        .bg(surface_rgba(surface::ObsidianElevation::Elevated.color()))
        .border_1()
        .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.5))
                .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                .child(text),
        )
        .child(button)
}

impl XbabelHubView {
    /// The actions under the selected message; `None` for any other message.
    pub(super) fn render_message_action_bar(
        &self,
        message_id: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.hub.selected_open_message() != Some(message_id) {
            return None;
        }
        let actions = self.hub.open_message_actions(message_id);
        if actions.is_empty() {
            return None;
        }
        let links = actions.into_iter().enumerate().map(|(index, action)| {
            let message_id = message_id.to_owned();
            let kind = action.kind;
            let name = self.hub.message_action_spoken(&action);
            let set = match kind {
                MessageActionKind::React(key) => self.hub.open_reaction_is_set(&message_id, key),
                _ => None,
            };
            action_link(
                SharedString::from(format!("chat-action-{message_id}-{index}")),
                action,
                cx.listener(move |this, _, window, cx| {
                    if kind == MessageActionKind::Copy {
                        copy_message_text(this.hub.open_message_copy_text(&message_id), cx);
                    }
                    match this.hub.run_open_message_action(&message_id, kind) {
                        Ok(Some(text)) => this
                            .chat_draft
                            .update(cx, |input, cx| input.set_value(text, window, cx)),
                        Ok(None) => {}
                        Err(err) => this.hub.note_chat_action_error(&err),
                    }
                    cx.notify();
                }),
            )
            .aria_label(name)
            .when_some(set, |link, set| link.aria_toggled(set.into()))
        });
        Some(
            h_flex()
                .flex_wrap()
                .gap(px(4.))
                .pt(px(2.))
                .children(links)
                .into_any_element(),
        )
    }

    /// «Nachricht bearbeiten» or «Antwort an …» with «Abbrechen», above the composer.
    pub(super) fn render_composer_mode_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let bar = self.hub.open_composer_bar()?;
        let cancel = stream_link("chat-composer-mode-cancel".into(), bar.button).on_click(
            cx.listener(|this, _, window, cx| {
                this.hub.cancel_composer_mode();
                this.chat_draft
                    .update(cx, |input, cx| input.set_value("", window, cx));
                cx.notify();
            }),
        );
        Some(stream_bar("chat-composer-mode-bar", bar.text, cancel).into_any_element())
    }

    /// «Nachricht gelöscht» with «Rückgängig», after a delete.
    pub(super) fn render_undo_delete_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let bar = self.hub.open_undo_delete_bar()?;
        let undo = stream_link("chat-undo-delete".into(), bar.button).on_click(cx.listener(
            |this, _, _, cx| {
                if let Err(err) = this.hub.undo_open_delete() {
                    this.hub.note_chat_action_error(&err);
                }
                cx.notify();
            },
        ));
        Some(stream_bar("chat-undo-delete-bar", bar.text, undo).into_any_element())
    }

    /// «Ältere Nachrichten laden» at the top of a Teams stream.
    pub(super) fn render_older_messages_button(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let label = self.hub.older_messages_label()?;
        Some(
            h_flex()
                .w_full()
                .justify_center()
                .child(
                    stream_link("chat-load-older".into(), label).on_click(cx.listener(
                        |this, _, _, cx| {
                            if let Err(err) = this.hub.load_older_open_lines() {
                                this.hub.note_chat_action_error(&err);
                            }
                            cx.notify();
                        },
                    )),
                )
                .into_any_element(),
        )
    }

    /// Before a frame draws the composer: a submitted edit leaves it with its
    /// **Conversation** and comes back there if it was not saved. Not deferred, so no Enter
    /// reaches the old text.
    pub(crate) fn sync_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.chat_draft.read(cx).value();
        if let Some(text) = self.hub.composer_text_after_switch(&current) {
            self.chat_draft
                .update(cx, |input, cx| input.set_value(text, window, cx));
        }
    }

    /// Empty the composer once the edit it still holds has saved. The tick and a wake call it.
    pub(crate) fn clear_saved_edit(&mut self, cx: &mut Context<Self>) {
        let Some(saved) = self.hub.take_saved_edit() else {
            return;
        };
        let draft = self.chat_draft.clone();
        let entity_id = cx.entity_id();
        let _ = cx.with_window(entity_id, |window, cx| {
            draft.update(cx, |input, cx| {
                if input.value().trim() == saved {
                    input.set_value("", window, cx);
                }
            });
        });
    }

    /// Clicking a message selects it, or clears the selection.
    pub(super) fn select_stream_message(&mut self, message_id: &str, cx: &mut Context<Self>) {
        self.hub.select_open_message(message_id);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::action_link;
    use crate::controller::{MessageAction, MessageActionKind};
    use gpui::{
        Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent,
        ParentElement, Render, StatefulInteractiveElement, Styled, TestAppContext,
        VisualTestContext, Window, div, point, px,
    };

    /// A selectable message row holding one action of the bar.
    struct Row {
        action: MessageAction,
        ran: Rc<Cell<usize>>,
        selected: Rc<Cell<usize>>,
    }

    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let ran = Rc::clone(&self.ran);
            let selected = Rc::clone(&self.selected);
            div()
                .id("row")
                .w(px(600.))
                .h(px(100.))
                .on_click(move |_, _, _| selected.set(selected.get() + 1))
                .child(action_link(
                    "action".into(),
                    self.action.clone(),
                    move |_, _, _| ran.set(ran.get() + 1),
                ))
        }
    }

    /// Click the one action of kind `kind` and label `label`: how often it ran and how often
    /// the row around it was selected.
    fn click(kind: MessageActionKind, label: &str) -> (usize, usize) {
        clicks_on(kind, label, false, 1)
    }

    /// The same with `clicks` mouse-ups, counted up as a double click is, on an action that
    /// asks first or not.
    fn clicks_on(
        kind: MessageActionKind,
        label: &str,
        asks_first: bool,
        clicks: usize,
    ) -> (usize, usize) {
        let mut app = TestAppContext::single();
        app.update(gpui_kit::component::init);
        let ran = Rc::new(Cell::new(0));
        let selected = Rc::new(Cell::new(0));
        let view = Row {
            action: MessageAction {
                kind,
                label: label.into(),
                asks_first,
            },
            ran: Rc::clone(&ran),
            selected: Rc::clone(&selected),
        };
        let (_, window): (_, &mut VisualTestContext) = app.add_window_view(|_, _| view);
        window.run_until_parked();
        let painted: &'static str = Box::leak(format!("chat-action {label}").into_boxed_str());
        assert!(window.debug_bounds(painted).is_some(), "label painted");
        let position = point(px(8.), px(8.));
        for click_count in 1..=clicks {
            window.simulate_event(MouseDownEvent {
                position,
                button: MouseButton::Left,
                click_count,
                ..Default::default()
            });
            window.simulate_event(MouseUpEvent {
                position,
                button: MouseButton::Left,
                click_count,
                ..Default::default()
            });
        }
        (ran.get(), selected.get())
    }

    #[test]
    fn the_delete_question_is_painted_and_its_click_leaves_the_selection_alone() {
        assert_eq!(
            click(MessageActionKind::Delete, "Wirklich löschen?"),
            (1, 0)
        );
    }

    #[test]
    fn erinnern_leaves_the_message_selected_so_its_times_can_show() {
        assert_eq!(click(MessageActionKind::Remind, "Erinnern"), (1, 0));
    }

    #[test]
    fn a_double_click_on_a_delete_that_asks_only_asks() {
        assert_eq!(
            clicks_on(MessageActionKind::Delete, "Löschen", true, 2),
            (1, 0)
        );
    }

    #[test]
    fn a_delete_that_does_not_ask_runs_on_each_click_as_before() {
        assert_eq!(
            clicks_on(MessageActionKind::Delete, "Delete", false, 2),
            (2, 0)
        );
    }

    #[test]
    fn copy_puts_the_text_of_the_message_on_the_clipboard() {
        let app = TestAppContext::single();
        app.update(|cx| super::copy_message_text(Some("yes, at noon".into()), cx));
        let held = app.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(held.as_deref(), Some("yes, at noon"));

        // A message that went away in between leaves the clipboard as it is.
        app.update(|cx| super::copy_message_text(None, cx));
        let held = app.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(held.as_deref(), Some("yes, at noon"));
    }

    #[test]
    fn another_action_still_reaches_the_message_row_as_before() {
        assert_eq!(click(MessageActionKind::React("like"), "👍"), (1, 1));
    }
}
