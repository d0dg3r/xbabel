//! The bar on the media stage that says you speak while muted, someone muted you, or who
//! started a recording. The text comes from the **Hub**.

use super::*;

impl XbabelHubView {
    pub(super) fn render_call_notice_bar(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let notice = self.hub.call_notice_view()?;
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let calls_surface = surface::calls_obsidian_surface();
        Some(
            h_flex()
                .spoken("call-notice-bar", Role::Status, notice.text.clone())
                .flex_none()
                .items_center()
                .justify_between()
                .gap_2()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.card_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .child(Self::shell_text(body, notice.text))
                .child(Self::shell_action(
                    "call-notice-dismiss",
                    notice.dismiss_label,
                    surface::ShellAction::Back,
                    paints,
                    |this, _, cx| {
                        this.hub.dismiss_call_notice();
                        cx.notify();
                    },
                    cx,
                ))
                .into_any_element(),
        )
    }
}
