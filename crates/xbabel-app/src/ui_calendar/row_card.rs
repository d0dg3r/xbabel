//! Shared Obsidian row card for **Person**, **Conversation**, and **Channel** rows: 34px
//! avatar or logo inside the card, name in Medium, optional secondary line, hover wash,
//! Champagne active bar, one fixed height. Roles come from `surface::row_card_*`.

use super::*;

/// Click handler of a row card.
pub(crate) type RowCardClick =
    Box<dyn Fn(&mut XbabelHubView, &mut Window, &mut Context<XbabelHubView>) + 'static>;

/// What one row card shows. The avatar is always drawn at the row card's avatar size.
pub(crate) struct RowCard {
    pub id: ElementId,
    pub image: Option<String>,
    pub initials: String,
    pub shape: surface::AvatarShape,
    pub name: SharedString,
    pub secondary: Option<SharedString>,
    pub active: bool,
    /// Right-hand slot: a time, a count, or icon buttons.
    pub trailing: Option<AnyElement>,
    pub on_click: Option<RowCardClick>,
}

impl XbabelHubView {
    pub(crate) fn obsidian_row_card(&self, card: RowCard, cx: &mut Context<Self>) -> AnyElement {
        let geometry = surface::row_card_geometry(if card.secondary.is_some() {
            surface::RowCardLines::NameAndSecondary
        } else {
            surface::RowCardLines::NameOnly
        });
        let paint = surface::row_card_paint(if card.active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let avatar_tokens = surface::avatar_surface_tokens(card.shape);
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let hover_bg = surface_rgba(paint.hover_background);
        let avatar = obsidian_avatar(ObsidianAvatarProps {
            image: card.image.as_deref(),
            initials: card.initials,
            shape: card.shape,
            size: px(f32::from(geometry.avatar_px)),
            text_size: meta_size,
            bg_override: Some(surface_rgba(avatar_tokens.fallback_bg)),
            border_override: Some(surface_rgba(avatar_tokens.border_color)),
            text_color_override: Some(surface_rgba(avatar_tokens.monogram_text)),
        });
        let inset = px(f32::from(geometry.active_bar_inset_y_px));
        h_flex()
            .id(card.id)
            .relative()
            .flex_none()
            .h(px(f32::from(geometry.height_px)))
            .items_center()
            .gap(px(f32::from(geometry.gap_px)))
            .px(px(f32::from(geometry.padding_x_px)))
            .rounded(px(f32::from(geometry.radius_px)))
            .bg(surface_rgba(paint.background))
            .border_1()
            .border_color(surface_rgba(paint.border))
            .hover(move |s| s.bg(hover_bg))
            .when_some(card.on_click, |row, on_click| {
                row.cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_click(this, window, cx);
                        cx.notify();
                    }))
            })
            .when_some(paint.active_bar, |row, bar| {
                row.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(inset)
                        .bottom(inset)
                        .w(px(f32::from(geometry.active_bar_width_px)))
                        .rounded_full()
                        .bg(surface_rgba(bar)),
                )
            })
            .child(avatar)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_family("Inter")
                            .text_size(body_size)
                            .font_weight(FontWeight(f32::from(paint.name_weight)))
                            .text_color(surface_rgba(paint.name_text))
                            .truncate()
                            .child(card.name),
                    )
                    .when_some(card.secondary, |body, secondary| {
                        body.child(
                            div()
                                .font_family("Inter")
                                .text_size(meta_size)
                                .text_color(surface_rgba(paint.secondary_text))
                                .truncate()
                                .child(secondary),
                        )
                    }),
            )
            .when_some(card.trailing, |row, trailing| row.child(trailing))
            .into_any_element()
    }
}
