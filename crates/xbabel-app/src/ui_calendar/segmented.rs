//! Shared Obsidian segmented control: a small set of values, the active one raised on a
//! recessed track. Geometry and roles come from `surface::segmented_*` / `segment_paint`.

use super::*;

/// Click handler of one segment.
pub(crate) type SegmentClick =
    Box<dyn Fn(&mut XbabelHubView, &mut Window, &mut Context<XbabelHubView>) + 'static>;

/// One value of a segmented control.
pub(crate) struct Segment {
    pub id: ElementId,
    pub label: SharedString,
    pub active: bool,
    pub on_click: SegmentClick,
}

impl XbabelHubView {
    /// Renders `segments` in order inside one track; every segment keeps a 1px border slot so
    /// the active one does not shift its neighbours.
    pub(crate) fn obsidian_segmented_control(
        &self,
        id: impl Into<ElementId>,
        segments: Vec<Segment>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let geometry = surface::segmented_geometry();
        let track = surface::segmented_track_paint();
        let text_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let mut row = h_flex()
            .id(id.into())
            .h(px(f32::from(geometry.height_px)))
            .flex_none()
            .items_center()
            .p(px(f32::from(geometry.track_inset_px)))
            .rounded(px(f32::from(geometry.track_radius_px)))
            .bg(surface_rgba(track.background))
            .border_1()
            .border_color(surface_rgba(track.border));
        for segment in segments {
            let paint = surface::segment_paint(if segment.active {
                surface::NavigationState::Active
            } else {
                surface::NavigationState::Inactive
            });
            let on_click = segment.on_click;
            let element = div()
                .spoken(segment.id, Role::Tab, segment.label.clone())
                .aria_selected(segment.active)
                .h_full()
                .flex()
                .items_center()
                .px(px(f32::from(geometry.segment_padding_x_px)))
                .rounded(px(f32::from(geometry.segment_radius_px)))
                .border_1()
                .map(|el| match paint.border {
                    Some(border) => el.border_color(surface_rgba(border)),
                    None => el.border_color(gpui::transparent_black()),
                })
                .font_family("Inter")
                .font_weight(FontWeight(f32::from(paint.weight)))
                .text_size(text_size)
                .text_color(surface_rgba(paint.text))
                .cursor_pointer()
                .when_some(paint.background, |el, bg| el.bg(surface_rgba(bg)))
                .when_some(paint.hover_background, |el, hover| {
                    el.hover(move |s| s.bg(surface_rgba(hover)))
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_click(this, window, cx);
                    cx.notify();
                }))
                .child(segment.label);
            row = row.child(element);
        }
        row.into_any_element()
    }
}
