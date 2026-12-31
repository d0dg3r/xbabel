//! Shared Obsidian on/off switch. Only for exactly two states that mean on and off; a
//! choice between values stays pills. Geometry and roles come from `surface::switch_*`.

use super::*;

impl XbabelHubView {
    /// A track with a sliding thumb; `label` is the tooltip and keeps the setting named.
    /// Every on/off choice in **Settings** draws through it.
    pub(crate) fn obsidian_switch<V>(
        &self,
        id: impl Into<ElementId>,
        on: bool,
        label: impl Into<SharedString>,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> AnyElement
    where
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    {
        let geometry = surface::switch_geometry();
        let state = if on {
            surface::SwitchState::On
        } else {
            surface::SwitchState::Off
        };
        let rest = surface::switch_paint(state, surface::ControlInteraction::Rest);
        let hover = surface::switch_paint(state, surface::ControlInteraction::Hover);
        let focus = surface::switch_paint(state, surface::ControlInteraction::Focus);
        let tooltip: SharedString = label.into();
        div()
            .spoken(id.into(), Role::Switch, tooltip.clone())
            .aria_toggled(on.into())
            .w(px(f32::from(geometry.track_width_px)))
            .h(px(f32::from(geometry.track_height_px)))
            .flex_none()
            .flex()
            .items_center()
            .px(px(f32::from(geometry.thumb_inset_px) - 1.))
            .when(on, |track| track.justify_end())
            .rounded_full()
            .bg(surface_rgba(rest.track_bg))
            .border_1()
            .border_color(surface_rgba(rest.border))
            .cursor_pointer()
            // A tab stop: keyboard focus draws the accent ring, Enter / Space click it.
            .tab_index(0)
            .focus_visible(move |s| match focus.focus_ring {
                Some(ring) => s.border_color(surface_rgba(ring)),
                None => s,
            })
            .hover(move |s| {
                s.bg(surface_rgba(hover.track_bg))
                    .border_color(surface_rgba(hover.border))
            })
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(tooltip.clone()).build(window, cx)
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .size(px(f32::from(geometry.thumb_px)))
                    .rounded_full()
                    .bg(surface_rgba(rest.thumb_bg)),
            )
            .into_any_element()
    }
}
