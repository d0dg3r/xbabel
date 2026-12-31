use super::*;

/// The palette over everything else in the window. An open menu or popover is `deferred` too,
/// so the palette needs the higher priority to paint after it and to take its clicks.
pub(crate) fn palette_layer(palette: impl IntoElement) -> impl IntoElement {
    deferred(div().absolute().inset_0().occlude().child(palette)).with_priority(1)
}

pub(crate) fn palette_row_copy(
    item: &PaletteItem,
    command_badge: &'static str,
    event_badge: &'static str,
    meeting_badge: &'static str,
) -> (String, String, &'static str) {
    match item {
        PaletteItem::Command { label, hint, .. } => {
            ((*label).to_string(), (*hint).to_string(), command_badge)
        }
        PaletteItem::Event {
            title,
            subtitle,
            has_meeting_link,
            ..
        } => (
            title.clone(),
            subtitle.clone(),
            if *has_meeting_link {
                meeting_badge
            } else {
                event_badge
            },
        ),
        PaletteItem::Conversation {
            title,
            subtitle,
            badge,
            ..
        } => (title.clone(), subtitle.clone(), *badge),
        PaletteItem::Channel {
            title,
            subtitle,
            badge,
            ..
        } => (title.clone(), subtitle.clone(), *badge),
        PaletteItem::Person {
            title,
            subtitle,
            badge,
            ..
        } => (title.clone(), subtitle.clone(), *badge),
    }
}

/// The palette's query field; a typed change puts the selection back on the first hit.
pub(crate) fn new_palette_input(
    hub: &HubController,
    window: &mut Window,
    cx: &mut Context<XbabelHubView>,
) -> (Entity<InputState>, Subscription) {
    let palette_input =
        cx.new(|cx| InputState::new(window, cx).placeholder(hub.palette_placeholder()));
    let palette_sub = cx.subscribe(
        &palette_input,
        |this: &mut XbabelHubView, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.palette_selected_idx = 0;
                cx.notify();
            }
        },
    );
    (palette_input, palette_sub)
}

