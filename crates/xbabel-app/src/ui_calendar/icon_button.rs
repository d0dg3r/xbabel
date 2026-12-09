//! Square Obsidian icon button with a tooltip, shared by list headers and Calendar stepping,
//! and its logo-mark variant for the agenda's join action.

use super::*;

impl XbabelHubView {
    /// A 26px hairline icon button; `label` is the tooltip and keeps the action named.
    pub(crate) fn obsidian_icon_button<V>(
        &self,
        id: impl Into<ElementId>,
        icon: surface::LucideIcon,
        label: impl Into<SharedString>,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> AnyElement
    where
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    {
        let row_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let border = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let icon_color = surface_rgba(surface::ObsidianText::Secondary.color());
        let tooltip: SharedString = label.into();
        div()
            .id(id.into())
            .size(px(26.))
            .flex_none()
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .bg(row_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(tooltip.clone()).build(window, cx)
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                svg()
                    .path(icon.asset_path())
                    .size(px(14.))
                    .text_color(icon_color),
            )
            .into_any_element()
    }

    /// The same 26px hairline button carrying a meeting platform logo mark instead of a
    /// Lucide icon; `label` is the tooltip.
    pub(crate) fn obsidian_mark_button<V>(
        &self,
        id: impl Into<ElementId>,
        mark: surface::MeetingPlatformMark,
        label: impl Into<SharedString>,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> AnyElement
    where
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    {
        let row_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let border = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let tooltip: SharedString = label.into();
        div()
            .id(id.into())
            .size(px(26.))
            .flex_none()
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .bg(row_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(tooltip.clone()).build(window, cx)
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .size(px(16.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(surface_rgba(mark.color))
                    .text_size(px(10.))
                    .font_weight(FontWeight(700.))
                    .text_color(rgb(0xFF_FF_FF))
                    .child(mark.glyph),
            )
            .into_any_element()
    }
}
