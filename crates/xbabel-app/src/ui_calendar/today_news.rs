use super::*;

pub(crate) struct TodayNewsFormState {
    pub(crate) open: bool,
    pub(crate) url_input: Entity<InputState>,
    pub(crate) title_input: Entity<InputState>,
    pub(crate) category_input: Entity<InputState>,
    pub(crate) error: Option<String>,
}

impl TodayNewsFormState {
    fn new(hub: &HubController, window: &mut Window, cx: &mut Context<XbabelHubView>) -> Self {
        let url_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(hub.today_news_url_placeholder()));
        let title_input = cx
            .new(|cx| InputState::new(window, cx).placeholder(hub.today_news_title_placeholder()));
        let category_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(hub.today_news_category_placeholder())
        });
        Self {
            open: true,
            url_input,
            title_input,
            category_input,
            error: None,
        }
    }
}

impl XbabelHubView {
    pub(super) fn render_today_news(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let today_surface = surface::today_obsidian_surface();
        let unread_surface = surface::today_unread_surface();
        let panel_bg = surface_rgba(unread_surface.panel_bg);
        let panel_border = surface_rgba(unread_surface.panel_border);
        let row_bg = surface_rgba(unread_surface.row_bg);
        let row_hover_bg = surface_rgba(unread_surface.row_hover_bg);
        let row_border = surface_rgba(unread_surface.row_border);
        let count_pill_bg = surface_rgba(unread_surface.count_pill_bg);
        let count_pill_border = surface_rgba(unread_surface.count_pill_border);
        let count_pill_text = surface_rgba(unread_surface.count_pill_text);
        let muted_pill_bg = surface_rgba(unread_surface.muted_pill_bg);
        let muted_pill_border = surface_rgba(unread_surface.muted_pill_border);
        let muted_pill_text = surface_rgba(unread_surface.muted_pill_text);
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

        let section = self.hub.today_news_section(Local::now());
        let form_open = self.today_news_form.as_ref().is_some_and(|form| form.open);
        let refresh_pending = self.hub.news_feed_refresh_pending();
        let refresh_tooltip = self.hub.today_news_refresh_label();
        let add_tooltip = self.hub.today_news_add_feed_label();
        let mark_read_tooltip = self.hub.today_news_mark_read_label();
        let mark_unread_tooltip = self.hub.today_news_mark_unread_label();

        let has_unread = section.unread_count > 0;
        let (badge_bg, badge_border, badge_text) = if has_unread {
            (count_pill_bg, count_pill_border, count_pill_text)
        } else {
            (muted_pill_bg, muted_pill_border, muted_pill_text)
        };

        let header = h_flex()
            .id("today-news-header")
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(surface::LucideIcon::FileText.asset_path())
                            .size(px(14.))
                            .text_color(if has_unread { accent } else { text_secondary }),
                    )
                    .child(
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(body_size)
                            .text_color(text_primary)
                            .child(self.hub.today_news_heading()),
                    )
                    .child(
                        div()
                            .px(px(7.))
                            .py(px(1.))
                            .rounded_full()
                            .bg(badge_bg)
                            .border_1()
                            .border_color(badge_border)
                            .font_family(today_surface.time_font_family)
                            .text_size(meta_size)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(badge_text)
                            .child(section.unread_count.to_string()),
                    ),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .spoken("today-news-refresh", Role::Button, refresh_tooltip)
                            .size(px(24.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(if refresh_pending { accent_tint } else { row_bg })
                            .border_1()
                            .border_color(if refresh_pending {
                                accent_border
                            } else {
                                row_border
                            })
                            .cursor_pointer()
                            .hover(move |s| s.bg(row_hover_bg))
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(refresh_tooltip)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hub.request_news_feed_refresh();
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::RotateCcw.asset_path())
                                    .size(px(12.))
                                    .text_color(if refresh_pending {
                                        accent
                                    } else {
                                        text_secondary
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .spoken("today-news-add-toggle", Role::Button, add_tooltip)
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
                                gpui_kit::component::tooltip::Tooltip::new(add_tooltip)
                                    .build(window, cx)
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(form) = this.today_news_form.as_mut() {
                                    form.open = !form.open;
                                    if !form.open {
                                        form.error = None;
                                    }
                                } else {
                                    this.today_news_form =
                                        Some(TodayNewsFormState::new(&this.hub, window, cx));
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Plus.asset_path())
                                    .size(px(13.))
                                    .text_color(if form_open { accent } else { text_secondary }),
                            ),
                    ),
            );