impl XbabelHubView {
    /// The `palette` screen state: at start the palette opens once with the pending query.
    /// Without one it stays closed.
    pub(crate) fn open_pending_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(query) = self.hub.take_pending_palette_query() {
            self.open_palette(window, cx);
            self.palette_input
                .update(cx, |input, cx| input.set_value(query, window, cx));
        }
    }
    pub(crate) fn palette_results(&self, cx: &App) -> Vec<PaletteItem> {
        let query = self.palette_input.read(cx).value().to_string();
        self.hub.search_palette(&query).unwrap_or_default()
    }
    pub(crate) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = true;
        self.palette_selected_idx = 0;
        self.palette_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        let input_focus = self.palette_input.read(cx).focus_handle(cx);
        window.focus(&input_focus, cx);
        cx.notify();
    }
    pub(crate) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        self.palette_selected_idx = 0;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }
    pub(crate) fn move_palette_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.palette_results(cx).len();
        if len == 0 {
            self.palette_selected_idx = 0;
            return;
        }
        let cur = self.palette_selected_idx.min(len - 1) as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        self.palette_selected_idx = next;
        cx.notify();
    }
    pub(crate) fn execute_selected_palette_item(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let results = self.palette_results(cx);
        let idx = self
            .palette_selected_idx
            .min(results.len().saturating_sub(1));
        if let Some(item) = results.get(idx).cloned() {
            self.run_palette_item(&item, window, cx);
        }
    }
    pub(crate) fn run_palette_item(
        &mut self,
        item: &PaletteItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now_secs = Utc::now().timestamp();
        let res = self.hub.execute_palette_item(item, now_secs);
        self.close_palette(window, cx);
        match res {
            Ok(PaletteOutcome::OpenNewEventEditor) => self.open_new_event_editor(window, cx),
            Ok(PaletteOutcome::TriggerSync) => self.trigger_sync(cx),
            Ok(PaletteOutcome::JoinedMeeting(_)) => self.stage_status = None,
            Ok(PaletteOutcome::NoNextMeeting) => {
                self.stage_status = Some(self.hub.palette_no_next_meeting().to_string());
            }
            Ok(
                PaletteOutcome::JumpedToEvent(_)
                | PaletteOutcome::SwitchedContext(_)
                | PaletteOutcome::JumpedToday
                | PaletteOutcome::OpenedSection(_)
                | PaletteOutcome::OpenedConversation
                | PaletteOutcome::OpenedChannel
                | PaletteOutcome::OpenedPerson,
            ) => {}
            Err(err) => self.stage_status = Some(self.hub.settings_shown_message(&err.to_string())),
        }
        cx.notify();
    }
    pub(crate) fn render_command_palette(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let items = self.palette_results(cx);
        let selected_idx = self.palette_selected_idx.min(items.len().saturating_sub(1));
        let mut face = surface::shell_chrome(surface::ShellChrome::CommandPalette);
        face.title.size_px = self.step_size(surface::ShellStep::Title);
        face.body.size_px = self.step_size(surface::ShellStep::Body);
        face.meta.size_px = self.step_size(surface::ShellStep::Meta);
        let front = self.front_surface();
        let text_button = surface::chrome_commit(
            surface::ShellChrome::CommandPalette,
            front,
            surface::Commit::Absent,
            false,
        )
        .unwrap_or(face.button);

        let backdrop_bg = surface_rgba(surface::ObsidianElevation::ModalScrim.color());
        let modal_bg = surface_rgba(surface::ObsidianElevation::PopoverBackdrop.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let header = surface::palette_header();

        v_flex()
            .id("palette-backdrop")
            .absolute()
            .inset_0()
            .bg(backdrop_bg)
            .items_center()
            .pt(px(76.))
            // no-role: Escape closes the palette too.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_palette(window, cx)),
            )
            .child(
                v_flex()
                    .id("palette-card")
                    .w(surface::shell_geometry_px(header.card_width_px))
                    .max_h(px(520.))
                    .overflow_hidden()
                    .shadow_lg()
                    .p(surface::shell_geometry_px(header.card_pad_px))
                    .gap_3()
                    .rounded(px(10.))
                    .bg(modal_bg)
                    .border_1()
                    .border_color(border_default)
                    // no-role: keeps a press inside from closing it.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| cx.stop_propagation()),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .gap(surface::shell_geometry_px(header.title_key_hint_gap_px))
                            .pb_2()
                            .border_b_1()
                            .border_color(border_subtle)
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(surface::shell_geometry_px(header.title_icon_gap_px))
                                    .when(header.key_hint_truncates, |title| title.flex_shrink_0())
                                    .child(
                                        svg()
                                            .path(surface::LucideIcon::Search.asset_path())
                                            .size(surface::shell_geometry_px(header.title_icon_px))
                                            .text_color(accent),
                                    )
                                    .child(
                                        div()
                                            .font_family(face.title.family)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_size(surface::shell_geometry_px(
                                                header.title_text_px,
                                            ))
                                            .text_color(surface_rgba(face.title.color))
                                            .child(self.hub.palette_title()),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family("JetBrains Mono")
                                    .text_size(surface::shell_geometry_px(header.key_hint_text_px))
                                    .text_color(text_muted)
                                    .when(header.key_hint_truncates, |hint| {
                                        hint.min_w_0().truncate()
                                    })
                                    .child(self.hub.palette_key_hint()),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(7.))
                            .bg(surface_rgba(surface::ObsidianElevation::Input.color()))
                            .border_1()
                            .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
                            .child(Input::new(&self.palette_input).appearance(false)),
                    )
                    .child(
                        v_flex()
                            .id("palette-results")
                            .max_h(px(360.))
                            .overflow_y_scroll()
                            .gap_1()
                            .pr_1()
                            .when(items.is_empty(), |el| {
                                el.child(
                                    div()
                                        .p_3()
                                        .font_family(face.meta.family)
                                        .font_weight(FontWeight(f32::from(face.meta.weight)))
                                        .text_size(px(f32::from(face.meta.size_px)))
                                        .text_color(surface_rgba(face.meta.color))
                                        .child(self.hub.palette_empty()),
                                )
                            })
                            .children(items.into_iter().enumerate().map(|(idx, item)| {
                                let is_selected = idx == selected_idx;
                                let row = surface::navigation(if is_selected {
                                    surface::NavigationState::Active
                                } else {
                                    surface::NavigationState::Inactive
                                });
                                let click_item = item.clone();
                                let (title, subtitle, badge) = palette_row_copy(
                                    &item,
                                    self.hub.palette_command_badge(),
                                    self.hub.palette_event_badge(),
                                    self.hub.palette_meeting_badge(),
                                );

                                h_flex()
                                    .spoken(
                                        ("pal-row", idx),
                                        Role::ListItem,
                                        format!("{title}, {subtitle}, {badge}"),
                                    )
                                    .aria_selected(is_selected)
                                    .flex_shrink_0()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .when_some(row.background, |line, background| {
                                        line.bg(surface_rgba(background))
                                    })
                                    .items_center()
                                    .justify_between()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.run_palette_item(&click_item, window, cx);
                                    }))
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .font_family(face.body.family)
                                                    .font_weight(FontWeight(f32::from(
                                                        face.body.weight,
                                                    )))
                                                    .text_size(px(f32::from(face.body.size_px)))
                                                    .text_color(surface_rgba(face.body.color))
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .font_family(face.meta.family)
                                                    .font_weight(FontWeight(f32::from(
                                                        face.meta.weight,
                                                    )))
                                                    .text_size(px(f32::from(face.meta.size_px)))
                                                    .text_color(surface_rgba(face.meta.color))
                                                    .child(subtitle),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .font_family(face.meta.family)
                                            .font_weight(FontWeight(f32::from(face.meta.weight)))
                                            .text_size(px(f32::from(face.meta.size_px)))
                                            .text_color(surface_rgba(text_button.text))
                                            .when_some(text_button.fill, |badge, fill| {
                                                badge.bg(surface_rgba(fill))
                                            })
                                            .child(badge),
                                    )
                            })),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::super::controller::{AccountId, PaletteItem};

    #[test]
    fn palette_row_paints_the_conversation_the_hub_returned() {
        let item = PaletteItem::Conversation {
            conversation_id: "chat-ada".into(),
            account_id: AccountId("work-teams".into()),
            title: "Ada Lovelace".into(),
            subtitle: "ada@arbeit.example · Arbeit".into(),
            badge: "Chat",
        };
        let (title, subtitle, badge) =
            super::palette_row_copy(&item, "Befehl", "Termin", "Meeting");
        assert_eq!(
            (title, subtitle, badge),
            (
                "Ada Lovelace".to_string(),
                "ada@arbeit.example · Arbeit".to_string(),
                "Chat"
            )
        );
    }

    #[test]
    fn palette_row_paints_the_channel_the_hub_returned() {
        let item = PaletteItem::Channel {
            channel_id: "19:ops@thread.tacv2".into(),
            account_id: AccountId("work-teams".into()),
            title: "Sync Ops".into(),
            subtitle: "Arbeit".into(),
            badge: "Kanal",
        };
        let (title, subtitle, badge) =
            super::palette_row_copy(&item, "Befehl", "Termin", "Meeting");
        assert_eq!(
            (title, subtitle, badge),
            ("Sync Ops".to_string(), "Arbeit".to_string(), "Kanal")
        );
    }

    #[test]
    fn palette_row_paints_the_person_the_hub_returned() {
        use xbabel_core::PersonId;

        let item = PaletteItem::Person {
            person_id: PersonId("person:ada@work.example".into()),
            title: "Ada".into(),
            subtitle: "ada.alt@work.example, ada@work.example".into(),
            badge: "Person",
        };
        let (title, subtitle, badge) =
            super::palette_row_copy(&item, "Befehl", "Termin", "Meeting");
        assert_eq!(
            (title, subtitle, badge),
            (
                "Ada".to_string(),
                "ada.alt@work.example, ada@work.example".to_string(),
                "Person"
            )
        );
    }

    /// A menu of the **Call** dock is still open when Ctrl+K opens the palette.
    #[test]
    fn a_click_on_the_palette_does_not_reach_an_open_menu() {
        use gpui::{
            Context, InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement,
            Render, Styled, TestAppContext, VisualTestContext, Window, deferred, div, point, px,
        };
        use std::{cell::RefCell, rc::Rc};

        struct Root(Rc<RefCell<Vec<&'static str>>>);
        impl Render for Root {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let surface = |name: &'static str| {
                    let hits = Rc::clone(&self.0);
                    div()
                        .size_full()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, move |_, _, _| {
                            hits.borrow_mut().push(name)
                        })
                };
                div()
                    .size_full()
                    .relative()
                    .child(super::palette_layer(surface("palette")))
                    .child(deferred(div().absolute().inset_0().child(surface("menu"))))
            }
        }

        let hits = Rc::new(RefCell::new(Vec::new()));
        let mut cx = TestAppContext::single();
        let window = cx.add_window(|_, _| Root(Rc::clone(&hits)));
        let mut window = VisualTestContext::from_window(window.into(), &cx);
        window.run_until_parked();
        window.simulate_click(point(px(20.), px(20.)), Modifiers::default());
        assert_eq!(*hits.borrow(), ["palette"]);
    }
}
