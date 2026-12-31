//! The bar on the media stage for the **Call** on **Hold** that waits while another one is
//! live, with «Anrufe zusammenlegen». The text and the merge come from the **Hub**.

use super::*;

impl XbabelHubView {
    pub(super) fn render_held_call_bar(
        &self,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let held = self.hub.held_call_view()?;
        let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let calls_surface = surface::calls_obsidian_surface();
        let merge = held.merge_label.map(|label| {
            Self::shell_action(
                "call-merge-held",
                label,
                surface::ShellAction::Answer,
                paints,
                |this, _, cx| {
                    let merged = this.hub.merge_held_call();
                    this.show_write(merged);
                    cx.notify();
                },
                cx,
            )
        });
        let spoken = [
            Some(held.title.to_string()),
            held.status.map(|status| status.to_string()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        Some(
            h_flex()
                .spoken("call-held-bar", Role::Status, spoken)
                .flex_none()
                .flex_wrap()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .rounded_md()
                .bg(surface_rgba(calls_surface.card_bg))
                .border_1()
                .border_color(surface_rgba(calls_surface.border_default))
                .child(Self::shell_text(body, held.title))
                .children(held.status.map(|status| Self::shell_text(meta, status)))
                .children(merge)
                .into_any_element(),
        )
    }
}
