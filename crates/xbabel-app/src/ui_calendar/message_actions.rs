//! The stream's message actions: the bar under a selected message, the edit or reply bar
//! above the composer, the undo bar after a delete, and «Ältere Nachrichten laden». The
//! labels and the work come from the **Hub** (chat-actions-in-the-hub).

use super::*;

/// A small text button of the stream.
fn stream_link(id: SharedString, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(6.))
        .py(px(2.))
        .rounded(px(5.))
        .text_size(px(12.))
        .text_color(surface_rgba(surface::ObsidianAccent::Champagne.color()))
        .cursor_pointer()
        .hover(|style| style.bg(surface_rgba(surface::ObsidianElevation::Hover.color())))
        .child(label.into())
}

/// A bar with one line and one button.
fn stream_bar(id: &'static str, text: String, button: Stateful<Div>) -> Stateful<Div> {
    h_flex()
        .id(id)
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
            stream_link(
                SharedString::from(format!("chat-action-{message_id}-{index}")),
                action.label,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                match this.hub.run_open_message_action(&message_id, kind) {
                    Ok(Some(text)) => this
                        .chat_draft
                        .update(cx, |input, cx| input.set_value(text, window, cx)),
                    Ok(None) => {}
                    Err(err) => this.hub.note_chat_action_error(&err),
                }
                cx.notify();
            }))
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
