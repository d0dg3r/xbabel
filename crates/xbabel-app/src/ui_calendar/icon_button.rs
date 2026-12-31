//! Square Obsidian icon button with a tooltip, shared by list headers and Calendar stepping,
//! its **Provider**-marked and logo-mark variants, and the hairline text button.

use super::*;

/// The 26px hairline icon button without its view; `label` is the tooltip.
pub(super) fn icon_button(
    id: impl Into<ElementId>,
    icon: surface::LucideIcon,
    provider: Option<surface::ProviderMicroIcon>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Spoken {
    let row_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
    let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
    let border = surface_rgba(surface::ObsidianBorder::Subtle.color());
    let icon_color = surface_rgba(surface::ObsidianText::Secondary.color());
    let tooltip: SharedString = label.into();
    div()
        .spoken(id, Role::Button, tooltip.clone())
        .relative()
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
        .on_click(on_click)
        .child(
            svg()
                .path(icon.asset_path())
                .size(px(14.))
                .text_color(icon_color),
        )
        .when_some(provider, |button, micro| {
            button.child(
                div()
                    .absolute()
                    .bottom(px(-4.))
                    .right(px(-4.))
                    .size(px(12.))
                    .rounded(px(3.))
                    .bg(row_bg)
                    .border_1()
                    .border_color(border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(7.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(surface_rgba(micro.accent))
                    .child(micro.code),
            )
        })
}

/// The look of a control whose action is at work already: it stands back and offers no click.
pub(super) fn standing_back(control: Spoken) -> Spoken {
    control.opacity(0.45).cursor_default()
}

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
        self.obsidian_marked_icon_button(id, icon, None, label, on_click, cx)
    }

    /// The icon button with an optional **Provider** micro-icon in its lower right corner, so
    /// two buttons with the same icon (a Teams call, a SIP call) differ at sight.
    pub(crate) fn obsidian_marked_icon_button<V>(
        &self,
        id: impl Into<ElementId>,
        icon: surface::LucideIcon,
        provider: Option<surface::ProviderMicroIcon>,
        label: impl Into<SharedString>,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> AnyElement
    where
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    {
        icon_button(
            id,
            icon,
            provider,
            label,
            cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }),
        )
        .into_any_element()
    }

    /// A 26px hairline text button with an optional leading icon, for secondary actions
    /// that need their word on screen (Edit, Remove, Reconcile).
    pub(crate) fn obsidian_text_button<V>(
        &self,
        id: impl Into<ElementId>,
        icon: Option<surface::LucideIcon>,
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
        let text = surface_rgba(surface::ObsidianText::Secondary.color());
        let label: SharedString = label.into();
        h_flex()
            .spoken(id, Role::Button, label.clone())
            .h(px(26.))
            .flex_none()
            .px(px(10.))
            .gap(px(6.))
            .items_center()
            .rounded(px(6.))
            .bg(row_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .when_some(icon, |button, icon| {
                button.child(svg().path(icon.asset_path()).size(px(13.)).text_color(text))
            })
            .child(
                div()
                    .font_family("Inter")
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text)
                    .child(label),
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
            .spoken(id, Role::Button, tooltip.clone())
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
