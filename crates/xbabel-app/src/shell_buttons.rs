//! The plain word buttons the shell and **Settings** share.

use super::*;

impl XbabelHubView {
    pub(crate) fn shell_action<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        id: T,
        label: U,
        action: surface::ShellAction,
        paints: &[surface::ShellActionPaint],
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let label: SharedString = label.into();
        let paint = paints
            .iter()
            .copied()
            .find(|item| item.action == action)
            .unwrap_or(surface::ShellActionPaint {
                action,
                background: None,
                text: surface::ObsidianText::Primary.color(),
                hover: Some(surface::ObsidianElevation::Hover.color()),
            });
        div()
            .spoken(id, Role::Button, label.clone())
            .px_3()
            .py_2()
            .rounded_md()
            .text_color(surface_rgba(paint.text))
            .when_some(paint.background, |button, background| {
                button.bg(surface_rgba(background))
            })
            .text_xs()
            .font_semibold()
            .cursor_pointer()
            .when_some(paint.hover.map(surface_rgba), |button, hover| {
                button.hover(move |style| style.bg(hover))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label)
    }

    pub(crate) fn pill_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        id: T,
        label: U,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let label: SharedString = label.into();
        let paint = surface::navigation(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        div()
            .spoken(id, Role::Button, label.clone())
            .aria_selected(active)
            .px_3()
            .py_2()
            .rounded_md()
            .text_color(surface_rgba(paint.text))
            .when_some(paint.background, |button, background| {
                button.bg(surface_rgba(background))
            })
            .text_xs()
            .font_semibold()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label)
    }

    pub(crate) fn settings_choice_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let label: SharedString = label.into();
        let id: ElementId = id.into();
        let painted = id.to_string();
        let obsidian = surface::settings_obsidian_surface();
        let switch = surface::settings_switch_paint(active);
        let paint = surface::settings_choice(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let mut copy = surface::settings_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        h_flex()
            .spoken(id, Role::Button, label.clone())
            .aria_selected(active)
            .debug_selector(move || painted)
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(Self::settings_rgba(if active {
                obsidian.active_border
            } else {
                obsidian.border_subtle
            }))
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(Self::settings_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.bg(Self::settings_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .w(px(14.))
                    .h(px(8.))
                    .rounded_full()
                    .bg(Self::settings_rgba(switch.track_bg))
                    .border_1()
                    .border_color(Self::settings_rgba(switch.border))
                    .flex()
                    .items_center()
                    .when(active, |el| el.justify_end())
                    .px(px(1.))
                    .child(
                        div()
                            .w(px(5.))
                            .h(px(5.))
                            .rounded_full()
                            .bg(Self::settings_rgba(switch.thumb_bg)),
                    ),
            )
            .child(label)
    }

    /// **Context** default choice: calendar name with the **Account** **Hub** label under it.
    pub(crate) fn settings_labeled_choice_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        S: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        account_label: S,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, S, V> {
        let label: SharedString = label.into();
        let paint = surface::settings_choice(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let mut copy = surface::settings_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        let mut meta = surface::settings_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);
        div()
            .spoken(id, Role::Button, label.clone())
            .aria_selected(active)
            .px_2()
            .py_1()
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.rounded_md().bg(Self::settings_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(
                v_flex()
                    .gap_0()
                    .child(
                        div()
                            .font_family(copy.family)
                            .font_weight(FontWeight(f32::from(copy.weight)))
                            .text_size(px(f32::from(copy.size_px)))
                            .text_color(Self::settings_rgba(paint.text))
                            .child(label),
                    )
                    .child(
                        div()
                            .font_family(meta.family)
                            .font_weight(FontWeight(f32::from(meta.weight)))
                            .text_size(px(f32::from(meta.size_px)))
                            .text_color(Self::settings_rgba(meta.color))
                            .child(account_label.into()),
                    ),
            )
    }

    pub(crate) fn settings_action_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        commit: bool,
        filled: &Cell<bool>,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let label: SharedString = label.into();
        let id: ElementId = id.into();
        let painted = id.to_string();
        let intent = if commit {
            surface::SettingsAction::CommitOrEnter
        } else {
            surface::SettingsAction::Other
        };
        let prior = if filled.get() {
            vec![surface::SettingsAction::CommitOrEnter, intent]
        } else {
            vec![intent]
        };
        let paints = surface::settings_front_actions(&prior);
        let paint = paints[paints.len() - 1];
        let (background, text) =
            surface::section_button(self.front_surface(), paint.background, paint.text);
        if background.is_some() {
            filled.set(true);
        }
        let mut copy = surface::settings_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        div()
            .spoken(id, Role::Button, label.clone())
            .debug_selector(move || painted)
            .px_3()
            .py_2()
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(Self::settings_rgba(text))
            .cursor_pointer()
            .when_some(background, |row, background| {
                row.rounded_md().bg(Self::settings_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label)
    }

    pub(crate) fn navigation_control<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        id: T,
        label: U,
        active: bool,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let label: SharedString = label.into();
        let paint = surface::navigation(if active {
            surface::NavigationState::Active
        } else {
            surface::NavigationState::Inactive
        });
        let copy = surface::rail_and_filter_copy();
        div()
            .spoken(id, Role::Button, label.clone())
            .aria_selected(active)
            .px(px(f32::from(copy.pad_x_px)))
            .py(px(f32::from(copy.pad_y_px)))
            .text_size(px(f32::from(copy.size_px)))
            .line_height(px(f32::from(copy.line_px)))
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_color(surface_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.background, |row, background| {
                row.bg(surface_rgba(background))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label)
    }
}
