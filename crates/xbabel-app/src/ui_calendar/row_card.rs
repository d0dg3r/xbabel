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
    /// What a screen reader says for the row; without it, name and secondary line.
    pub spoken: Option<SharedString>,
    /// Place and length of the drawn list, for a virtualized one a screen reader cannot count.
    pub place: Option<(usize, usize)>,
    pub active: bool,
    /// Right-hand slot: a time, a count, or icon buttons.
    pub trailing: Option<AnyElement>,
    pub on_click: Option<RowCardClick>,
}

/// Corner marks on the row card avatar: a presence dot and a **Provider** micro-icon.
#[derive(Default)]
pub(crate) struct RowCardMarks {
    pub presence: Option<Rgba>,
    pub provider: Option<surface::ProviderMicroIcon>,
}

/// Type sizes of the row card, read once from the shell scale.
#[derive(Clone, Copy)]
pub(crate) struct RowCardText {
    pub body: Pixels,
    pub meta: Pixels,
}

impl XbabelHubView {
    pub(crate) fn obsidian_row_card(&self, card: RowCard, cx: &mut Context<Self>) -> AnyElement {
        row_card_element(
            card,
            RowCardMarks::default(),
            self.row_card_text(),
            cx.entity(),
        )
    }

    pub(crate) fn row_card_text(&self) -> RowCardText {
        RowCardText {
            body: px(f32::from(self.step_size(surface::ShellStep::Body))),
            meta: px(f32::from(self.step_size(surface::ShellStep::Meta))),
        }
    }
}

/// One row card without a borrow of the view, so a virtualized `list` item can paint it.
pub(crate) fn row_card_element(
    card: RowCard,
    marks: RowCardMarks,
    text: RowCardText,
    view: Entity<XbabelHubView>,
) -> AnyElement {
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
    let body_size = text.body;
    let meta_size = text.meta;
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
    let spoken = card.spoken.unwrap_or_else(|| match &card.secondary {
        Some(secondary) => format!("{}, {secondary}", card.name).into(),
        None => card.name.clone(),
    });
    h_flex()
        .spoken(card.id, Role::ListItem, spoken)
        .aria_selected(card.active)
        .when_some(card.place, |row, (index, count)| {
            row.aria_position_in_set(index + 1).aria_size_of_set(count)
        })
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
            row.cursor_pointer().on_click(move |_, window, cx| {
                view.update(cx, |this, cx| {
                    on_click(this, window, cx);
                    cx.notify();
                });
            })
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
        .child(avatar_with_marks(
            avatar,
            geometry.avatar_px,
            marks,
            surface_rgba(paint.background),
        ))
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

/// The avatar with its presence dot (top right) and **Provider** micro-icon (bottom right).
fn avatar_with_marks(
    avatar: impl IntoElement,
    avatar_px: u16,
    marks: RowCardMarks,
    ring: Rgba,
) -> impl IntoElement {
    let pane = surface::chat_list_pane_geometry();
    let dot = surface::shell_geometry_px(pane.presence_dot_size_px);
    let elevated = surface_rgba(surface::ObsidianElevation::Elevated.color());
    div()
        .relative()
        .flex_none()
        .size(px(f32::from(avatar_px)))
        .child(avatar)
        .when_some(marks.presence, |wrap, color| {
            wrap.child(
                div()
                    .absolute()
                    .top(px(-1.))
                    .right(px(-1.))
                    .size(dot)
                    .rounded_full()
                    .bg(color)
                    .border(px(1.5))
                    .border_color(ring),
            )
        })
        .when_some(marks.provider, |wrap, icon| {
            wrap.child(
                div()
                    .absolute()
                    .bottom(px(-2.))
                    .right(px(-2.))
                    .size(surface::shell_geometry_px(icon.size_px))
                    .rounded(px(4.))
                    .bg(elevated)
                    .border(px(1.5))
                    .border_color(ring)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(8.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(surface_rgba(icon.accent))
                    .child(icon.code),
            )
        })
}
