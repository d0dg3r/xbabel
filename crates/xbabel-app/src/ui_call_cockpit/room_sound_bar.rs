//! The bar on the media stage while the sound comes from the room, and the way back to this
//! computer. The text comes from the **Hub**.

use super::*;

impl XbabelHubView {
    pub(super) fn render_room_sound_bar(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let view = self.hub.room_sound_view()?;
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let calls_surface = surface::calls_obsidian_surface();
        let account_id = view.account_id;
        Some(
            h_flex()
                .spoken("room-sound-bar", Role::Status, view.text)
                .flex_none()
                .flex_wrap()
                .justify_between()
                .gap_2()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.card_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .child(Self::shell_text(body, view.text))
                .child(Self::shell_action(
                    "room-sound-use-computer",
                    view.use_computer_label,
                    surface::ShellAction::Answer,
                    paints,
                    move |this, _, cx| {
                        if let Err(err) = this.hub.use_computer_sound(&account_id) {
                            this.hub.note_chat_action_error(&err);
                        }
                        cx.notify();
                    },
                    cx,
                ))
                .into_any_element(),
        )
    }
}
