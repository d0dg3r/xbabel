use super::*;

impl XbabelHubView {
    /// Compact **Today** companion beside a stream opened from **Today**.
    pub(super) fn render_today_companion(
        &self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        v_flex()
            .id("today-companion")
            .w(px(300.))
            .h_full()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(16.))
            .p_3()
            .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
            .border_r_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .child(self.render_today_slot(paints, cx))
            .child(self.render_today_unread(paints, cx))
    }

    pub(super) fn render_today_drafts_preview(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let preview = self.hub.today_drafts_preview()?;
        let draft_id = preview.items.first().map(|item| item.draft_id.clone());
        let summary = preview
            .items
            .first()
            .map(|item| item.summary.clone())
            .unwrap_or_default();
        let unread_surface = surface::today_unread_surface();
        let panel_bg = surface_rgba(unread_surface.panel_bg);
        let panel_border = surface_rgba(unread_surface.panel_border);
        let row_hover_bg = surface_rgba(unread_surface.row_hover_bg);
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        let draft_line = h_flex()
            .spoken("today-draft-line", Role::Button, summary.clone())
            .w_full()
            .items_center()
            .gap_2()
            .px(px(12.))
            .py(px(8.))
            .rounded_md()
            .bg(panel_bg)
            .border_1()
            .border_color(panel_border)
            .cursor_pointer()
            .hover(move |s| s.bg(row_hover_bg))
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(draft_id) = draft_id.as_deref()
                    && this.hub.open_today_draft_line(draft_id).is_ok()
                {
                    this.apply_accepted_draft_prefill(window, cx);
                }
                cx.notify();
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .font_family("Inter")
                    .text_size(meta_size)
                    .text_color(text_secondary)
                    .truncate()
                    .child(summary),
            );
        Some(
            v_flex()
                .w_full()
                .gap(px(4.))
                .child(self.today_kicker("today-drafts-header", preview.heading, None))
                .child(draft_line)
                .into_any_element(),
        )
    }

    pub(super) fn render_today_quick_links(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let unread_surface = surface::today_unread_surface();
        let row_bg = surface_rgba(unread_surface.row_bg);
        let row_hover_bg = surface_rgba(unread_surface.row_hover_bg);
        let row_border = surface_rgba(unread_surface.row_border);
        let avatar_bg = surface_rgba(unread_surface.avatar_bg);
        let avatar_border = surface_rgba(unread_surface.avatar_border);
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let accent_hover = surface_rgba(surface::ObsidianAccent::ChampagneHover.color());
        let accent_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let accent_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        let links = self.hub.today_quick_links();
        let form_open = self.quick_link_form_open;
        let add_tooltip = self.hub.today_quick_links_add_label();
        let remove_tooltip = self.hub.today_quick_links_remove_label();

        let add_button = div()
            .spoken("today-quick-links-add-toggle", Role::Button, add_tooltip)
            .aria_expanded(self.quick_link_form_open)
            .size(px(24.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .bg(if form_open { accent_tint } else { row_bg })
            .border_1()
            .border_color(if form_open { accent_border } else { row_border })
            .cursor_pointer()
            .hover(move |s| s.bg(row_hover_bg))
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(add_tooltip).build(window, cx)
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.quick_link_form_open = !this.quick_link_form_open;
                cx.notify();
            }))
            .child(
                svg()
                    .path(surface::LucideIcon::Plus.asset_path())
                    .size(px(13.))
                    .text_color(if form_open { accent } else { text_secondary }),
            );

        let inline_form = form_open.then(|| {
            v_flex()
                .id("today-quick-links-form")
                .p(px(10.))
                .gap_2()
                .rounded(px(7.))
                .bg(row_bg)
                .border_1()
                .border_color(row_border)
                .child(Input::new(&self.quick_link_label_input))
                .child(Input::new(&self.quick_link_url_input))
                .child(
                    h_flex().justify_end().child(
                        div()
                            .spoken(
                                "today-quick-links-save",
                                Role::Button,
                                self.hub.today_quick_links_save_label(),
                            )
                            .px(px(12.))
                            .py(px(5.))
                            .rounded(px(6.))
                            .bg(accent)
                            .font_family("Inter")
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(on_accent)
                            .cursor_pointer()
                            .hover(move |s| s.bg(accent_hover))
                            .on_click(cx.listener(|this, _, window, cx| {
                                let label =
                                    this.quick_link_label_input.read(cx).value().to_string();
                                let url = this.quick_link_url_input.read(cx).value().to_string();
                                if this.hub.add_today_quick_link(&label, &url).is_ok() {
                                    this.quick_link_label_input
                                        .update(cx, |input, cx| input.set_value("", window, cx));
                                    this.quick_link_url_input
                                        .update(cx, |input, cx| input.set_value("", window, cx));
                                    this.quick_link_form_open = false;
                                }
                                cx.notify();
                            }))
                            .child(self.hub.today_quick_links_save_label()),
                    ),
                )
                .into_any_element()
        });

        let body = if links.is_empty() {
            self.today_empty_line(
                "today-quick-links-empty",
                self.hub.today_quick_links_empty(),
            )
            .into_any_element()
        } else {
            v_flex()
                .gap(px(2.))
                .children(links.into_iter().enumerate().map(|(idx, row)| {
                    let row_group = SharedString::from(format!("today-quick-link-row-{idx}"));
                    let open_id = row.id.clone();
                    let remove_id = row.id.clone();
                    h_flex()
                        .spoken(("today-quick-link", idx), Role::Link, row.label.clone())
                        .group(row_group.clone())
                        .items_center()
                        .gap(px(10.))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(row_hover_bg))
                        .on_click(cx.listener(move |this, _, _, _| {
                            if let Some(url) = this.hub.today_quick_link_url(&open_id) {
                                let _ = XdgUrlOpener.open_url(&url);
                            }
                        }))
                        .child(
                            div()
                                .size(px(28.))
                                .flex_none()
                                .rounded(px(6.))
                                .bg(avatar_bg)
                                .border_1()
                                .border_color(avatar_border)
                                .flex()
                                .items_center()
                                .justify_center()
                                .font_family("Inter")
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(text_primary)
                                .child(row.initials),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(1.))
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(body_size)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_primary)
                                        .truncate()
                                        .child(row.label),
                                )
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(meta_size)
                                        .text_color(text_muted)
                                        .truncate()
                                        .child(row.host),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_none()
                                .items_center()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .spoken(
                                            ("today-quick-link-remove", idx),
                                            Role::Button,
                                            remove_tooltip,
                                        )
                                        .size(px(22.))
                                        .rounded(px(5.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .opacity(0.0)
                                        .group_hover(row_group, |s| s.opacity(0.85))
                                        .hover(move |s| s.bg(avatar_bg))
                                        .cursor_pointer()
                                        .tooltip(move |window, cx| {
                                            gpui_kit::component::tooltip::Tooltip::new(
                                                remove_tooltip,
                                            )
                                            .build(window, cx)
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            let written =
                                                this.hub.remove_today_quick_link(&remove_id);
                                            this.show_write(written);
                                            cx.notify();
                                        }))
                                        .child(
                                            svg()
                                                .path(surface::LucideIcon::Close.asset_path())
                                                .size(px(12.))
                                                .text_color(text_secondary),
                                        ),
                                )
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::ExternalLink.asset_path())
                                        .size(px(13.))
                                        .text_color(text_muted),
                                ),
                        )
                }))
                .into_any_element()
        };

        v_flex()
            .id("today-quick-links")
            .w_full()
            .gap(px(4.))
            .child(self.today_kicker(
                "today-quick-links-header",
                self.hub.today_quick_links_heading(),
                Some(add_button.into_any_element()),
            ))
            .children(inline_form)
            .child(body)
    }

    pub(super) fn section_page_header(&self) -> impl IntoElement {
        let heading = self.hub.section_heading();
        if self.hub.section() == HubSection::Today {
            let mut header = surface::today_page_header();
            header.size_px = self.step_size(surface::ShellStep::Title);
            div()
                .font_family(header.family)
                .font_weight(FontWeight(f32::from(header.weight)))
                .text_size(px(f32::from(header.size_px)))
                .text_color(surface_rgba(header.color))
                .child(heading)
                .into_any_element()
        } else if self.hub.section() == HubSection::Chats || self.hub.section() == HubSection::Calls
        {
            let page = if self.hub.section() == HubSection::Chats {
                surface::ShellPage::Chats
            } else {
                surface::ShellPage::Calls
            };
            Self::shell_text(self.shell_face(page, surface::ShellStep::Title), heading)
        } else {
            div()
                .text_lg()
                .font_bold()
                .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                .child(heading)
                .into_any_element()
        }
    }

    pub(super) fn today_role_button<
        T: Into<ElementId>,
        U: Into<SharedString>,
        V: Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    >(
        &self,
        id: T,
        label: U,
        paint: surface::ActionPaint,
        on_click: V,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T, U, V> {
        let mut body = surface::type_step(surface::TypeStep::Body);
        body.size_px = self.step_size(surface::ShellStep::Body);
        let label: SharedString = label.into();
        div()
            .spoken(id, Role::Button, label.clone())
            .when(paint.fill.is_some(), |button| {
                button.px_3().py_2().rounded_md()
            })
            .when(paint.fill.is_none(), |button| button.px_1().py_1())
            .when_some(paint.fill, |button, fill| button.bg(surface_rgba(fill)))
            .font_family(body.family)
            .font_weight(FontWeight(f32::from(body.weight)))
            .text_size(px(f32::from(body.size_px)))
            .text_color(surface_rgba(paint.text))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label)
    }
    pub(super) fn render_today_inspector(
        &self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let agenda_surface = surface::today_agenda_surface();
        let back = paints.take();
        let back_text = surface_rgba(back.text);
        let back_bg = surface_rgba(agenda_surface.panel_bg);
        let back_hover_bg = surface_rgba(agenda_surface.row_hover_bg);
        let back_border = surface_rgba(surface::ObsidianBorder::Default.color());
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        v_flex()
            .id("today-inspector")
            .flex_1()
            .min_h_0()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(surface_rgba(agenda_surface.inspector_bg))
            .border_1()
            .border_color(surface_rgba(agenda_surface.inspector_border))
            .child(
                h_flex().child(
                    h_flex()
                        .spoken(
                            "today-back-to-agenda",
                            Role::Button,
                            self.hub.today_back_to_agenda(),
                        )
                        .items_center()
                        .gap(px(6.))
                        .px(px(10.))
                        .py(px(5.))
                        .rounded_md()
                        .bg(back_bg)
                        .border_1()
                        .border_color(back_border)
                        .text_size(meta_size)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(back_text)
                        .cursor_pointer()
                        .hover(move |s| s.bg(back_hover_bg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.hub.clear_today_selection();
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path(surface::LucideIcon::ArrowLeft.asset_path())
                                .size(px(13.))
                                .text_color(back_text),
                        )
                        .child(div().child(self.hub.today_back_to_agenda())),
                ),
            )
            .child(self.inspector_details(Some(paints), cx))
    }
}

