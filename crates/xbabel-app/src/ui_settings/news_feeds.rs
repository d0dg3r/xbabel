use super::*;

pub(crate) struct NewsFeedsUiState {
    pub(crate) url_input: Entity<InputState>,
    pub(crate) title_input: Entity<InputState>,
    pub(crate) category_input: Entity<InputState>,
    pub(crate) context: ContextKind,
    pub(crate) editing_feed_id: Option<String>,
    pub(crate) status: Option<(String, bool)>,
}

impl NewsFeedsUiState {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<XbabelHubView>,
        hub: &HubController,
    ) -> Self {
        let copy = hub.settings_news_feeds_copy();
        let url_input = cx.new(|cx| InputState::new(window, cx).placeholder(copy.url_placeholder));
        let title_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(copy.title_placeholder));
        let category_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(copy.category_placeholder));
        Self {
            url_input,
            title_input,
            category_input,
            context: ContextKind::Work,
            editing_feed_id: None,
            status: None,
        }
    }
}

impl XbabelHubView {
    fn reset_news_feed_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.news_feeds_ui.editing_feed_id = None;
        self.news_feeds_ui.context = ContextKind::Work;
        self.news_feeds_ui
            .url_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.news_feeds_ui
            .title_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.news_feeds_ui
            .category_input
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    fn start_editing_news_feed(
        &mut self,
        row: &controller::SettingsNewsFeedRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.news_feeds_ui.editing_feed_id = Some(row.id.clone());
        self.news_feeds_ui.context = row.context;
        self.news_feeds_ui.status = None;
        let url = row.url.clone();
        let title = row.title.clone().unwrap_or_default();
        let category = row.category.clone().unwrap_or_default();
        self.news_feeds_ui
            .url_input
            .update(cx, |input, cx| input.set_value(url, window, cx));
        self.news_feeds_ui
            .title_input
            .update(cx, |input, cx| input.set_value(title, window, cx));
        self.news_feeds_ui
            .category_input
            .update(cx, |input, cx| input.set_value(category, window, cx));
        cx.notify();
    }

