use super::*;

impl XbabelHubView {
    pub(super) fn render_today_unread(
        &self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let today_surface = surface::today_obsidian_surface();
        let unread_surface = surface::today_unread_surface();
        let column = self.hub.today_unread_column();
        let panel_bg = surface_rgba(unread_surface.panel_bg);
        let panel_border = surface_rgba(unread_surface.panel_border);
        let row_bg = surface_rgba(unread_surface.row_bg);
        let row_hover_bg = surface_rgba(unread_surface.row_hover_bg);
        let row_border = surface_rgba(unread_surface.row_border);
        let avatar_bg = surface_rgba(unread_surface.avatar_bg);
        let avatar_border = surface_rgba(unread_surface.avatar_border);
        let count_pill_bg = surface_rgba(unread_surface.count_pill_bg);
        let count_pill_border = surface_rgba(unread_surface.count_pill_border);
        let count_pill_text = surface_rgba(unread_surface.count_pill_text);
        let muted_pill_bg = surface_rgba(unread_surface.muted_pill_bg);
        let muted_pill_border = surface_rgba(unread_surface.muted_pill_border);
        let muted_pill_text = surface_rgba(unread_surface.muted_pill_text);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        let has_unread = column.total_unread > 0;
        let header_icon_color = if has_unread {
            count_pill_text
        } else {
            text_secondary
        };
        let (total_bg, total_border, total_text) = if has_unread {
            (count_pill_bg, count_pill_border, count_pill_text)
        } else {
            (muted_pill_bg, muted_pill_border, muted_pill_text)
        };

        let header = h_flex()
            .id("today-unread-header")
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(surface::LucideIcon::MessageSquare.asset_path())
                            .size(px(14.))
                            .text_color(header_icon_color),
                    )
                    .child(
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(body_size)
                            .text_color(text_primary)
                            .child(self.hub.today_unread_heading()),
                    ),
            )
            .child(
                div()
                    .px(px(8.))
                    .py(px(2.))
                    .rounded_full()
                    .bg(total_bg)
                    .border_1()
                    .border_color(total_border)
                    .font_family(today_surface.time_font_family)
                    .text_size(meta_size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(total_text)
                    .child(column.total_unread.to_string()),
            );

        let rows = if column.rows.is_empty() {
            v_flex()
                .id("today-unread-empty")
                .items_center()
                .justify_center()
                .gap_3()
                .py_8()
                .child(
                    div()
                        .size(px(44.))
                        .rounded_full()
                        .bg(row_bg)
                        .border_1()
                        .border_color(row_border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(surface::LucideIcon::MessageSquare.asset_path())
                                .size(px(20.))
                                .text_color(text_muted),
                        ),
                )
                .child(
                    div()
                        .font_family("Inter")
                        .text_size(meta_size)
                        .text_color(text_secondary)
                        .child(self.hub.today_nothing_unread()),
                )
                .into_any_element()
        } else {
            let avatar_px = px(34.);
            let badge_px = px(15.);
            v_flex()
                .gap_2()
                .children(column.rows.iter().cloned().enumerate().map(|(idx, row)| {
                    let account_id = row.account_id.clone();
                    let conversation_id = row.conversation_id.clone();
                    let badge_accent = surface_rgba(row.provider_micro_icon.accent);
                    let avatar = div()
                        .relative()
                        .w(avatar_px)
                        .h(avatar_px)
                        .flex_none()
                        .child(obsidian_avatar(ObsidianAvatarProps {
                            image: row.image.as_deref(),
                            initials: row.initials.clone(),
                            shape: surface::AvatarShape::Circle,
                            size: avatar_px,
                            text_size: meta_size,
                            bg_override: Some(avatar_bg),
                            border_override: Some(avatar_border),
                            text_color_override: Some(text_primary),
                        }))
                        .child(
                            div()
                                .absolute()
                                .bottom(px(-2.))
                                .right(px(-2.))
                                .w(badge_px)
                                .h(badge_px)
                                .rounded(px(4.))
                                .bg(row_bg)
                                .border(px(1.5))
                                .border_color(panel_bg)
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(8.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(badge_accent)
                                .child(row.provider_badge),
                        );

                    h_flex()
                        .id(("today-unread", idx))
                        .items_center()
                        .gap(px(10.))
                        .p(px(10.))
                        .rounded(px(7.))
                        .bg(row_bg)
                        .border_1()
                        .border_color(row_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(row_hover_bg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let _ = this.hub.open_today_unread(&account_id, &conversation_id);
                            cx.notify();
                        }))
                        .child(avatar)
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(2.))
                                .child(
                                    h_flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .font_family("Inter")
                                                .text_size(body_size)
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(text_primary)
                                                .truncate()
                                                .child(row.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .flex_none()
                                                .px(px(7.))
                                                .py(px(1.))
                                                .rounded_full()
                                                .bg(count_pill_bg)
                                                .border_1()
                                                .border_color(count_pill_border)
                                                .font_family(today_surface.time_font_family)
                                                .text_size(meta_size)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(count_pill_text)
                                                .child(row.unread_count.to_string()),
                                        ),
                                )
                                .when_some(row.direct_participant_email.clone(), |body, email| {
                                    body.child(
                                        div()
                                            .font_family("Inter")
                                            .text_size(meta_size)
                                            .text_color(text_muted)
                                            .truncate()
                                            .child(email),
                                    )
                                })
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(meta_size)
                                        .text_color(text_muted)
                                        .truncate()
                                        .child(self.hub.today_reply_needed_kind_mark(row.kind)),
                                )
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(meta_size)
                                        .text_color(text_muted)
                                        .truncate()
                                        .child(self.hub.context_choice_label(row.context)),
                                )
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(meta_size)
                                        .text_color(text_muted)
                                        .truncate()
                                        .child(row.account_badge.clone()),
                                )
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(meta_size)
                                        .text_color(text_secondary)
                                        .truncate()
                                        .child(row.latest_line.clone()),
                                ),
                        )
                }))
                .into_any_element()
        };
        let all_chats = column.show_all_chats.then(|| paints.take());
        v_flex()
            .w(px(380.))
            .p_4()
            .rounded(px(9.))
            .bg(panel_bg)
            .border_1()
            .border_color(panel_border)
            .gap_3()
            .child(header)
            .child(rows)
            .when_some(all_chats, |column, paint| {
                column.child(self.today_role_button(
                    "today-all-chats",
                    self.hub.today_all_chats(),
                    paint,
                    |this, _, _| this.hub.open_today_all_chats(),
                    cx,
                ))
            })
    }

    pub(super) fn render_today_drafts_preview(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let preview = self.hub.today_drafts_preview()?;
        let today_surface = surface::today_obsidian_surface();
        let unread_surface = surface::today_unread_surface();
        let panel_bg = surface_rgba(unread_surface.panel_bg);
        let panel_border = surface_rgba(unread_surface.panel_border);
        let row_bg = surface_rgba(unread_surface.row_bg);
        let row_hover_bg = surface_rgba(unread_surface.row_hover_bg);
        let row_border = surface_rgba(unread_surface.row_border);
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let accent_tint = surface_rgba(unread_surface.count_pill_bg);
        let accent_border = surface_rgba(unread_surface.count_pill_border);
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        Some(
            v_flex()
                .id("today-drafts-preview")
                .w(px(380.))
                .p_4()
                .gap_3()
                .rounded(px(9.))
                .bg(panel_bg)
                .border_1()
                .border_color(panel_border)
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::Sparkles.asset_path())
                                        .size(px(14.))
                                        .text_color(accent),
                                )
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(body_size)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(text_primary)
                                        .child(preview.heading),
                                ),
                        )
                        .child(
                            div()
                                .px(px(8.))
                                .py(px(2.))
                                .rounded_full()
                                .bg(accent_tint)
                                .border_1()
                                .border_color(accent_border)
                                .font_family(today_surface.time_font_family)
                                .text_size(meta_size)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(accent)
                                .child(preview.total_count.to_string()),
                        ),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .children(preview.items.into_iter().enumerate().map(|(idx, item)| {
                            div()
                                .id(("today-draft-item", idx))
                                .px(px(10.))
                                .py(px(8.))
                                .rounded(px(7.))
                                .bg(row_bg)
                                .border_1()
                                .border_color(row_border)
                                .hover(move |s| s.bg(row_hover_bg))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.hub.open_today_drafts();
                                    cx.notify();
                                }))
                                .font_family("Inter")
                                .text_size(meta_size)
                                .text_color(text_secondary)
                                .truncate()
                                .child(item.summary)
                        })),
                )
                .child(
                    div()
                        .id("today-open-drafts")
                        .self_start()
                        .px(px(10.))
                        .py(px(5.))
                        .rounded(px(6.))
                        .bg(accent_tint)
                        .border_1()
                        .border_color(accent_border)
                        .font_family("Inter")
                        .text_size(meta_size)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(accent)
                        .hover(move |s| s.bg(accent).text_color(on_accent))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.hub.open_today_drafts();
                            cx.notify();
                        }))
                        .child(preview.open_label),
                )
                .into_any_element(),
        )
    }

    pub(super) fn render_today_quick_links(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let unread_surface = surface::today_unread_surface();
        let panel_bg = surface_rgba(unread_surface.panel_bg);
        let panel_border = surface_rgba(unread_surface.panel_border);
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

        let header = h_flex()
            .id("today-quick-links-header")
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(surface::LucideIcon::ExternalLink.asset_path())
                            .size(px(14.))
                            .text_color(if links.is_empty() {
                                text_secondary
                            } else {
                                accent
                            }),
                    )
                    .child(
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(body_size)
                            .text_color(text_primary)
                            .child(self.hub.today_quick_links_heading()),
                    ),
            )
            .child(
                div()
                    .id("today-quick-links-add-toggle")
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
                    ),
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
                            .id("today-quick-links-save")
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
            v_flex()
                .id("today-quick-links-empty")
                .items_center()
                .justify_center()
                .gap_3()
                .py_6()
                .child(
                    div()
                        .size(px(44.))
                        .rounded_full()
                        .bg(row_bg)
                        .border_1()
                        .border_color(row_border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(surface::LucideIcon::ExternalLink.asset_path())
                                .size(px(20.))
                                .text_color(text_muted),
                        ),
                )
                .child(
                    div()
                        .font_family("Inter")
                        .text_size(meta_size)
                        .text_color(text_secondary)
                        .child(self.hub.today_quick_links_empty()),
                )
                .into_any_element()
        } else {
            v_flex()
                .gap_2()
                .children(links.into_iter().enumerate().map(|(idx, row)| {
                    let row_group = SharedString::from(format!("today-quick-link-row-{idx}"));
                    let open_id = row.id.clone();
                    let remove_id = row.id.clone();
                    h_flex()
                        .id(("today-quick-link", idx))
                        .group(row_group.clone())
                        .items_center()
                        .gap(px(10.))
                        .p(px(10.))
                        .rounded(px(7.))
                        .bg(row_bg)
                        .border_1()
                        .border_color(row_border)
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
                                        .id(("today-quick-link-remove", idx))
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
            .w(px(380.))
            .p_4()
            .rounded(px(9.))
            .bg(panel_bg)
            .border_1()
            .border_color(panel_border)
            .gap_3()
            .child(header)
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
        div()
            .id(id)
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
            .child(label.into())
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
                        .id("today-back-to-agenda")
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
    if hub.today_unread_column().show_all_chats {
        actions.push(Other);
    }
    actions
}