/// The Today actions in render order for the slot, agenda and inspector at `now`.
pub(crate) fn today_actions_for(
    hub: &HubController,
    now: chrono::DateTime<Local>,
) -> Vec<surface::TodayAction> {
    use surface::TodayAction::{CommitOrEnter, Other};
    let mut actions = vec![Other, Other];
    match hub.today_slot(now) {
        controller::TodaySlot::Call {
            actions: call,
            stage_line,
            ..
        } => {
            if call.answer {
                actions.push(CommitOrEnter);
                actions.push(Other);
            }
            if call.reject {
                actions.push(Other);
            }
            if call.mute {
                actions.push(Other);
            }
            if hub.compact_active_call_bar().is_some() {
                actions.push(Other);
            }
            if call.hangup {
                actions.push(Other);
            }
            if stage_line.is_some() {
                actions.push(Other);
            }
        }
        controller::TodaySlot::Stage(_) => actions.push(Other),
        controller::TodaySlot::Event { .. } => actions.push(CommitOrEnter),
        controller::TodaySlot::Empty => {}
    }
    if let Some(ev) = hub.selected_event() {
        actions.push(Other);
        if !ev.meeting_links.is_empty() && hub.selected_event_offers_join(now) {
            actions.push(CommitOrEnter);
        }
        if !ev.read_only {
            actions.extend([Other, Other, Other, Other]);
        }
    }
    actions
}