        let inline_form = self
            .today_news_form
            .as_ref()
            .filter(|f| f.open)
            .map(|form| {
                let error_line = form.error.clone();
                v_flex()
                    .id("today-news-add-form")
                    .p(px(10.))
                    .gap_2()
                    .rounded(px(7.))
                    .bg(row_bg)
                    .border_1()
                    .border_color(row_border)
                    .child(Input::new(&form.url_input))
                    .child(Input::new(&form.title_input))
                    .child(Input::new(&form.category_input))
                    .when_some(error_line, |box_el, err| {
                        box_el.child(
                            div()
                                .font_family("Inter")
                                .text_size(meta_size)
                                .text_color(accent)
                                .child(err),
                        )
                    })
                    .child(
                        h_flex().justify_end().child(
                            div()
                                .spoken(
                                    "today-news-add-save",
                                    Role::Button,
                                    self.hub.today_news_save_label(),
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
                                    let Some(form) = this.today_news_form.as_ref() else {
                                        return;
                                    };
                                    let url = form.url_input.read(cx).value().to_string();
                                    let title = form.title_input.read(cx).value().to_string();
                                    let category = form.category_input.read(cx).value().to_string();
                                    match this.hub.add_today_news_feed(
                                        &url,
                                        Some(&title),
                                        Some(&category),
                                    ) {
                                        Ok(_) => {
                                            if let Some(form) = this.today_news_form.as_mut() {
                                                form.url_input.update(cx, |input, cx| {
                                                    input.set_value("", window, cx)
                                                });
                                                form.title_input.update(cx, |input, cx| {
                                                    input.set_value("", window, cx)
                                                });
                                                form.category_input.update(cx, |input, cx| {
                                                    input.set_value("", window, cx)
                                                });
                                                form.error = None;
                                                form.open = false;
                                            }
                                        }
                                        Err(err) => {
                                            if let Some(form) = this.today_news_form.as_mut() {
                                                form.error = Some(err.message);
                                            }
                                        }
                                    }
                                    cx.notify();
                                }))
                                .child(self.hub.today_news_save_label()),
                        ),
                    )
                    .into_any_element()
            });

        let category_bar = (!section.categories.is_empty()).then(|| {
            let all_selected = section.selected_category.is_none();
            let mut pills = h_flex().flex_wrap().items_center().gap(px(6.));
            pills = pills.child(
                div()
                    .spoken(
                        "today-news-cat-all",
                        Role::Button,
                        self.hub.today_news_all_categories_label(),
                    )
                    .px(px(8.))
                    .py(px(3.))
                    .rounded_full()
                    .bg(if all_selected { accent_tint } else { row_bg })
                    .border_1()
                    .border_color(if all_selected {
                        accent_border
                    } else {
                        row_border
                    })
                    .font_family("Inter")
                    .text_size(meta_size)
                    .text_color(if all_selected { accent } else { text_secondary })
                    .cursor_pointer()
                    .hover(move |s| s.bg(row_hover_bg))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hub.set_today_news_category(None);
                        cx.notify();
                    }))
                    .child(self.hub.today_news_all_categories_label()),
            );
            for (idx, cat) in section.categories.iter().enumerate() {
                let selected = section.selected_category.as_deref() == Some(cat.as_str());
                let cat_value = cat.clone();
                pills = pills.child(
                    div()
                        .spoken(("today-news-cat", idx), Role::Button, cat.clone())
                        .px(px(8.))
                        .py(px(3.))
                        .rounded_full()
                        .bg(if selected { accent_tint } else { row_bg })
                        .border_1()
                        .border_color(if selected { accent_border } else { row_border })
                        .font_family("Inter")
                        .text_size(meta_size)
                        .text_color(if selected { accent } else { text_secondary })
                        .cursor_pointer()
                        .hover(move |s| s.bg(row_hover_bg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.hub.set_today_news_category(Some(cat_value.clone()));
                            cx.notify();
                        }))
                        .child(cat.clone()),
                );
            }
            pills.into_any_element()
        });

        let controls_row = h_flex()
            .id("today-news-controls")
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .spoken(
                                "today-news-filter-unread",
                                Role::Button,
                                self.hub.today_news_unread_tab_label(),
                            )
                            .px(px(8.))
                            .py(px(3.))
                            .rounded(px(5.))
                            .bg(if !section.show_all {
                                accent_tint
                            } else {
                                row_bg
                            })
                            .border_1()
                            .border_color(if !section.show_all {
                                accent_border
                            } else {
                                row_border
                            })
                            .font_family("Inter")
                            .text_size(meta_size)
                            .text_color(if !section.show_all {
                                accent
                            } else {
                                text_secondary
                            })
                            .cursor_pointer()
                            .hover(move |s| s.bg(row_hover_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hub.set_today_news_show_all(false);
                                cx.notify();
                            }))
                            .child(self.hub.today_news_unread_tab_label()),
                    )
                    .child(
                        div()
                            .spoken(
                                "today-news-filter-all",
                                Role::Button,
                                self.hub.today_news_all_tab_label(),
                            )
                            .px(px(8.))
                            .py(px(3.))
                            .rounded(px(5.))
                            .bg(if section.show_all {
                                accent_tint
                            } else {
                                row_bg
                            })
                            .border_1()
                            .border_color(if section.show_all {
                                accent_border
                            } else {
                                row_border
                            })
                            .font_family("Inter")
                            .text_size(meta_size)
                            .text_color(if section.show_all {
                                accent
                            } else {
                                text_secondary
                            })
                            .cursor_pointer()
                            .hover(move |s| s.bg(row_hover_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hub.set_today_news_show_all(true);
                                cx.notify();
                            }))
                            .child(self.hub.today_news_all_tab_label()),
                    ),
            )
            .when(has_unread, |bar| {
                bar.child(
                    div()
                        .spoken(
                            "today-news-mark-all-read",
                            Role::Button,
                            self.hub.today_news_mark_all_read_label(),
                        )
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(5.))
                        .font_family("Inter")
                        .text_size(meta_size)
                        .text_color(text_secondary)
                        .cursor_pointer()
                        .hover(move |s| s.bg(row_hover_bg).text_color(text_primary))
                        .on_click(cx.listener(|this, _, _, cx| {
                            let written = this.hub.mark_all_today_news_read();
                            this.show_write(written);
                            cx.notify();
                        }))
                        .child(self.hub.today_news_mark_all_read_label()),
                )
            });

        let body = if section.rows.is_empty() {
            let empty_text = if section.has_feeds {
                self.hub.today_news_empty_all_read()
            } else {
                self.hub.today_news_empty_no_feeds()
            };
            v_flex()
                .id("today-news-empty")
                .items_center()
                .justify_center()
                .gap_2()
                .py_6()
                .child(
                    div()
                        .font_family("Inter")
                        .text_size(meta_size)
                        .text_color(text_secondary)
                        .child(empty_text),
                )
                .into_any_element()
        } else {
            v_flex()
                .gap_2()
                .children(section.rows.into_iter().enumerate().map(|(idx, row)| {
                    let open_feed_id = row.feed_id.clone();
                    let open_item_id = row.item_id.clone();
                    let toggle_feed_id = row.feed_id.clone();
                    let toggle_item_id = row.item_id.clone();
                    let toggle_tooltip = if row.read {
                        mark_unread_tooltip
                    } else {
                        mark_read_tooltip
                    };
                    let title_color = if row.read {
                        text_secondary
                    } else {
                        text_primary
                    };
                    let title_weight = if row.read {
                        FontWeight::NORMAL
                    } else {
                        FontWeight::MEDIUM
                    };

                    h_flex()
                        .spoken(
                            ("today-news-row", idx),
                            Role::ListItem,
                            self.hub.today_news_spoken(&row),
                        )
                        .items_start()
                        .gap(px(8.))
                        .p(px(10.))
                        .rounded(px(7.))
                        .bg(row_bg)
                        .border_1()
                        .border_color(row_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(row_hover_bg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let _ = this.hub.open_today_news_item(
                                &open_feed_id,
                                &open_item_id,
                                &XdgUrlOpener,
                            );
                            cx.notify();
                        }))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .font_family("Inter")
                                        .text_size(body_size)
                                        .font_weight(title_weight)
                                        .text_color(title_color)
                                        .truncate()
                                        .child(row.title),
                                )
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
                                                .text_size(meta_size)
                                                .text_color(text_muted)
                                                .truncate()
                                                .child(row.source_name),
                                        )
                                        .child(
                                            div()
                                                .flex_none()
                                                .font_family(today_surface.time_font_family)
                                                .text_size(meta_size)
                                                .text_color(text_muted)
                                                .child(row.relative_time),
                                        ),
                                )
                                .when_some(row.excerpt, |col, excerpt| {
                                    col.child(
                                        div()
                                            .font_family("Inter")
                                            .text_size(meta_size)
                                            .text_color(text_secondary)
                                            .truncate()
                                            .child(excerpt),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .spoken(
                                    ("today-news-toggle-read", idx),
                                    Role::Button,
                                    toggle_tooltip,
                                )
                                .flex_none()
                                .size(px(22.))
                                .rounded(px(5.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(panel_bg))
                                .tooltip(move |window, cx| {
                                    gpui_kit::component::tooltip::Tooltip::new(toggle_tooltip)
                                        .build(window, cx)
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    let written = this.hub.toggle_today_news_item_read(
                                        &toggle_feed_id,
                                        &toggle_item_id,
                                    );
                                    this.show_write(written);
                                    cx.notify();
                                }))
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::Check.asset_path())
                                        .size(px(12.))
                                        .text_color(if row.read { accent } else { text_muted }),
                                ),
                        )
                }))
                .into_any_element()
        };

        let expand_control =
            (section.total_matching > controller::TODAY_NEWS_PAGE_CAP).then(|| {
                let next_expanded = !section.expanded;
                let label = if section.expanded {
                    self.hub.today_news_show_less_label().to_string()
                } else {
                    self.hub.today_news_show_more_label(
                        section.total_matching - controller::TODAY_NEWS_PAGE_CAP,
                    )
                };
                div()
                    .spoken("today-news-expand-toggle", Role::Button, label.clone())
                    .w_full()
                    .py(px(5.))
                    .rounded(px(6.))
                    .bg(row_bg)
                    .border_1()
                    .border_color(row_border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family("Inter")
                    .text_size(meta_size)
                    .text_color(text_secondary)
                    .cursor_pointer()
                    .hover(move |s| s.bg(row_hover_bg).text_color(text_primary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.set_today_news_expanded(next_expanded);
                        cx.notify();
                    }))
                    .child(label)
                    .into_any_element()
            });

        v_flex()
            .id("today-news")
            .w_full()
            .p_4()
            .rounded(px(9.))
            .bg(panel_bg)
            .border_1()
            .border_color(panel_border)
            .gap_3()
            .child(header)
            .children(inline_form)
            .children(category_bar)
            .child(controls_row)
            .child(body)
            .children(expand_control)
    }
}