    fn submit_news_feed_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let copy = self.hub.settings_news_feeds_copy();
        let url = self.news_feeds_ui.url_input.read(cx).value().to_string();
        let title = self.news_feeds_ui.title_input.read(cx).value().to_string();
        let category = self
            .news_feeds_ui
            .category_input
            .read(cx)
            .value()
            .to_string();
        let context = self.news_feeds_ui.context;
        let result = if let Some(feed_id) = self.news_feeds_ui.editing_feed_id.clone() {
            self.hub
                .update_news_feed(&feed_id, &url, Some(&title), Some(&category), context)
                .map(|_| copy.updated_notice.to_string())
        } else {
            self.hub
                .add_news_feed(&url, Some(&title), Some(&category), context)
                .map(|_| copy.added_notice.to_string())
        };
        match result {
            Ok(notice) => {
                self.reset_news_feed_form(window, cx);
                self.news_feeds_ui.status = Some((notice, false));
            }
            Err(err) => {
                self.news_feeds_ui.status = Some((err.to_string(), true));
            }
        }
        cx.notify();
    }

    pub(super) fn render_news_feeds_page(
        &self,
        identified: Option<SettingsField>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let copy = self.hub.settings_news_feeds_copy();
        let rows = self.hub.settings_news_feeds();
        let refresh_pending = self.hub.news_feed_refresh_requested();
        let editing = self.news_feeds_ui.editing_feed_id.is_some();
        let selected_context = self.news_feeds_ui.context;
        let status = self.news_feeds_ui.status.clone();
        let work_label = self
            .hub
            .settings_news_feed_context_label(ContextKind::Work)
            .to_string();
        let personal_label = self
            .hub
            .settings_news_feed_context_label(ContextKind::Personal)
            .to_string();
        let refresh_label = if refresh_pending {
            copy.refresh_requested.to_string()
        } else {
            copy.refresh_now.to_string()
        };
        let form_heading = if editing {
            copy.edit_heading.to_string()
        } else {
            copy.add_heading.to_string()
        };
        let submit_label = if editing {
            copy.save_button.to_string()
        } else {
            copy.add_button.to_string()
        };
        let body_font = surface::settings_body();
        let meta_font = surface::settings_meta();
        let body_size = self.step_size(surface::ShellStep::Body);
        let meta_size = self.step_size(surface::ShellStep::Meta);
        let border = Self::settings_rgba(surface::settings_obsidian_surface().border_default);
        let card_bg = Self::settings_rgba(surface::settings_card());
        let body_color = Self::settings_rgba(body_font.color);
        let meta_color = Self::settings_rgba(meta_font.color);

        let overview_card = v_flex()
            .id("settings-news-feeds-overview")
            .w_full()
            .p_4()
            .rounded_lg()
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .when(
                                        identified == Some(SettingsField::NewsFeeds),
                                        Self::tint_identified,
                                    )
                                    .font_family(body_font.family)
                                    .font_weight(FontWeight(f32::from(body_font.weight)))
                                    .text_size(px(f32::from(body_size)))
                                    .text_color(body_color)
                                    .child(copy.overview_title),
                            )
                            .child(
                                div()
                                    .font_family(meta_font.family)
                                    .font_weight(FontWeight(f32::from(meta_font.weight)))
                                    .text_size(px(f32::from(meta_size)))
                                    .text_color(meta_color)
                                    .child(copy.overview_subtitle),
                            ),
                    )
                    .child(self.settings_choice_button(
                        "settings-news-feeds-refresh",
                        refresh_label,
                        refresh_pending,
                        |this, _, cx| {
                            this.hub.request_news_feed_refresh();
                            cx.notify();
                        },
                        cx,
                    )),
            );

        let form_card = v_flex()
            .id("settings-news-feeds-form")
            .w_full()
            .p_4()
            .rounded_lg()
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .gap_3()
            .child(
                div()
                    .font_family(body_font.family)
                    .font_weight(FontWeight(f32::from(body_font.weight)))
                    .text_size(px(f32::from(body_size)))
                    .text_color(body_color)
                    .child(form_heading),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .font_family(meta_font.family)
                            .font_weight(FontWeight(f32::from(meta_font.weight)))
                            .text_size(px(f32::from(meta_size)))
                            .text_color(meta_color)
                            .child(copy.url_label),
                    )
                    .child(Input::new(&self.news_feeds_ui.url_input)),
            )
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_1()
                            .child(
                                div()
                                    .font_family(meta_font.family)
                                    .font_weight(FontWeight(f32::from(meta_font.weight)))
                                    .text_size(px(f32::from(meta_size)))
                                    .text_color(meta_color)
                                    .child(copy.title_label),
                            )
                            .child(Input::new(&self.news_feeds_ui.title_input)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_1()
                            .child(
                                div()
                                    .font_family(meta_font.family)
                                    .font_weight(FontWeight(f32::from(meta_font.weight)))
                                    .text_size(px(f32::from(meta_size)))
                                    .text_color(meta_color)
                                    .child(copy.category_label),
                            )
                            .child(Input::new(&self.news_feeds_ui.category_input)),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .font_family(meta_font.family)
                            .font_weight(FontWeight(f32::from(meta_font.weight)))
                            .text_size(px(f32::from(meta_size)))
                            .text_color(meta_color)
                            .child(copy.context_label),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(self.settings_choice_button(
                                "settings-news-feed-ctx-work",
                                work_label,
                                selected_context == ContextKind::Work,
                                |this, _, cx| {
                                    this.news_feeds_ui.context = ContextKind::Work;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(self.settings_choice_button(
                                "settings-news-feed-ctx-personal",
                                personal_label,
                                selected_context == ContextKind::Personal,
                                |this, _, cx| {
                                    this.news_feeds_ui.context = ContextKind::Personal;
                                    cx.notify();
                                },
                                cx,
                            )),
                    ),
            )
            .when_some(status, |card, (message, _is_error)| {
                card.child(
                    div()
                        .id("settings-news-feeds-status")
                        .font_family(meta_font.family)
                        .font_weight(FontWeight(f32::from(meta_font.weight)))
                        .text_size(px(f32::from(meta_size)))
                        .text_color(meta_color)
                        .child(message),
                )
            })
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .when(editing, |row| {
                        row.child(self.settings_choice_button(
                            "settings-news-feed-cancel",
                            copy.cancel_button.to_string(),
                            false,
                            |this, window, cx| {
                                this.reset_news_feed_form(window, cx);
                                this.news_feeds_ui.status = None;
                                cx.notify();
                            },
                            cx,
                        ))
                    })
                    .child(self.settings_choice_button(
                        "settings-news-feed-submit",
                        submit_label,
                        true,
                        |this, window, cx| {
                            this.submit_news_feed_form(window, cx);
                        },
                        cx,
                    )),
            );

        let mut list_card = v_flex()
            .id("settings-news-feeds-list")
            .w_full()
            .p_4()
            .rounded_lg()
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .gap_3()
            .child(
                div()
                    .font_family(body_font.family)
                    .font_weight(FontWeight(f32::from(body_font.weight)))
                    .text_size(px(f32::from(body_size)))
                    .text_color(body_color)
                    .child(copy.list_heading),
            );

        if rows.is_empty() {
            list_card = list_card.child(
                div()
                    .font_family(meta_font.family)
                    .font_weight(FontWeight(f32::from(meta_font.weight)))
                    .text_size(px(f32::from(meta_size)))
                    .text_color(meta_color)
                    .child(copy.empty_list),
            );
        } else {
            for (index, row) in rows.into_iter().enumerate() {
                let status_line = self.hub.settings_news_feed_status_line(&row);
                let context_badge = self.hub.settings_news_feed_context_label(row.context);
                let toggle_label = if row.enabled {
                    copy.enabled_label.to_string()
                } else {
                    copy.disabled_label.to_string()
                };
                let subtitle = match row.category.as_deref() {
                    Some(cat) if !cat.is_empty() => {
                        format!("{} · {cat} · {context_badge}", row.url)
                    }
                    _ => format!("{} · {context_badge}", row.url),
                };
                let toggle_id = row.id.clone();
                let next_enabled = !row.enabled;
                let edit_row = row.clone();
                let delete_id = row.id.clone();
                let deleted_notice = copy.deleted_notice.to_string();

                list_card = list_card.child(
                    v_flex()
                        .id(("settings-news-feed-row", index))
                        .p_3()
                        .rounded_md()
                        .border_1()
                        .border_color(border)
                        .gap_2()
                        .child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_1()
                                        .child(
                                            div()
                                                .font_family(body_font.family)
                                                .font_weight(FontWeight(f32::from(
                                                    body_font.weight,
                                                )))
                                                .text_size(px(f32::from(body_size)))
                                                .text_color(body_color)
                                                .child(row.display_title),
                                        )
                                        .child(
                                            div()
                                                .font_family(meta_font.family)
                                                .font_weight(FontWeight(f32::from(
                                                    meta_font.weight,
                                                )))
                                                .text_size(px(f32::from(meta_size)))
                                                .text_color(meta_color)
                                                .child(subtitle),
                                        )
                                        .child(
                                            div()
                                                .font_family(meta_font.family)
                                                .font_weight(FontWeight(f32::from(
                                                    meta_font.weight,
                                                )))
                                                .text_size(px(f32::from(meta_size)))
                                                .text_color(meta_color)
                                                .child(status_line),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(self.settings_choice_button(
                                            ("settings-news-feed-toggle", index),
                                            toggle_label,
                                            row.enabled,
                                            move |this, _, cx| {
                                                if let Err(err) = this
                                                    .hub
                                                    .set_news_feed_enabled(&toggle_id, next_enabled)
                                                {
                                                    this.news_feeds_ui.status =
                                                        Some((err.to_string(), true));
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                        .child(self.settings_choice_button(
                                            ("settings-news-feed-edit", index),
                                            copy.edit_button.to_string(),
                                            false,
                                            move |this, window, cx| {
                                                this.start_editing_news_feed(&edit_row, window, cx);
                                            },
                                            cx,
                                        ))
                                        .child(self.settings_choice_button(
                                            ("settings-news-feed-delete", index),
                                            copy.delete_button.to_string(),
                                            false,
                                            move |this, window, cx| {
                                                match this.hub.delete_news_feed(&delete_id) {
                                                    Ok(()) => {
                                                        if this
                                                            .news_feeds_ui
                                                            .editing_feed_id
                                                            .as_deref()
                                                            == Some(delete_id.as_str())
                                                        {
                                                            this.reset_news_feed_form(window, cx);
                                                        }
                                                        this.news_feeds_ui.status =
                                                            Some((deleted_notice.clone(), false));
                                                    }
                                                    Err(err) => {
                                                        this.news_feeds_ui.status =
                                                            Some((err.to_string(), true));
                                                    }
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        )),
                                ),
                        ),
                );
            }
        }

        v_flex()
            .id("settings-news-feeds-page")
            .gap_4()
            .child(overview_card)
            .child(form_card)
            .child(list_card)
    }
}
