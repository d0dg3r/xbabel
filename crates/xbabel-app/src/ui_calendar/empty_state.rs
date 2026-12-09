//! Calm centred icon empty state, the same shape as **Today**'s unread column.

use super::*;

impl XbabelHubView {
    /// A 44px icon disc above one secondary sentence.
    pub(crate) fn obsidian_empty_state(
        &self,
        id: impl Into<ElementId>,
        icon: surface::LucideIcon,
        sentence: impl Into<SharedString>,
    ) -> AnyElement {
        let unread = surface::today_unread_surface();
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        div()
            .id(id.into())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .py_8()
            .px_4()
            .child(
                div()
                    .size(px(44.))
                    .rounded_full()
                    .bg(surface_rgba(unread.row_bg))
                    .border_1()
                    .border_color(surface_rgba(unread.row_border))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path(icon.asset_path())
                            .size(px(20.))
                            .text_color(surface_rgba(surface::ObsidianText::Muted.color())),
                    ),
            )
            .child(
                div()
                    .font_family("Inter")
                    .text_size(meta_size)
                    .text_center()
                    .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                    .child(sentence.into()),
            )
            .into_any_element()
    }
}
