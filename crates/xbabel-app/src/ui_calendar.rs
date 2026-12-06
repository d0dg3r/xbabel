use super::*;

pub(crate) struct TodayPaints {
    next: std::vec::IntoIter<surface::ActionPaint>,
}

impl TodayPaints {
    fn from_actions(actions: &[surface::TodayAction], front: surface::FrontSurface) -> Self {
        Self {
            next: surface::today_action_paints(actions)
                .into_iter()
                .map(|paint| {
                    let (fill, text) = surface::section_button(front, paint.fill, paint.text);
                    surface::ActionPaint { fill, text }
                })
                .collect::<Vec<_>>()
                .into_iter(),
        }
    }

    fn take(&mut self) -> surface::ActionPaint {
        self.next.next().expect("Today action paint")
    }

    fn finish(mut self) {
        assert!(self.next.next().is_none(), "unused Today action paint");
    }
}

fn inter_line(
    step: surface::TypeStep,
    size_px: u16,
    label: impl Into<SharedString>,
) -> impl IntoElement {
    let mut paint = surface::type_step(step);
    paint.size_px = size_px;
    div()
        .font_family(paint.family)
        .font_weight(FontWeight(f32::from(paint.weight)))
        .text_size(px(f32::from(paint.size_px)))
        .text_color(surface_rgba(paint.color))
        .child(label.into())
}

struct CodeBlockCardProps<'a> {
    source: &'a str,
    language: Option<&'a str>,
    fallback_language: &'a str,
    copy_label: &'a str,
    copied_label: &'a str,
    copied: bool,
    copy_key: String,
    clipboard_text: String,
}

fn code_block_card_el(
    props: CodeBlockCardProps<'_>,
    cx: &mut Context<XbabelHubView>,
) -> AnyElement {
    let CodeBlockCardProps {
        source,
        language,
        fallback_language,
        copy_label,
        copied_label,
        copied,
        copy_key,
        clipboard_text,
    } = props;
    let paint = surface::pro_stream_code_card(language);
    let plain = surface::ObsidianText::Primary.color();
    let mut source_row = h_flex().flex_wrap().w_full();
    for span in surface::code_syntax_spans(source, language) {
        let color = span.color.unwrap_or(plain);
        source_row = source_row.child(div().text_color(surface_rgba(color)).child(span.text));
    }
    let lang_label = language
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(fallback_language)
        .to_string();
    let copy_text = if copied {
        copied_label.to_string()
    } else {
        copy_label.to_string()
    };
    let copy_color = if copied {
        paint.copied_text
    } else {
        paint.copy_text
    };
    let copy_id = copy_key.clone();
    let header = h_flex()
        .h(px(30.))
        .w_full()
        .px(px(12.))
        .items_center()
        .justify_between()
        .bg(surface_rgba(paint.header_bg))
        .border_b_1()
        .border_color(surface_rgba(paint.header_divider))
        .child(
            div()
                .font_family(paint.source_family)
                .text_size(px(11.))
                .text_color(surface_rgba(paint.language_color))
                .child(lang_label),
        )
        .child(
            div()
                .id(copy_id)
                .px(px(7.))
                .py(px(2.))
                .rounded(px(4.))
                .font_family("Inter")
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(surface_rgba(copy_color))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(clipboard_text.clone()));
                    this.copied_code_block_id = Some(copy_key.clone());
                    cx.notify();
                }))
                .child(copy_text),
        );
    v_flex()
        .mt(px(6.))
        .w_full()
        .rounded(px(8.))
        .bg(surface_rgba(paint.body_bg))
        .border_1()
        .border_color(surface_rgba(paint.border))
        .overflow_hidden()
        .child(header)
        .child(
            div()
                .w_full()
                .px(px(13.))
                .py(px(11.))
                .font_family(paint.source_family)
                .text_size(px(12.))
                .child(source_row),
        )
        .into_any_element()
}

fn hub_civil_today(hub: &HubController) -> NaiveDate {
    let zone: chrono_tz::Tz = hub.hub_time_zone().parse().unwrap_or(chrono_tz::UTC);
    Utc::now().with_timezone(&zone).date_naive()
}

fn calendar_grid_column_min_w() -> gpui::Pixels {
    surface::shell_geometry_px(surface::shell_geometry().calendar_column_min_width_px)
}

impl XbabelHubView {
    pub(crate) fn render_session_starts(
        &self,
        prefix: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let specs: Vec<_> = self
            .hub
            .teams_session_specs()
            .into_iter()
            .filter(|spec| {
                self.hub
                    .chats_and_calls_offer_start_control(&spec.account_id)
            })
            .collect();
        h_flex()
            .gap_2()
            .children(specs.into_iter().enumerate().map(|(idx, spec)| {
                let kind = self.hub.session_kind_label(spec.kind);
                let label = format!(
                    "{kind} · {}",
                    self.hub.account_display_name(&spec.account_id)
                );
                let account_id = spec.account_id.clone();
                Self::pill_button(
                    (prefix, idx),
                    label,
                    false,
                    move |this, _, cx| {
                        this.hub.open_teams_window_from_chats_or_calls(&account_id);
                        cx.notify();
                    },
                    cx,
                )
            }))
    }

    pub(crate) fn render_compact_directory_search(
        &self,
        scope: &'static str,
        meta: surface::TypeFace,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dropdown_open = self.hub.directory_dropdown_open();
        let rows = self.hub.calls_people_rows();
        let has_query = !self.hub.calls_people_search_text().trim().is_empty();
        div()
            .id(SharedString::from(format!("{scope}-directory-search-box")))
            .relative()
            .w(px(265.))
            .child(
                h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.directory_search_input)),
                    )
                    .when(dropdown_open, |row| {
                        row.child(Self::shell_action(
                            SharedString::from(format!("{scope}-directory-search-close")),
                            "×",
                            surface::ShellAction::Back,
                            paints,
                            |this, _, cx| {
                                this.hub.close_directory_dropdown();
                                cx.notify();
                            },
                            cx,
                        ))
                    }),
            )
            .when(dropdown_open, |box_el| {
                // Later Conversation rows in the same scroll pane paint after a
                // plain absolute child and cover the hits. `deferred` paints
                // after that pane; `occlude` keeps the pointer on the hits.
                box_el.child(deferred(
                    v_flex()
                        .id(SharedString::from(format!(
                            "{scope}-directory-search-dropdown"
                        )))
                        .occlude()
                        .absolute()
                        .top_full()
                        .left_0()
                        .w(px(410.))
                        .mt_1()
                        .p_2()
                        .gap_1()
                        .rounded_md()
                        .bg(surface_rgba(surface::ObsidianElevation::Elevated.color()))
                        .border_1()
                        .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
                        .when(rows.is_empty(), |panel| {
                            panel.child(Self::shell_text(
                                meta,
                                if has_query {
                                    self.hub.directory_search_empty_label()
                                } else {
                                    self.hub.directory_search_placeholder()
                                },
                            ))
                        })
                        .children(rows.into_iter().enumerate().map(|(idx, row)| {
                            let (title, subtitle, paths) = match row {
                                crate::controller::CallsPeopleRow::Person {
                                    display_name,
                                    paths,
                                    ..
                                } => (display_name, String::new(), paths),
                                crate::controller::CallsPeopleRow::Directory {
                                    directory_person,
                                    account_label,
                                    paths,
                                } => {
                                    let subtitle = match directory_person.email {
                                        Some(email) => format!("{email} · {account_label}"),
                                        None => account_label,
                                    };
                                    (directory_person.display_name, subtitle, paths)
                                }
                            };
                            let mut actions = h_flex().items_center().gap_1();
                            for (path_index, action) in paths.into_iter().enumerate() {
                                let paint = match action.path {
                                    crate::controller::CallsPeoplePath::Chat { .. } => {
                                        surface::ShellAction::Refresh
                                    }
                                    crate::controller::CallsPeoplePath::Audio { .. }
                                    | crate::controller::CallsPeoplePath::Video { .. }
                                    | crate::controller::CallsPeoplePath::SipAudio { .. } => {
                                        surface::ShellAction::PlaceCall
                                    }
                                };
                                actions = actions.child(Self::shell_action(
                                    SharedString::from(format!(
                                        "{scope}-calls-path-{idx}-{path_index}"
                                    )),
                                    action.label,
                                    paint,
                                    paints,
                                    move |this, _, cx| {
                                        let _ = this.hub.choose_calls_people_path(idx, path_index);
                                        cx.notify();
                                    },
                                    cx,
                                ));
                            }
                            h_flex()
                                .id((scope, idx))
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .p_2()
                                .rounded_sm()
                                .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
                                .border_1()
                                .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
                                .child(
                                    v_flex()
                                        .id(("calls-people-hit", idx))
                                        .flex_1()
                                        .min_w_0()
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let _ = this.hub.choose_calls_people_row(idx);
                                            cx.notify();
                                        }))
                                        .child(Self::shell_text(meta, title))
                                        .child(Self::shell_text(meta, subtitle)),
                                )
                                .child(actions)
                        })),
                ))
            })
    }

    fn render_neuer_chat_hits(
        &self,
        meta: surface::TypeFace,
        paints: &[surface::ShellActionPaint],
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let rows = self.hub.neuer_chat_rows();
        let mut list = v_flex()
            .id("neuer-chat")
            .gap(px(4.))
            .child(Input::new(&self.neuer_chat_input));
        for (index, row) in rows.into_iter().enumerate() {
            match row {
                crate::controller::NeuerChatRow::Person {
                    display_name,
                    paths,
                    ..
                } => {
                    if paths.len() == 1 {
                        list = list.child(Self::navigation_control(
                            ("neuer-chat-row", index),
                            display_name,
                            false,
                            move |this, _, cx| {
                                let _ = this.hub.choose_neuer_chat_row(index);
                                cx.notify();
                            },
                            cx,
                        ));
                    } else {
                        let mut line = h_flex()
                            .id(("neuer-chat-row", index))
                            .items_center()
                            .gap_1()
                            .child(Self::shell_text(meta, display_name));
                        for (path_index, path) in paths.into_iter().enumerate() {
                            line = line.child(Self::shell_action(
                                SharedString::from(format!("neuer-chat-path-{index}-{path_index}")),
                                path.label,
                                surface::ShellAction::Refresh,
                                paints,
                                move |this, _, cx| {
                                    let _ = this.hub.choose_neuer_chat_path(index, path_index);
                                    cx.notify();
                                },
                                cx,
                            ));
                        }
                        list = list.child(line);
                    }
                }
                crate::controller::NeuerChatRow::Directory {
                    directory_person,
                    account_label,
                } => {
                    let label = format!("{}  {account_label}", directory_person.display_name);
                    list = list.child(Self::navigation_control(
                        ("neuer-chat-directory", index),
                        label,
                        false,
                        move |this, _, cx| {
                            let _ = this.hub.choose_neuer_chat_row(index);
                            cx.notify();
                        },
                        cx,
                    ));
                }
            }
        }
        list
    }

    pub(super) fn schedule_list_filter_sync(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let section = self.hub.section();
        if !matches!(
            section,
            HubSection::Chats | HubSection::Groups | HubSection::Channels
        ) || self.list_filter_bound == Some(section)
        {
            return;
        }
        cx.on_next_frame(window, |this, window, cx| {
            this.sync_list_filter_input(window, cx);
            cx.notify();
        });
    }

    fn sync_list_filter_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let section = self.hub.section();
        if !matches!(
            section,
            HubSection::Chats | HubSection::Groups | HubSection::Channels
        ) {
            return;
        }
        if self.list_filter_bound == Some(section) {
            return;
        }
        self.list_filter_bound = Some(section);
        let placeholder = self.hub.list_filter_placeholder().to_string();
        let query = self.hub.chat_filter_query().to_string();
        self.chat_filter_input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx);
            input.set_value(query, window, cx);
        });
    }

    pub(crate) fn render_chats(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let paints = self.chats_and_calls_paints();
        let pane = surface::chat_list_pane_geometry();
        let panel_bg = surface_rgba(pane.panel_bg);
        let selected_bg = surface_rgba(pane.selected_row_bg);
        let accent = surface_rgba(pane.selected_indicator_color);
        let unread_dot_color = surface_rgba(pane.unread_dot_color);
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let elevated_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let active_bg = surface_rgba(surface::ObsidianElevation::Active.color());
        let input_bg = surface_rgba(surface::ObsidianElevation::Input.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let accent_tint = surface_rgba(surface::ObsidianAccent::Tint.color());

        let meta = self.shell_face(surface::ShellPage::Chats, surface::ShellStep::Meta);
        let error = surface::status(surface::StatusRole::Error);
        let pro_stream = surface::pro_stream_layout();
        let composer_paint = surface::composer_surface(false);
        let sheet = self
            .hub
            .person_sheet()
            .is_some()
            .then(|| self.render_person_sheet(cx).into_any_element());
        let on_channels = self.hub.section() == HubSection::Channels;
        let neuer_chat = self.hub.conversation_list_shows_neuer_chat()
            && self.hub.neuer_chat_replaces_conversation_list();
        let list_rows = if on_channels {
            Vec::new()
        } else if self.hub.section() == HubSection::Groups {
            self.hub.group_list_rows()
        } else {
            self.hub.chat_list_rows()
        };
        let channel_rows = if on_channels {
            self.hub.channel_list_rows()
        } else {
            Vec::new()
        };
        let pane_heading = self.hub.list_pane_heading();
        let list_empty = if on_channels {
            channel_rows.is_empty()
        } else {
            list_rows.is_empty()
        };
        let count_changed = self.chat_list.item_count() != list_rows.len();
        if count_changed {
            self.chat_list.reset(list_rows.len());
            self.chat_list_revealed = None;
        }
        let selected_idx = list_rows.iter().position(|row| row.selected);
        if !count_changed && selected_idx != self.chat_list_revealed {
            if let Some(idx) = selected_idx {
                self.chat_list.scroll_to_reveal_item(idx);
            }
            self.chat_list_revealed = selected_idx;
        }
        let chat_list = self.chat_list.clone();
        let conversations = self.hub.visible_conversations();
        let channels = self.hub.visible_channels();
        let thread = self.hub.open_thread().cloned();
        let active_tab = self.hub.chat_triage_tab();
        let counts = self.hub.chat_triage_counts();
        let filter_active = active_tab != crate::controller::ChatTriageTab::All
            || !self.hub.chat_filter_query().trim().is_empty();
        let (nav_key_j, nav_key_k) = self.hub.chats_navigation_keys();

        let triage_tabs = [
            (
                crate::controller::ChatTriageTab::All,
                counts.all,
                "chat-triage-all",
            ),
            (
                crate::controller::ChatTriageTab::Unread,
                counts.unread,
                "chat-triage-unread",
            ),
            (
                crate::controller::ChatTriageTab::Mentions,
                counts.mentions,
                "chat-triage-mentions",
            ),
        ];

        let left_pane = v_flex()
            .id("chat-list-pane")
            .w(surface::shell_geometry_px(pane.width_px))
            .flex_none()
            .h_full()
            .min_h_0()
            .bg(panel_bg)
            .border_r_1()
            .border_color(border_subtle)
            .child(
                h_flex()
                    .h(px(50.))
                    .flex_none()
                    .px(px(14.))
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(border_subtle)
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary)
                            .child(pane_heading),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .child(Self::shell_action(
                                "chat-refresh",
                                self.hub.chats_refresh_label(),
                                surface::ShellAction::Refresh,
                                &paints,
                                |this, _, cx| {
                                    this.hub.refresh_live_inbox_at(Local::now().hour() as u8);
                                    cx.notify();
                                },
                                cx,
                            ))
                            .when(
                                self.hub.conversation_list_shows_neuer_chat() && !neuer_chat,
                                |actions| {
                                    actions.child(Self::shell_action(
                                        "neuer-chat",
                                        self.hub.neuer_chat_label(),
                                        surface::ShellAction::Refresh,
                                        &paints,
                                        |this, _, cx| {
                                            this.hub.begin_neuer_chat();
                                            cx.notify();
                                        },
                                        cx,
                                    ))
                                },
                            )
                            .when(neuer_chat, |actions| {
                                    actions.child(Self::shell_action(
                                        "neuer-chat-cancel",
                                        self.hub.neuer_chat_cancel_label(),
                                        surface::ShellAction::Back,
                                        &paints,
                                        |this, _, cx| {
                                            this.hub.cancel_neuer_chat();
                                            cx.notify();
                                        },
                                        cx,
                                    ))
                                },
                            )
                            .children(self.hub.load_more_conversations_label().map(|label| {
                                Self::shell_action(
                                    "chat-load-more",
                                    label,
                                    surface::ShellAction::Refresh,
                                    &paints,
                                    |this, _, cx| {
                                        this.hub.load_more_conversations();
                                        cx.notify();
                                    },
                                    cx,
                                )
                            })),
                    ),
            )
            .when_some(self.hub.older_chats_label(), |pane, label| {
                pane.child(
                    div()
                        .px(px(14.))
                        .py(px(6.))
                        .text_size(px(11.))
                        .text_color(text_muted)
                        .child(label.to_string()),
                )
            })
            .when(!neuer_chat, |column| {
                    column.child(
                        v_flex()
                            .px(px(10.))
                            .py(px(8.))
                            .gap(px(8.))
                            .border_b_1()
                            .border_color(border_subtle)
                            .child(
                                h_flex()
                                    .h(px(30.))
                                    .px(px(9.))
                                    .rounded(px(6.))
                                    .bg(input_bg)
                                    .border_1()
                                    .border_color(border_subtle)
                                    .items_center()
                                    .gap(px(7.))
                                    .child(
                                        svg()
                                            .path(surface::LucideIcon::Search.asset_path())
                                            .size(px(13.))
                                            .flex_none()
                                            .text_color(text_muted),
                                    )
                                    .child(div().flex_1().min_w_0().child(
                                        Input::new(&self.chat_filter_input).appearance(false),
                                    )),
                            )
                            .when(self.hub.list_shows_triage(), |filters| {
                                filters.child(h_flex().gap(px(4.)).children(triage_tabs.into_iter().map(
                                |(tab, count, id)| {
                                    let is_active = active_tab == tab;
                                    let label = self.hub.chats_triage_tab_label(tab);
                                    div()
                                        .id(id)
                                        .px(px(8.))
                                        .py(px(4.))
                                        .rounded(px(5.))
                                        .cursor_pointer()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .when(is_active, |el| el.bg(accent_tint).text_color(accent))
                                        .when(!is_active, |el| {
                                            el.text_color(text_muted).hover(move |style| {
                                                style.bg(hover_bg).text_color(text_secondary)
                                            })
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.hub.set_chat_triage_tab(tab);
                                            cx.notify();
                                        }))
                                        .child(
                                            h_flex().items_center().gap(px(5.)).child(label).child(
                                                div()
                                                    .font_family(pane.timestamp_font_family)
                                                    .text_size(px(10.5))
                                                    .child(count.to_string()),
                                            ),
                                        )
                                },
                            )))
                            }),
                    )
                },
            )
            .child(
                v_flex()
                    .id("chat-conv-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .p(px(6.))
                    .gap(px(2.))
                    .child(self.render_session_starts("chat-session", cx))
                    .children(self.hub.shown_status_error().map(|err| {
                        div()
                            .px(px(8.))
                            .py(px(4.))
                            .text_xs()
                            .text_color(surface_rgba(error.color))
                            .child(self.hub.settings_shown_message(err))
                    }))
                    .when(self.hub.conversation_list_shows_people_search(), |pane| {
                        pane.child(self.render_compact_directory_search(
                            "chats-list",
                            meta,
                            &paints,
                            cx,
                        ))
                    })
                    .when(
                        !neuer_chat && list_empty,
                        |el| {
                            let empty_label = if filter_active {
                                self.hub.chats_empty_filtered_label()
                            } else {
                                self.hub.chats_empty_label()
                            };
                            el.child(
                                div()
                                    .px(px(10.))
                                    .py(px(14.))
                                    .text_size(px(12.))
                                    .text_color(text_muted)
                                    .child(empty_label),
                            )
                        },
                    )
                    .when(neuer_chat, |scroll| {
                        scroll.child(self.render_neuer_chat_hits(meta, &paints, cx))
                    })
                    .when(
                        !neuer_chat && !on_channels,
                        |scroll| {
                            scroll.child({
                                let rows = list_rows;
                                let view = cx.entity().clone();
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h(px(0.))
                                    .child(
                                        list(chat_list.clone(), move |idx, _window, _cx| {
                                            let Some(row) = rows.get(idx).cloned() else {
                                                return div().into_any_element();
                                            };
                                            let chat_id = row.conversation_id.clone();
                                            let chat_account = row.account_id.clone();
                                            let is_unread = row.unread_count > 0;
                                            let presence_color = row.presence.map(|status| {
                                                surface_rgba(surface::presence_status_color(status))
                                            });
                                            let avatar_px =
                                                surface::shell_geometry_px(pane.avatar_size_px);
                                            let badge_px = surface::shell_geometry_px(
                                                row.provider_micro_icon.size_px,
                                            );
                                            let presence_px = surface::shell_geometry_px(
                                                pane.presence_dot_size_px,
                                            );
                                            let avatar = div()
                                                .relative()
                                                .w(avatar_px)
                                                .h(avatar_px)
                                                .flex_none()
                                                .child(if let Some(image) = row.image.clone() {
                                                    img(image)
                                                        .w(avatar_px)
                                                        .h(avatar_px)
                                                        .rounded_full()
                                                        .into_any_element()
                                                } else {
                                                    div()
                                                        .w(avatar_px)
                                                        .h(avatar_px)
                                                        .rounded_full()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .bg(active_bg)
                                                        .border_1()
                                                        .border_color(border_default)
                                                        .text_size(px(12.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(text_primary)
                                                        .child(row.initials.clone())
                                                        .into_any_element()
                                                })
                                                .when_some(presence_color, |wrap, dot_color| {
                                                    wrap.child(
                                                        div()
                                                            .absolute()
                                                            .top(px(-1.))
                                                            .right(px(-1.))
                                                            .w(presence_px)
                                                            .h(presence_px)
                                                            .rounded_full()
                                                            .bg(dot_color)
                                                            .border(px(1.5))
                                                            .border_color(panel_bg),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .absolute()
                                                        .bottom(px(-2.))
                                                        .right(px(-2.))
                                                        .w(badge_px)
                                                        .h(badge_px)
                                                        .rounded(px(4.))
                                                        .bg(elevated_bg)
                                                        .border(px(1.5))
                                                        .border_color(panel_bg)
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .text_size(px(8.5))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(surface_rgba(
                                                            row.provider_micro_icon.accent,
                                                        ))
                                                        .child(row.provider_micro_icon.code),
                                                );

                                            div()
                                        .id(("chat-row", idx))
                                        .relative()
                                        .px(px(10.))
                                        .py(px(9.))
                                        .rounded(px(7.))
                                        .border_1()
                                        .when(row.selected, |el| {
                                            el.bg(selected_bg).border_color(border_subtle)
                                        })
                                        .when(!row.selected, |el| {
                                            el.border_color(gpui::transparent_black())
                                                .hover(move |style| style.bg(hover_bg))
                                        })
                                        .cursor_pointer()
                                        .on_click({
                                            let view = view.clone();
                                            move |_, _, cx| {
                                                view.update(cx, |this, cx| {
                                                    let _ = this.hub.open_account_conversation(
                                                        &chat_account,
                                                        &chat_id,
                                                    );
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .when(row.selected, |el| {
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .left(px(0.))
                                                    .top(px(10.))
                                                    .bottom(px(10.))
                                                    .w(surface::shell_geometry_px(
                                                        pane.selected_indicator_width_px,
                                                    ))
                                                    .rounded(px(2.))
                                                    .bg(accent),
                                            )
                                        })
                                        .child(
                                            h_flex()
                                                .items_start()
                                                .gap(px(10.))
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
                                                                .gap(px(6.))
                                                                .child(
                                                                    div()
                                                                        .flex_1()
                                                                        .min_w_0()
                                                                        .truncate()
                                                                        .text_size(px(13.))
                                                                        .font_weight(if is_unread {
                                                                            FontWeight::SEMIBOLD
                                                                        } else {
                                                                            FontWeight::MEDIUM
                                                                        })
                                                                        .text_color(text_primary)
                                                                        .child(row.title.clone()),
                                                                )
                                                                .when_some(row.presence_label, |top, label| {
                                                                    let color = row
                                                                        .presence
                                                                        .map(surface::presence_status_color)
                                                                        .map(surface_rgba)
                                                                        .unwrap_or(text_muted);
                                                                    top.child(
                                                                        div()
                                                                            .flex_none()
                                                                            .text_size(px(11.))
                                                                            .font_weight(
                                                                                FontWeight::MEDIUM,
                                                                            )
                                                                            .text_color(color)
                                                                            .child(label),
                                                                    )
                                                                })
                                                                .when_some(
                                                                    row.meeting_label.clone(),
                                                                    |top, mark| {
                                                                        top.child(
                                                                            div()
                                                                                .flex_none()
                                                                                .text_size(px(10.5))
                                                                                .text_color(
                                                                                    text_muted,
                                                                                )
                                                                                .child(mark),
                                                                        )
                                                                    },
                                                                )
                                                                .when(
                                                                    !row.time.is_empty(),
                                                                    |top| {
                                                                        top.child(
                                                        div()
                                                            .flex_none()
                                                            .font_family(pane.timestamp_font_family)
                                                            .text_size(px(10.5))
                                                            .text_color(text_muted)
                                                            .child(row.time.clone()),
                                                    )
                                                                    },
                                                                ),
                                                        )
                                                        .when_some(
                                                            row.direct_participant_email.clone(),
                                                            |col, email| {
                                                                col.child(
                                                                    div()
                                                                        .truncate()
                                                                        .text_size(px(11.))
                                                                        .text_color(text_muted)
                                                                        .child(email),
                                                                )
                                                            },
                                                        )
                                                        .child(
                                                            h_flex()
                                                                .items_center()
                                                                .justify_between()
                                                                .gap(px(8.))
                                                                .child(
                                                                    div()
                                                                        .flex_1()
                                                                        .min_w_0()
                                                                        .truncate()
                                                                        .text_size(px(12.))
                                                                        .text_color(if is_unread {
                                                                            text_primary
                                                                        } else {
                                                                            text_secondary
                                                                        })
                                                                        .child(row.preview.clone()),
                                                                )
                                                                .when(is_unread, |prow| {
                                                                    let dot_px =
                                                                        surface::shell_geometry_px(
                                                                            pane.unread_dot_size_px,
                                                                        );
                                                                    prow.child(
                                                                        div()
                                                                            .w(dot_px)
                                                                            .h(dot_px)
                                                                            .rounded_full()
                                                                            .flex_none()
                                                                            .bg(unread_dot_color),
                                                                    )
                                                                }),
                                                        ),
                                                ),
                                        )
                                        .into_any_element()
                                        })
                                        .size_full(),
                                    )
                                    .child(gpui_kit::base::Scrollbar::vertical(&chat_list))
                            })
                        },
                    )
                    .when(
                        on_channels && !neuer_chat,
                        |list| {
                            list.children(channel_rows.into_iter().enumerate().map(
                                |(idx, row)| {
                                    let channel_id = row.channel_id.clone();
                                    let unread = row.unread_count;
                                    div()
                                        .id(("channel-row", idx))
                                        .px(px(10.))
                                        .py(px(8.))
                                        .rounded(px(7.))
                                        .cursor_pointer()
                                        .when(row.selected, |el| el.bg(selected_bg))
                                        .when(!row.selected, |el| {
                                            el.hover(move |style| style.bg(hover_bg))
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let _ = this.hub.open_channel(&channel_id);
                                            cx.notify();
                                        }))
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(6.))
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .truncate()
                                                        .text_size(px(12.5))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(text_primary)
                                                        .child(row.title),
                                                )
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .text_size(px(10.5))
                                                        .text_color(text_muted)
                                                        .child(row.account_badge),
                                                )
                                                .when(unread > 0, |line| {
                                                    line.child(
                                                        div()
                                                            .flex_none()
                                                            .text_size(px(10.5))
                                                            .text_color(text_primary)
                                                            .child(unread.to_string()),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .truncate()
                                                .text_size(px(11.5))
                                                .text_color(text_secondary)
                                                .child(row.latest_line),
                                        )
                                },
                            ))
                        },
                    ),
            )
            .child(
                h_flex()
                    .id("chat-list-footer-hint")
                    .px(px(12.))
                    .py(px(7.))
                    .border_t_1()
                    .border_color(border_subtle)
                    .items_center()
                    .justify_between()
                    .text_size(px(11.))
                    .text_color(text_muted)
                    .child(self.hub.chats_navigation_hint_label())
                    .child(
                        h_flex()
                            .gap(px(4.))
                            .child(
                                div()
                                    .px(px(5.))
                                    .py(px(1.))
                                    .rounded(px(4.))
                                    .bg(elevated_bg)
                                    .border_1()
                                    .border_color(border_default)
                                    .font_family(pane.timestamp_font_family)
                                    .text_size(px(10.5))
                                    .text_color(text_muted)
                                    .child(nav_key_j),
                            )
                            .child(
                                div()
                                    .px(px(5.))
                                    .py(px(1.))
                                    .rounded(px(4.))
                                    .bg(elevated_bg)
                                    .border_1()
                                    .border_color(border_default)
                                    .font_family(pane.timestamp_font_family)
                                    .text_size(px(10.5))
                                    .text_color(text_muted)
                                    .child(nav_key_k),
                            ),
                    ),
            );

        let stage_pane = v_flex()
            .id("chat-stage-pane")
            .flex_1()
            .min_w_0()
            .h_full()
            .min_h_0()
            .bg(surface_rgba(pro_stream.canvas_bg))
            .children(sheet)
            .child(if let Some(thread) = thread {
                let title = conversations
                    .iter()
                    .copied()
                    .find(|chat| chat.id == thread.conversation_id)
                    .map(|chat| chat.title.clone())
                    .or_else(|| {
                        channels
                            .iter()
                            .copied()
                            .find(|ch| ch.id == thread.conversation_id)
                            .map(|ch| ch.title.clone())
                    })
                    .unwrap_or_else(|| self.hub.chats_untitled_label().into());
                let conversation_id = thread.conversation_id.clone();
                let header_call_actions = self.hub.conversation_header_call_actions(&conversation_id);
                let peer = self.hub.open_chat_peer();
                let peer_line = peer.as_ref().and_then(|peer| {
                    let status = peer.presence.map(|status| self.hub.presence_label(status));
                    match (peer.email.as_deref(), status) {
                        (Some(email), Some(status)) => Some(format!("{email} · {status}")),
                        (Some(email), None) => Some(email.to_string()),
                        (None, Some(status)) => Some(status.to_string()),
                        (None, None) => None,
                    }
                });
                let show_babelfish = crate::babelfish::babelfish_actions_visible(self.hub.config());
                let stream_messages = self.hub.open_pro_stream_messages();
                let open_blocks = self.hub.open_code_blocks();
                let composer_identity = self.hub.open_composer_identity();
                let inline_draft = self.hub.open_conversation_inline_draft();
                let code_fallback_lang = self.hub.chats_code_block_label();
                let code_copy_label = self.hub.code_block_copy_label();
                let code_copied_label = self.hub.code_block_copied_label();
                let copied_block_id = self.copied_code_block_id.clone();
                let draft_badge_label = self.hub.chats_inline_draft_badge();
                let draft_apply_label = self.hub.chats_inline_draft_apply_label();
                let draft_dismiss_label = self.hub.chats_inline_draft_dismiss_label();
                let composer_markdown_hint = self.hub.chats_composer_markdown_hint();
                let send_label = self.hub.chats_send_label();

                let inspector_open = self.hub.context_inspector_open();
                let stage_header = h_flex()
                    .h(px(52.))
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .px(px(20.))
                    .gap(px(12.))
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(border_subtle)
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .justify_center()
                            .gap(px(1.))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(text_primary)
                                    .child(title),
                            )
                            .when_some(peer_line, |col, line| {
                                col.child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(11.))
                                        .text_color(text_muted)
                                        .child(line),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .when_some(header_call_actions, |el, actions| {
                                let audio_id = conversation_id.clone();
                                let video_id = conversation_id.clone();
                                el.when(actions.can_dial || actions.wave2_unavailable, |el| {
                                    el.child(Self::shell_action(
                                        "chat-header-call-audio",
                                        actions.audio_label,
                                        surface::ShellAction::PlaceCall,
                                        &paints,
                                        move |this, _, cx| {
                                            let _ = this.hub.place_call_with_media(
                                                &audio_id,
                                                xbabel_core::CallStartMedia::Audio,
                                            );
                                            cx.notify();
                                        },
                                        cx,
                                    ))
                                    .child(Self::shell_action(
                                        "chat-header-call-video",
                                        actions.video_label,
                                        surface::ShellAction::PlaceCall,
                                        &paints,
                                        move |this, _, cx| {
                                            let _ = this.hub.place_call_with_media(
                                                &video_id,
                                                xbabel_core::CallStartMedia::Video,
                                            );
                                            cx.notify();
                                        },
                                        cx,
                                    ))
                                })
                            })
                            .when(show_babelfish, |el| {
                                el.child(
                                    h_flex()
                                        .id("babelfish-actions")
                                        .gap_2()
                                        .child(Self::shell_action(
                                            "chat-babelfish-summary",
                                            self.hub.chats_summarize_label(),
                                            surface::ShellAction::Summarize,
                                            &paints,
                                            |this, _, cx| {
                                                match crate::babelfish::babelfish_ui_outcome(
                                                    this.hub.summarize_open_thread(),
                                                ) {
                                                    crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                        this.stage_status = None;
                                                        this.hub.select_draft(Some(&draft_id));
                                                        this.hub.set_section(HubSection::Drafts);
                                                    }
                                                    crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                        this.stage_status = Some(this.hub.settings_shown_message(&message));
                                                    }
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                        .child(Self::shell_action(
                                            "chat-babelfish-translate",
                                            self.hub.chats_translate_label(),
                                            surface::ShellAction::Translate,
                                            &paints,
                                            |this, _, cx| {
                                                match crate::babelfish::babelfish_ui_outcome(
                                                    this.hub.translate_open_thread(None),
                                                ) {
                                                    crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                        this.stage_status = None;
                                                        this.hub.select_draft(Some(&draft_id));
                                                        this.hub.set_section(HubSection::Drafts);
                                                    }
                                                    crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                        this.stage_status = Some(this.hub.settings_shown_message(&message));
                                                    }
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        )),
                                )
                            })
                            .child(Self::shell_action(
                                "chat-mails",
                                self.hub.chats_mails_label(),
                                surface::ShellAction::OpenPerson,
                                &paints,
                                |this, _, cx| {
                                    this.hub.open_person_sheet_for_open_conversation(
                                        Utc::now().timestamp(),
                                    );
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(Self::shell_action(
                                "chat-back",
                                self.hub.chats_back_label(),
                                surface::ShellAction::Back,
                                &paints,
                                |this, _, cx| {
                                    this.hub.close_thread();
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(
                                div()
                                    .id("chat-toggle-inspector")
                                    .size(px(30.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .when(inspector_open, |el| {
                                        el.bg(active_bg).text_color(text_primary)
                                    })
                                    .when(!inspector_open, |el| {
                                        el.text_color(text_secondary).hover(move |style| {
                                            style.bg(hover_bg).text_color(text_primary)
                                        })
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.hub.toggle_context_inspector();
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(surface::LucideIcon::PanelRight.asset_path())
                                            .size(px(16.))
                                            .text_color(if inspector_open {
                                                text_primary
                                            } else {
                                                text_secondary
                                            }),
                                    ),
                            ),
                    );

                let typing = self
                    .hub
                    .open_typing_hints(&conversation_id)
                    .unwrap_or_default();
                let receipts = self
                    .hub
                    .open_read_receipts(&conversation_id)
                    .unwrap_or_default();
                let scheduled_n = self.hub.scheduled_messages().len();
                let meta_bits = [
                    (!typing.is_empty()).then(|| format!("{} tippt…", typing[0].display_name)),
                    (!receipts.is_empty()).then(|| format!("{} gelesen", receipts.len())),
                    (scheduled_n > 0).then(|| format!("{scheduled_n} geplant")),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");

                let mut block_at = 0usize;
                let mut stream_rows = Vec::new();
                if !meta_bits.is_empty() {
                    stream_rows.push(
                        div()
                            .px(px(12.))
                            .py(px(4.))
                            .child(Self::shell_text(meta, meta_bits))
                            .into_any_element(),
                    );
                }
                for (line, item) in thread.lines.iter().zip(stream_messages) {
                    let body_text = if line.deleted {
                        format!("(gelöscht) {}", line.body)
                    } else if line.edited {
                        format!("{} (bearbeitet)", line.body)
                    } else {
                        line.body.clone()
                    };
                    let side = if item.from_self {
                        surface::MessageSide::Own
                    } else {
                        surface::MessageSide::Other
                    };
                    let row_paint = surface::pro_stream_message(side);
                    let gutter = div()
                        .w(px(f32::from(pro_stream.gutter_width_px)))
                        .flex_shrink_0()
                        .flex()
                        .justify_center()
                        .pt(px(2.))
                        .when(!item.grouped, |el| {
                            el.child(
                                div()
                                    .size(px(f32::from(pro_stream.avatar_size_px)))
                                    .rounded_full()
                                    .bg(if item.from_self {
                                        accent_tint
                                    } else {
                                        elevated_bg
                                    })
                                    .border_1()
                                    .border_color(if item.from_self {
                                        surface_rgba(surface::ObsidianAccent::Border.color())
                                    } else {
                                        border_default
                                    })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(surface_rgba(row_paint.author_color))
                                    .child(item.initials.clone()),
                            )
                        });
                    let mut body_col = v_flex().flex_1().min_w_0().gap(px(4.));
                    if !item.grouped {
                        body_col = body_col.child(
                            h_flex().items_baseline().gap(px(8.)).child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(surface_rgba(row_paint.author_color))
                                    .child(item.author_label.clone()),
                            ),
                        );
                    }
                    if !body_text.is_empty() {
                        body_col = body_col.child(
                            div()
                                .text_size(px(13.5))
                                .text_color(surface_rgba(row_paint.body_color))
                                .child(body_text),
                        );
                    }
                    let mut reactions: Vec<(String, usize)> = Vec::new();
                    for part in &line.parts {
                        match part {
                            xbabel_core::MessagePart::CodeBlock { .. } => {
                                let shown = open_blocks.get(block_at);
                                block_at += 1;
                                let source = shown
                                    .map(|block| block.copy_source.as_str())
                                    .unwrap_or("");
                                let language = shown.and_then(|block| block.language.as_deref());
                                let clipboard_text = shown
                                    .map(|block| {
                                        self.hub.code_block_clipboard_text(block).to_string()
                                    })
                                    .unwrap_or_default();
                                let copy_key =
                                    format!("code-block-copy-{conversation_id}-{block_at}");
                                let is_copied =
                                    copied_block_id.as_deref() == Some(copy_key.as_str());
                                body_col = body_col.child(code_block_card_el(
                                    CodeBlockCardProps {
                                        source,
                                        language,
                                        fallback_language: code_fallback_lang,
                                        copy_label: code_copy_label,
                                        copied_label: code_copied_label,
                                        copied: is_copied,
                                        copy_key,
                                        clipboard_text,
                                    },
                                    cx,
                                ));
                            }
                            xbabel_core::MessagePart::Image { url, alt } => {
                                match self.chat_media.get(url) {
                                    Some(ChatMediaItem::Ready(image)) => {
                                        body_col = body_col.child(
                                            div()
                                                .pt(px(2.))
                                                .child(
                                                    img(ImageSource::Image(image.clone()))
                                                        .max_w(px(360.))
                                                        .max_h(px(260.))
                                                        .object_fit(ObjectFit::Contain)
                                                        .rounded(px(8.)),
                                                ),
                                        );
                                    }
                                    Some(ChatMediaItem::Failed) => {
                                        let fallback = if alt.is_empty() {
                                            format!("🖼 {}", url)
                                        } else {
                                            format!("🖼 {alt}")
                                        };
                                        body_col = body_col.child(Self::shell_text(meta, fallback));
                                    }
                                    None => {
                                        let loading = if alt.is_empty() {
                                            "🖼 …".to_string()
                                        } else {
                                            format!("🖼 {alt} …")
                                        };
                                        body_col = body_col.child(
                                            div()
                                                .px(px(10.))
                                                .py(px(6.))
                                                .rounded(px(8.))
                                                .bg(elevated_bg)
                                                .border_1()
                                                .border_color(border_default)
                                                .child(Self::shell_text(meta, loading)),
                                        );
                                    }
                                }
                            }
                            xbabel_core::MessagePart::Gif { url, title } => {
                                match self.chat_media.get(url) {
                                    Some(ChatMediaItem::Ready(image)) => {
                                        body_col = body_col.child(
                                            div()
                                                .pt(px(2.))
                                                .child(
                                                    img(ImageSource::Image(image.clone()))
                                                        .max_w(px(320.))
                                                        .max_h(px(240.))
                                                        .object_fit(ObjectFit::Contain)
                                                        .rounded(px(8.)),
                                                ),
                                        );
                                    }
                                    Some(ChatMediaItem::Failed) | None => {
                                        let label = if title.is_empty() {
                                            "GIF …".to_string()
                                        } else {
                                            format!("GIF · {title}")
                                        };
                                        body_col = body_col.child(
                                            div()
                                                .px(px(10.))
                                                .py(px(6.))
                                                .rounded(px(8.))
                                                .bg(elevated_bg)
                                                .border_1()
                                                .border_color(border_default)
                                                .child(Self::shell_text(meta, label)),
                                        );
                                    }
                                }
                            }
                            xbabel_core::MessagePart::File { name, url } => {
                                if is_image_filename(name)
                                    && let Some(ChatMediaItem::Ready(image)) =
                                        self.chat_media.get(url)
                                {
                                    body_col = body_col.child(
                                        div().pt(px(2.)).child(
                                            img(ImageSource::Image(image.clone()))
                                                .max_w(px(360.))
                                                .max_h(px(260.))
                                                .object_fit(ObjectFit::Contain)
                                                .rounded(px(8.)),
                                        ),
                                    );
                                }
                                let chip_label = format!("📎 {name}");
                                body_col = body_col.child(
                                    h_flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .px(px(8.))
                                        .py(px(4.))
                                        .rounded(px(6.))
                                        .bg(elevated_bg)
                                        .border_1()
                                        .border_color(border_default)
                                        .child(Self::shell_text(meta, chip_label)),
                                );
                            }
                            xbabel_core::MessagePart::AdaptiveCard {
                                card_id,
                                content_json,
                            } => {
                                let lines = summarize_adaptive_card(content_json);
                                let mut card_box = v_flex()
                                    .gap(px(4.))
                                    .px(px(12.))
                                    .py(px(8.))
                                    .max_w(px(520.))
                                    .rounded(px(8.))
                                    .bg(elevated_bg)
                                    .border_1()
                                    .border_color(border_default);
                                if lines.is_empty() {
                                    card_box = card_box.child(Self::shell_text(
                                        meta,
                                        format!("Card · {card_id}"),
                                    ));
                                } else {
                                    for (idx, text) in lines.into_iter().enumerate() {
                                        card_box = card_box.child(
                                            div()
                                                .text_size(px(if idx == 0 { 13. } else { 12.5 }))
                                                .font_weight(if idx == 0 {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(if idx == 0 {
                                                    text_primary
                                                } else {
                                                    text_secondary
                                                })
                                                .child(text),
                                        );
                                    }
                                }
                                body_col = body_col.child(card_box);
                            }
                            xbabel_core::MessagePart::Reaction { key, .. } => {
                                let emoji = format_reaction_emoji(key);
                                if let Some((_, count)) =
                                    reactions.iter_mut().find(|(existing, _)| *existing == emoji)
                                {
                                    *count += 1;
                                } else {
                                    reactions.push((emoji, 1));
                                }
                            }
                        }
                    }
                    if !reactions.is_empty() {
                        let mut strip = h_flex().flex_wrap().gap(px(6.)).pt(px(2.));
                        for (emoji, count) in reactions {
                            let pill = if count > 1 {
                                format!("{emoji} {count}")
                            } else {
                                emoji
                            };
                            strip = strip.child(
                                div()
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded_full()
                                    .bg(elevated_bg)
                                    .border_1()
                                    .border_color(border_default)
                                    .text_size(px(12.))
                                    .text_color(text_primary)
                                    .child(pill),
                            );
                        }
                        body_col = body_col.child(strip);
                    }
                    let mut row = h_flex()
                        .w_full()
                        .items_start()
                        .gap(px(12.))
                        .px(px(12.))
                        .rounded(px(7.))
                        .border_l(px(f32::from(row_paint.accent_bar_width_px)))
                        .border_color(
                            row_paint
                                .accent_bar_color
                                .map(surface_rgba)
                                .unwrap_or_else(|| gpui::rgba(0x0000_0000)),
                        )
                        .when_some(row_paint.background, |el, bg| el.bg(surface_rgba(bg)));
                    if item.grouped {
                        row = row
                            .pt(px(f32::from(pro_stream.grouped_pad_top_px)))
                            .pb(px(f32::from(pro_stream.grouped_pad_bottom_px)));
                    } else {
                        row = row.py(px(7.));
                    }
                    stream_rows.push(row.child(gutter).child(body_col).into_any_element());
                }

                let stream_scroll = div()
                    .id("chat-pro-stream-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .px(px(24.))
                    .pt(px(18.))
                    .pb(px(12.))
                    .child(
                        h_flex().w_full().justify_center().child(
                            v_flex()
                                .w_full()
                                .max_w(surface::shell_geometry_px(pro_stream.max_measure_px))
                                .min_w_0()
                                .gap(px(f32::from(pro_stream.row_gap_px)))
                                .children(stream_rows),
                        ),
                    );

                let inline_draft_banner = inline_draft.map(|draft| {
                    let apply_id = draft.draft_id.clone();
                    let dismiss_id = draft.draft_id.clone();
                    h_flex()
                        .id("chat-inline-draft-banner")
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(surface_rgba(composer_paint.draft_banner_bg))
                        .border_1()
                        .border_color(surface_rgba(composer_paint.draft_banner_border))
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .px(px(6.))
                                        .py(px(2.))
                                        .rounded(px(4.))
                                        .bg(surface_rgba(composer_paint.draft_badge_bg))
                                        .text_size(px(10.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(surface_rgba(composer_paint.draft_badge_text))
                                        .child(draft_badge_label),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(text_secondary)
                                        .child(draft.body),
                                ),
                        )
                        .child(
                            h_flex()
                                .flex_shrink_0()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .id("chat-inline-draft-apply")
                                        .h(px(24.))
                                        .px(px(8.))
                                        .rounded(px(5.))
                                        .bg(active_bg)
                                        .border_1()
                                        .border_color(border_default)
                                        .flex()
                                        .items_center()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_primary)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let Ok(body) =
                                                this.hub.apply_inline_conversation_draft(&apply_id)
                                            {
                                                let _ = this.hub.take_composer_prefill();
                                                this.chat_draft.update(cx, |input, cx| {
                                                    input.set_value(body, window, cx);
                                                });
                                            }
                                            cx.notify();
                                        }))
                                        .child(draft_apply_label),
                                )
                                .child(
                                    div()
                                        .id("chat-inline-draft-dismiss")
                                        .h(px(24.))
                                        .px(px(8.))
                                        .rounded(px(5.))
                                        .flex()
                                        .items_center()
                                        .text_size(px(11.5))
                                        .text_color(text_muted)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let _ = this
                                                .hub
                                                .dismiss_inline_conversation_draft(&dismiss_id);
                                            cx.notify();
                                        }))
                                        .child(draft_dismiss_label),
                                ),
                        )
                });

                let composer_box = v_flex()
                    .w_full()
                    .rounded(px(9.))
                    .bg(surface_rgba(composer_paint.background))
                    .border_1()
                    .border_color(surface_rgba(composer_paint.border))
                    .overflow_hidden()
                    .when_some(composer_identity, |box_el, identity| {
                        box_el.child(
                            h_flex()
                                .id("chat-composer-identity")
                                .w_full()
                                .px(px(12.))
                                .py(px(6.))
                                .items_center()
                                .justify_between()
                                .border_b_1()
                                .border_color(surface_rgba(composer_paint.identity_divider))
                                .child(
                                    h_flex()
                                        .gap(px(4.))
                                        .text_size(px(11.5))
                                        .child(
                                            div()
                                                .text_color(surface_rgba(
                                                    composer_paint.identity_text,
                                                ))
                                                .child(identity.prefix),
                                        )
                                        .child(
                                            div()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(surface_rgba(
                                                    composer_paint.identity_account_text,
                                                ))
                                                .child(identity.account_provider),
                                        ),
                                )
                                .child(
                                    div()
                                        .font_family(pro_stream.timestamp_font_family)
                                        .text_size(px(10.5))
                                        .text_color(surface_rgba(composer_paint.identity_text))
                                        .child(composer_markdown_hint),
                                ),
                        )
                    })
                    .child(
                        div()
                            .w_full()
                            .px(px(12.))
                            .pt(px(8.))
                            .pb(px(4.))
                            .child(Textarea::new(&self.chat_draft).appearance(false)),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .px(px(10.))
                            .pt(px(4.))
                            .pb(px(8.))
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .child(
                                        div()
                                            .id("chat-insert-code")
                                            .size(px(28.))
                                            .rounded(px(6.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_color(text_secondary)
                                            .hover(move |s| {
                                                s.bg(hover_bg).text_color(text_primary)
                                            })
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.chat_draft.update(cx, |input, cx| {
                                                    let cur = input.value().to_string();
                                                    let (next, cursor_line) =
                                                        insert_code_fence(&cur);
                                                    input.set_value(next, window, cx);
                                                    input.set_cursor_position(
                                                        Position::new(cursor_line, 0),
                                                        window,
                                                        cx,
                                                    );
                                                });
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path(surface::LucideIcon::Code.asset_path())
                                                    .size(px(15.))
                                                    .text_color(text_secondary),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("chat-open-drafts")
                                            .size(px(28.))
                                            .rounded(px(6.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_color(text_secondary)
                                            .hover(move |s| {
                                                s.bg(hover_bg).text_color(text_primary)
                                            })
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.hub.set_section(HubSection::Drafts);
                                                cx.notify();
                                            }))
                                            .child(
                                                svg()
                                                    .path(
                                                        surface::LucideIcon::Sparkles.asset_path(),
                                                    )
                                                    .size(px(15.))
                                                    .text_color(text_secondary),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("chat-send")
                                    .h(px(28.))
                                    .px(px(12.))
                                    .rounded(px(6.))
                                    .bg(surface_rgba(composer_paint.send_fill))
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(surface_rgba(composer_paint.send_text))
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .on_click(cx.listener({
                                        let conversation_id = conversation_id.clone();
                                        move |this, _, window, cx| {
                                            let Some(text) = composer_text_on_enter(
                                                false,
                                                &this.chat_draft.read(cx).value(),
                                            ) else {
                                                return;
                                            };
                                            let sent = this
                                                .hub
                                                .send_conversation_text(&conversation_id, &text)
                                                .or_else(|_| {
                                                    this.hub
                                                        .send_channel_text(&conversation_id, &text)
                                                });
                                            if sent.is_ok() {
                                                this.chat_draft.update(cx, |input, cx| {
                                                    input.set_value("", window, cx);
                                                });
                                            }
                                            let _ =
                                                this.hub.set_open_typing(&conversation_id, false);
                                            cx.notify();
                                        }
                                    }))
                                    .child(send_label),
                            ),
                    );

                let composer_wrap = div()
                    .w_full()
                    .flex_shrink_0()
                    .px(px(24.))
                    .pt(px(8.))
                    .pb(px(16.))
                    .child(
                        h_flex().w_full().justify_center().child(
                            v_flex()
                                .w_full()
                                .max_w(surface::shell_geometry_px(pro_stream.max_measure_px))
                                .min_w_0()
                                .gap(px(8.))
                                .children(inline_draft_banner)
                                .child(composer_box),
                        ),
                    );

                v_flex()
                    .flex_1()
                    .w_full()
                    .h_full()
                    .min_h_0()
                    .min_w_0()
                    .child(stage_header)
                    .child(stream_scroll)
                    .child(composer_wrap)
                    .into_any_element()
            } else {
                v_flex()
                    .flex_1()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(text_muted)
                            .child(self.hub.chats_select_conversation_hint()),
                    )
                    .into_any_element()
            });

        let inspector_pane = self.render_chat_context_inspector(cx);

        h_flex()
            .flex_1()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .items_stretch()
            .child(left_pane)
            .child(stage_pane)
            .children(inspector_pane)
    }

    fn render_chat_context_inspector(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.hub.context_inspector_open() {
            return None;
        }
        let now = Utc::now().timestamp();
        let inspector = self.hub.open_context_inspector(now)?;
        let style = surface::context_inspector_surface();
        let panel_bg = surface_rgba(style.panel_bg);
        let card_bg = surface_rgba(style.card_bg);
        let card_hover_bg = surface_rgba(style.card_hover_bg);
        let border_left = surface_rgba(style.border_left);
        let card_border = surface_rgba(style.card_border);
        let card_hover_border = surface_rgba(style.card_hover_border);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let presence_color = inspector
            .presence
            .map(|status| surface_rgba(surface::presence_status_color(status)));

        let heading = self.hub.chats_inspector_heading();
        let call_label = self.hub.chats_inspector_call_label();
        let calendar_label = self.hub.chats_inspector_calendar_label();
        let mail_label = self.hub.chats_inspector_mail_label();
        let events_heading = self.hub.chats_inspector_events_heading();
        let no_events_label = self.hub.chats_inspector_no_events_label();
        let mails_heading = self.hub.chats_inspector_mails_heading();
        let no_mails_label = self.hub.chats_inspector_no_mails_label();
        let events_count = inspector.shared_events.len().to_string();
        let mails_count = inspector.linked_mails.len().to_string();

        let avatar = div()
            .relative()
            .size(surface::shell_geometry_px(style.avatar_size_px))
            .flex_none()
            .rounded_full()
            .bg(card_bg)
            .border_1()
            .border_color(card_hover_border)
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(text_primary)
            .child(inspector.initials.clone())
            .when_some(presence_color, |avatar, color| {
                avatar.child(
                    div()
                        .absolute()
                        .right(px(-1.))
                        .bottom(px(-1.))
                        .size(px(10.))
                        .rounded_full()
                        .bg(color)
                        .border_2()
                        .border_color(panel_bg),
                )
            });

        let quick_action_btn = |id: &'static str,
                                icon: surface::LucideIcon,
                                label: &'static str,
                                action: crate::controller::InspectorQuickAction,
                                enabled: bool,
                                cx: &mut Context<Self>| {
            let fg = if enabled { text_secondary } else { text_muted };
            v_flex()
                .id(id)
                .flex_1()
                .min_w_0()
                .py(px(7.))
                .px(px(6.))
                .rounded(px(6.))
                .bg(card_bg)
                .border_1()
                .border_color(card_border)
                .items_center()
                .gap(px(4.))
                .when(!enabled, |el| el.opacity(0.45))
                .when(enabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| s.bg(card_hover_bg).border_color(card_hover_border))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Err(err) = this
                                .hub
                                .trigger_context_inspector_action(action, Utc::now().timestamp())
                            {
                                this.stage_status =
                                    Some(this.hub.settings_shown_message(&err.to_string()));
                            } else {
                                this.stage_status = None;
                            }
                            cx.notify();
                        }))
                })
                .child(svg().path(icon.asset_path()).size(px(14.)).text_color(fg))
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg)
                        .truncate()
                        .child(label),
                )
        };

        let person_card = v_flex()
            .id("chat-inspector-person-card")
            .gap(px(12.))
            .pb(px(14.))
            .border_b_1()
            .border_color(border_left)
            .child(
                h_flex().items_center().gap(px(11.)).child(avatar).child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(text_primary)
                                .truncate()
                                .child(inspector.display_name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(text_secondary)
                                .truncate()
                                .child(inspector.subtitle.clone()),
                        )
                        .when_some(inspector.email.clone(), |col, email| {
                            col.child(
                                div()
                                    .mt(px(2.))
                                    .font_family(style.mono_font_family)
                                    .text_size(px(11.))
                                    .text_color(text_muted)
                                    .truncate()
                                    .child(email),
                            )
                        }),
                ),
            )
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.5))
                    .text_color(text_muted)
                    .child(inspector.presence_label)
                    .child(
                        div()
                            .font_family(style.mono_font_family)
                            .child(inspector.local_time_label.clone()),
                    ),
            )
            .child(
                h_flex()
                    .gap(px(6.))
                    .when(inspector.can_call, |actions| {
                        actions.child(quick_action_btn(
                            "chat-inspector-action-call",
                            surface::LucideIcon::Phone,
                            call_label,
                            crate::controller::InspectorQuickAction::Call,
                            true,
                            cx,
                        ))
                    })
                    .child(quick_action_btn(
                        "chat-inspector-action-calendar",
                        surface::LucideIcon::Calendar,
                        calendar_label,
                        crate::controller::InspectorQuickAction::Calendar,
                        true,
                        cx,
                    ))
                    .child(quick_action_btn(
                        "chat-inspector-action-mail",
                        surface::LucideIcon::FileText,
                        mail_label,
                        crate::controller::InspectorQuickAction::Mail,
                        true,
                        cx,
                    )),
            );

        let mut events_section = v_flex().id("chat-inspector-events").gap(px(8.)).child(
            h_flex()
                .items_center()
                .justify_between()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_muted)
                .child(events_heading)
                .child(
                    div()
                        .font_family(style.mono_font_family)
                        .child(events_count),
                ),
        );
        if inspector.shared_events.is_empty() {
            events_section = events_section.child(
                div()
                    .text_size(px(12.))
                    .text_color(text_muted)
                    .child(no_events_label),
            );
        } else {
            for (idx, ev) in inspector.shared_events.iter().enumerate() {
                let event_id = ev.event_id.clone();
                let bar_color = if ev.source_color_hex.is_empty() {
                    surface_rgba(style.default_event_bar_color)
                } else {
                    surface_rgba(surface::calendar_source_color(parse_hex_color(
                        &ev.source_color_hex,
                    )))
                };
                events_section = events_section.child(
                    h_flex()
                        .id(("chat-inspector-event", idx))
                        .items_stretch()
                        .rounded(px(7.))
                        .overflow_hidden()
                        .bg(card_bg)
                        .border_1()
                        .border_color(card_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(card_hover_bg).border_color(card_hover_border))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.hub.set_section(HubSection::Calendar);
                            this.hub.select_event(&event_id);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .w(surface::shell_geometry_px(style.event_bar_width_px))
                                .flex_none()
                                .bg(bar_color),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .px(px(10.))
                                .py(px(9.))
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text_primary)
                                        .truncate()
                                        .child(ev.title.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(style.mono_font_family)
                                        .text_size(px(11.))
                                        .text_color(text_muted)
                                        .child(ev.time_label.clone()),
                                ),
                        ),
                );
            }
        }

        let mut mails_section = v_flex().id("chat-inspector-mails").gap(px(8.)).child(
            h_flex()
                .items_center()
                .justify_between()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_muted)
                .child(mails_heading)
                .child(div().font_family(style.mono_font_family).child(mails_count)),
        );
        if inspector.linked_mails.is_empty() {
            mails_section = mails_section.child(
                div()
                    .text_size(px(12.))
                    .text_color(text_muted)
                    .child(no_mails_label),
            );
        } else {
            for (idx, mail) in inspector.linked_mails.iter().enumerate() {
                let message_id = mail.message_id.clone();
                mails_section = mails_section.child(
                    v_flex()
                        .id(("chat-inspector-mail", idx))
                        .px(px(10.))
                        .py(px(9.))
                        .rounded(px(7.))
                        .bg(card_bg)
                        .border_1()
                        .border_color(card_border)
                        .gap(px(3.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(card_hover_bg).border_color(card_hover_border))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let _ = this.hub.trigger_context_inspector_action(
                                crate::controller::InspectorQuickAction::Mail,
                                Utc::now().timestamp(),
                            );
                            let _ =
                                this.hub
                                    .open_mail_message_in_sheet(&message_id, None, Vec::new());
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(text_primary)
                                .truncate()
                                .child(mail.subject.clone()),
                        )
                        .when(!mail.snippet.is_empty(), |card| {
                            card.child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(text_secondary)
                                    .truncate()
                                    .child(mail.snippet.clone()),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(text_muted)
                                .child(mail.date_label.clone()),
                        ),
                );
            }
        }

        Some(
            v_flex()
                .id("chat-context-inspector")
                .w(surface::shell_geometry_px(style.width_px))
                .flex_none()
                .h_full()
                .min_h_0()
                .bg(panel_bg)
                .border_l_1()
                .border_color(border_left)
                .child(
                    h_flex()
                        .h(surface::shell_geometry_px(style.header_height_px))
                        .flex_none()
                        .px(px(14.))
                        .items_center()
                        .justify_between()
                        .border_b_1()
                        .border_color(border_left)
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(text_primary)
                                .child(heading),
                        )
                        .child(
                            div()
                                .id("chat-inspector-close")
                                .size(px(26.))
                                .rounded(px(6.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover_bg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.hub.toggle_context_inspector();
                                    cx.notify();
                                }))
                                .child(
                                    svg()
                                        .path(surface::LucideIcon::Close.asset_path())
                                        .size(px(14.))
                                        .text_color(text_secondary),
                                ),
                        ),
                )
                .child(
                    v_flex()
                        .id("chat-inspector-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .px(px(14.))
                        .py(px(16.))
                        .gap(px(18.))
                        .child(person_card)
                        .child(events_section)
                        .child(mails_section),
                )
                .into_any_element(),
        )
    }

    pub(crate) fn render_call_banner(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let banner = self.hub.call_banner().cloned();
        let incoming = self.hub.incoming_call_banner();
        let compact_bar = self.hub.compact_active_call_bar();
        let actions = self.hub.call_actions();
        if let Some(banner) = banner {
            let account_id = banner.account_id.clone();
            let answer_audio_id = account_id.clone();
            let answer_video_id = account_id.clone();
            let reject_id = account_id.clone();
            let mute_id = account_id.clone();
            let hangup_id = account_id.clone();
            let name = self.hub.account_display_name(&account_id);
            let title = incoming
                .as_ref()
                .map(|offer| offer.title.clone())
                .unwrap_or_else(|| self.hub.call_banner_label(banner.state, &name));
            let accept_audio_label = incoming
                .as_ref()
                .map(|offer| offer.accept_audio_label)
                .unwrap_or_else(|| self.hub.calls_accept_audio_label());
            let accept_video_label = incoming
                .as_ref()
                .map(|offer| offer.accept_video_label)
                .unwrap_or_else(|| self.hub.calls_accept_video_label());
            let reject_label = self.hub.calls_reject_label();
            let mute_label = self.hub.call_mute_toggle_label();
            let hangup_label = self.hub.calls_hangup_label();
            let call_health = self.hub.call_health_indicator();
            let warning = surface::status(surface::StatusRole::Warning);
            let warn_banner = surface::status_banner_paint(surface::StatusRole::Warning);
            let paints = self.chats_and_calls_paints();
            let body = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Body);
            let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
            h_flex()
                .p_3()
                .rounded_md()
                .bg(surface_rgba(warn_banner.background))
                .border_1()
                .border_color(surface_rgba(warn_banner.border))
                .when_some(warning.button_background, |row, background| {
                    row.bg(surface_rgba(background))
                })
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(Self::shell_text(body, title))
                        .when_some(incoming.as_ref(), |row, offer| {
                            row.child(Self::shell_text(
                                meta,
                                format!("[{}]", offer.media_indicator_label),
                            ))
                        })
                        .when_some(call_health, |row, health| {
                            let color = ui_call_cockpit::call_health_status_role(health.level)
                                .map(|role| surface_rgba(surface::status(role).color));
                            row.child(
                                div()
                                    .id("call-banner-health-badge")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
                                    .border_1()
                                    .border_color(color.unwrap_or_else(|| {
                                        surface_rgba(surface::ObsidianBorder::Default.color())
                                    }))
                                    .text_xs()
                                    .text_color(color.unwrap_or_else(|| {
                                        surface_rgba(surface::ObsidianText::Primary.color())
                                    }))
                                    .child(health.summary),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .when_some(compact_bar.as_ref(), |row, bar| {
                            row.child(Self::shell_action(
                                "call-back-to-call",
                                bar.back_to_call_label,
                                surface::ShellAction::Back,
                                &paints,
                                |this, _, cx| {
                                    this.hub.return_to_active_call();
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.answer, |row| {
                            row.child(Self::shell_action(
                                "call-answer-audio",
                                accept_audio_label,
                                surface::ShellAction::Answer,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.answer_call_with_media(
                                        &answer_audio_id,
                                        xbabel_core::CallStartMedia::Audio,
                                    );
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(Self::shell_action(
                                "call-answer-video",
                                accept_video_label,
                                surface::ShellAction::PlaceCall,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.answer_call_with_media(
                                        &answer_video_id,
                                        xbabel_core::CallStartMedia::Video,
                                    );
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.reject, |row| {
                            row.child(Self::shell_action(
                                "call-reject",
                                reject_label,
                                surface::ShellAction::Reject,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.reject_call(&reject_id);
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.mute, |row| {
                            row.child(Self::shell_action(
                                "call-mute",
                                mute_label,
                                surface::ShellAction::Mute,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.toggle_mute(&mute_id);
                                    cx.notify();
                                },
                                cx,
                            ))
                        })
                        .when(actions.hangup, |row| {
                            row.child(Self::shell_action(
                                "call-hangup",
                                hangup_label,
                                surface::ShellAction::Hangup,
                                &paints,
                                move |this, _, cx| {
                                    let _ = this.hub.hangup_call(&hangup_id);
                                    this.camera_picker_open = false;
                                    this.share_picker_open = false;
                                    this.audio_popover_open = false;
                                    this.call_people_popover_open = false;
                                    this.sync_call_pictures(cx);
                                    cx.notify();
                                },
                                cx,
                            ))
                        }),
                )
                .into_any_element()
        } else {
            div().into_any_element()
        }
    }

    pub(crate) fn render_calls(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let active_call = self.hub.active_call_account().cloned();
        let arrangement = surface::calls_idle_arrangement();
        let calls_surface = surface::calls_obsidian_surface();
        let paints = self.chats_and_calls_paints();
        let meta = self.shell_face(surface::ShellPage::Calls, surface::ShellStep::Meta);
        let error = surface::status(surface::StatusRole::Error);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let border_subtle = surface_rgba(calls_surface.border_subtle);
        let border_default = surface_rgba(calls_surface.border_default);

        v_flex()
            .flex_1()
            .h_full()
            .min_h_0()
            .min_w_0()
            .children(self.hub.shown_status_error().map(|err| {
                div()
                    .px(px(20.))
                    .pt(px(10.))
                    .text_xs()
                    .text_color(surface_rgba(error.color))
                    .child(self.hub.settings_shown_message(err))
            }))
            .child(if let Some(account_id) = active_call {
                self.render_call_cockpit(account_id, cx).into_any_element()
            } else {
                let stage_box = v_flex()
                    .flex_1()
                    .w_full()
                    .min_h(px(320.))
                    .rounded(px(10.))
                    .bg(surface_rgba(calls_surface.stage_bg))
                    .border_1()
                    .border_color(border_default)
                    .items_center()
                    .justify_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .size(px(56.))
                            .rounded_full()
                            .bg(surface_rgba(calls_surface.card_bg))
                            .border_1()
                            .border_color(border_default)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Phone.asset_path())
                                    .size(px(22.))
                                    .text_color(surface_rgba(
                                        surface::ObsidianAccent::Champagne.color(),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary)
                            .child(self.hub.calls_empty_label()),
                    )
                    .child(
                        h_flex()
                            .mt(px(8.))
                            .px(px(12.))
                            .py(px(6.))
                            .gap(px(10.))
                            .rounded_full()
                            .bg(surface_rgba(calls_surface.floating_dock_bg))
                            .border_1()
                            .border_color(border_default)
                            .items_center()
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Mic.asset_path())
                                    .size(px(15.))
                                    .text_color(text_muted),
                            )
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Video.asset_path())
                                    .size(px(15.))
                                    .text_color(text_muted),
                            ),
                    );

                h_flex()
                    .flex_1()
                    .h_full()
                    .min_h_0()
                    .w_full()
                    .items_stretch()
                    .child(
                        v_flex()
                            .flex_1()
                            .h_full()
                            .min_h_0()
                            .min_w_0()
                            .p(px(24.))
                            .gap(px(16.))
                            .child(
                                h_flex().items_center().justify_between().child(
                                    div()
                                        .text_size(px(15.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(text_primary)
                                        .child(self.hub.section_heading()),
                                ),
                            )
                            .child(stage_box),
                    )
                    .child(
                        v_flex()
                            .id("calls-right-panel")
                            .w(surface::shell_geometry_px(arrangement.side_width_px))
                            .flex_none()
                            .h_full()
                            .min_h_0()
                            .overflow_y_scroll()
                            .p(px(16.))
                            .gap(px(16.))
                            .bg(surface_rgba(calls_surface.side_panel_bg))
                            .border_l_1()
                            .border_color(border_subtle)
                            .child(self.render_session_starts("call-session", cx))
                            .child(self.render_compact_directory_search(
                                "call-idle",
                                meta,
                                &paints,
                                cx,
                            ))
                            .child(self.render_dial_and_speed_dials(meta, &paints, cx))
                            .child(self.render_call_history(meta, cx)),
                    )
                    .into_any_element()
            })
    }

    pub(crate) fn open_prefilled_event_editor(
        &mut self,
        prefill: controller::EventEditorPrefill,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let local_start = DateTime::from_timestamp(prefill.start_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(Local::now);
        let local_end = DateTime::from_timestamp(prefill.end_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or(local_start + Duration::hours(1));

        self.editing_event_id = prefill.event_id;
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_link_mode = EditorLinkMode::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value(prefill.title, window, cx));
        self.ed_date_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%Y-%m-%d").to_string(), window, cx)
        });
        self.ed_start_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%H:%M").to_string(), window, cx)
        });
        self.ed_end_input.update(cx, |i, cx| {
            i.set_value(local_end.format("%H:%M").to_string(), window, cx)
        });
        self.ed_location_input.update(cx, |i, cx| {
            i.set_value(prefill.location.unwrap_or_default(), window, cx)
        });
        self.ed_attendee_input.update(cx, |i, cx| {
            i.set_value(prefill.attendee_email.unwrap_or_default(), window, cx)
        });
        self.ed_custom_link_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        // Event-Editor UI has no description field yet; keep value on the prefill model only.
        let _description = prefill.description;
    }

    pub(crate) fn open_new_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let date_str = self.hub.anchor_date().format("%Y-%m-%d").to_string();
        self.editing_event_id = None;
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_link_mode = EditorLinkMode::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.ed_date_input
            .update(cx, |i, cx| i.set_value(date_str, window, cx));
        self.ed_start_input
            .update(cx, |i, cx| i.set_value("10:00", window, cx));
        self.ed_end_input
            .update(cx, |i, cx| i.set_value("11:00", window, cx));
        self.ed_location_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.ed_attendee_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        self.ed_custom_link_input
            .update(cx, |i, cx| i.set_value("", window, cx));
    }
    pub(crate) fn open_edit_event_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ev) = self.hub.selected_event().cloned() else {
            return;
        };
        if ev.read_only {
            return;
        }
        let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(Local::now);
        let local_end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or(local_start + Duration::hours(1));

        self.editing_event_id = Some(ev.id.clone());
        self.editor_open = true;
        self.editor_status = None;
        self.ed_repeat = SimpleRepeat::None;
        self.ed_extra_sources.clear();
        self.ed_title_input
            .update(cx, |i, cx| i.set_value(ev.title, window, cx));
        self.ed_date_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%Y-%m-%d").to_string(), window, cx)
        });
        self.ed_start_input.update(cx, |i, cx| {
            i.set_value(local_start.format("%H:%M").to_string(), window, cx)
        });
        self.ed_end_input.update(cx, |i, cx| {
            i.set_value(local_end.format("%H:%M").to_string(), window, cx)
        });
        self.ed_location_input.update(cx, |i, cx| {
            i.set_value(ev.location.unwrap_or_default(), window, cx)
        });
        self.ed_attendee_input
            .update(cx, |i, cx| i.set_value("", window, cx));
        if let Some(link) = ev.meeting_links.first() {
            if link.platform == MeetingPlatform::Jitsi {
                self.ed_link_mode = EditorLinkMode::Jitsi;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else if link.platform == MeetingPlatform::GoogleMeet {
                self.ed_link_mode = EditorLinkMode::GoogleMeet;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else if link.platform == MeetingPlatform::Teams {
                self.ed_link_mode = EditorLinkMode::TeamsMeeting;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value("", window, cx));
            } else {
                self.ed_link_mode = EditorLinkMode::Custom;
                self.ed_custom_link_input
                    .update(cx, |i, cx| i.set_value(link.url.clone(), window, cx));
            }
        } else {
            self.ed_link_mode = EditorLinkMode::None;
            self.ed_custom_link_input
                .update(cx, |i, cx| i.set_value("", window, cx));
        }
    }
    pub(crate) fn save_event_editor(&mut self, cx: &mut Context<Self>) {
        let title = self.ed_title_input.read(cx).value().trim().to_string();
        if title.is_empty() {
            self.editor_status = Some(self.hub.calendar_title_required().to_string());
            return;
        }
        let date_str = self.ed_date_input.read(cx).value().trim().to_string();
        let start_str = self.ed_start_input.read(cx).value().trim().to_string();
        let end_str = self.ed_end_input.read(cx).value().trim().to_string();

        let Ok(date) = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d") else {
            self.editor_status = Some(self.hub.calendar_date_invalid().to_string());
            return;
        };
        let Ok(start_t) = NaiveTime::parse_from_str(&start_str, "%H:%M") else {
            self.editor_status = Some(self.hub.calendar_start_invalid().to_string());
            return;
        };
        let Ok(end_t) = NaiveTime::parse_from_str(&end_str, "%H:%M") else {
            self.editor_status = Some(self.hub.calendar_end_invalid().to_string());
            return;
        };

        let start_utc = Local
            .from_local_datetime(&NaiveDateTime::new(date, start_t))
            .single()
            .map(|dt| dt.with_timezone(&Utc).timestamp())
            .unwrap_or(0);
        let end_utc = Local
            .from_local_datetime(&NaiveDateTime::new(date, end_t))
            .single()
            .map(|dt| dt.with_timezone(&Utc).timestamp())
            .unwrap_or(start_utc + 3600)
            .max(start_utc + 300);

        let location = {
            let loc = self.ed_location_input.read(cx).value().trim().to_string();
            (!loc.is_empty()).then_some(loc)
        };
        let description = {
            let attendee = self.ed_attendee_input.read(cx).value().trim().to_string();
            (!attendee.is_empty()).then(|| format!("Teilnehmer: {attendee}"))
        };
        let meeting_link = match self.ed_link_mode {
            EditorLinkMode::None => MeetingLinkChoice::None,
            EditorLinkMode::Jitsi => MeetingLinkChoice::Jitsi,
            EditorLinkMode::GoogleMeet => MeetingLinkChoice::GoogleMeet,
            EditorLinkMode::TeamsMeeting => MeetingLinkChoice::TeamsMeeting,
            EditorLinkMode::Custom => {
                MeetingLinkChoice::Custom(self.ed_custom_link_input.read(cx).value().to_string())
            }
        };

        let draft = EventDraft {
            title,
            start_epoch_secs: start_utc,
            end_epoch_secs: end_utc,
            location,
            description,
            repeat: self.ed_repeat,
            meeting_link,
            extra_target_source_ids: self.ed_extra_sources.clone(),
        };

        let res = match self.editing_event_id.clone() {
            Some(id) => self.hub.update_event(&id, draft),
            None => self.hub.create_event(draft),
        };
        match res {
            Ok(_) => {
                self.editor_open = false;
                self.editing_event_id = None;
                self.editor_status = None;
            }
            Err(err) => {
                self.editor_status = Some(
                    self.hub
                        .calendar_save_failed(&self.hub.settings_shown_message(&err.to_string())),
                );
            }
        }
    }
    pub(crate) fn render_event_editor(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let writable_ids_names: Vec<(String, String)> = self
            .hub
            .writable_sources_for_active_context()
            .into_iter()
            .map(|s| (s.id.clone(), s.name.clone()))
            .collect();
        let repeats = [
            SimpleRepeat::None,
            SimpleRepeat::Daily,
            SimpleRepeat::Weekly,
            SimpleRepeat::Monthly,
        ];

        let mut repeat_buttons = Vec::with_capacity(repeats.len());
        for (idx, rep) in repeats.into_iter().enumerate() {
            let label = match rep {
                SimpleRepeat::None => self.hub.calendar_repeat_none(),
                SimpleRepeat::Daily => self.hub.calendar_repeat_daily(),
                SimpleRepeat::Weekly => self.hub.calendar_repeat_weekly(),
                SimpleRepeat::Monthly => self.hub.calendar_repeat_monthly(),
            };
            repeat_buttons.push(Self::pill_button(
                ("ed-rep", idx),
                label,
                self.ed_repeat == rep,
                move |this, _, _| this.ed_repeat = rep,
                cx,
            ));
        }

        let mut extra_buttons = Vec::with_capacity(writable_ids_names.len());
        for (idx, (sid, sname)) in writable_ids_names.into_iter().enumerate() {
            let active = self.ed_extra_sources.contains(&sid);
            extra_buttons.push(Self::pill_button(
                ("ed-extra", idx),
                sname,
                active,
                move |this, _, _| {
                    if let Some(pos) = this.ed_extra_sources.iter().position(|x| x == &sid) {
                        this.ed_extra_sources.remove(pos);
                    } else {
                        this.ed_extra_sources.push(sid.clone());
                    }
                },
                cx,
            ));
        }

        let cal = surface::calendar_obsidian_surface();
        v_flex()
            .p_4()
            .rounded_lg()
            .bg(surface_rgba(surface::ObsidianElevation::Elevated.color()))
            .border_1()
            .border_color(surface_rgba(cal.card_border))
            .gap_3()
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_bold()
                            .text_color(surface_rgba(
                                surface::shell_type(surface::ShellStep::Title).color,
                            ))
                            .child(if self.editing_event_id.is_some() {
                                self.hub.calendar_editor_edit()
                            } else {
                                self.hub.calendar_editor_new()
                            }),
                    )
                    .child(Self::pill_button(
                        "ed-cancel",
                        self.hub.calendar_cancel(),
                        false,
                        |this, _, _| this.editor_open = false,
                        cx,
                    )),
            )
            .child(Input::new(&self.ed_title_input))
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.ed_date_input)))
                    .child(div().w(px(110.)).child(Input::new(&self.ed_start_input)))
                    .child(div().w(px(110.)).child(Input::new(&self.ed_end_input))),
            )
            .child(Input::new(&self.ed_location_input))
            .child(Input::new(&self.ed_attendee_input))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                            .child(self.hub.calendar_repeat_label()),
                    )
                    .children(repeat_buttons),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                            .child(self.hub.calendar_online_meeting()),
                    )
                    .child(Self::pill_button(
                        "ed-link-none",
                        self.hub.calendar_link_none(),
                        self.ed_link_mode == EditorLinkMode::None,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::None,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-jitsi",
                        self.hub.calendar_link_jitsi(),
                        self.ed_link_mode == EditorLinkMode::Jitsi,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::Jitsi,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-meet",
                        self.hub.calendar_link_google_meet(),
                        self.ed_link_mode == EditorLinkMode::GoogleMeet,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::GoogleMeet,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-teams",
                        self.hub.calendar_link_teams(),
                        self.ed_link_mode == EditorLinkMode::TeamsMeeting,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::TeamsMeeting,
                        cx,
                    ))
                    .child(Self::pill_button(
                        "ed-link-custom",
                        self.hub.calendar_link_custom(),
                        self.ed_link_mode == EditorLinkMode::Custom,
                        |this, _, _| this.ed_link_mode = EditorLinkMode::Custom,
                        cx,
                    )),
            )
            .when(self.ed_link_mode == EditorLinkMode::Custom, |el| {
                el.child(Input::new(&self.ed_custom_link_input))
            })
            .when(!extra_buttons.is_empty(), |el| {
                el.child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                                .child(self.hub.calendar_extra_calendars()),
                        )
                        .children(extra_buttons),
                )
            })
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child({
                        let front = self.front_surface();
                        let save = if matches!(
                            front,
                            surface::FrontSurface::Cover(surface::FrontCover::Editor)
                        ) {
                            surface::front_commit(front, surface::Commit::Present)
                                .expect("the editor commits")
                        } else {
                            surface::shell_chrome(surface::ShellChrome::CommandPalette).button
                        };
                        let mut copy =
                            surface::shell_chrome(surface::ShellChrome::CommandPalette).body;
                        copy.size_px = self.step_size(surface::ShellStep::Body);
                        div()
                            .id("ed-save")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .font_family(copy.family)
                            .font_weight(FontWeight(f32::from(copy.weight)))
                            .text_size(px(f32::from(copy.size_px)))
                            .text_color(surface_rgba(save.text))
                            .when_some(save.fill, |button, fill| button.bg(surface_rgba(fill)))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_event_editor(cx);
                                cx.notify();
                            }))
                            .child(self.hub.calendar_save())
                    })
                    .when_some(self.editor_status.clone(), |el, status| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(surface_rgba(
                                    surface::status(surface::StatusRole::Warning).color,
                                ))
                                .child(status),
                        )
                    }),
            )
    }
    pub(crate) fn render_day_columns(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cal = surface::calendar_obsidian_surface();
        let all_day: Vec<&UnifiedEvent> = events
            .iter()
            .copied()
            .filter(|e| e.all_day_date.is_some())
            .collect();
        let positioned = layout_day_events(events);
        let now_local = Local::now();
        let now_minute = (now_local.hour() as f32 * 60.0) + now_local.minute() as f32;
        let now_top_px = ((now_minute - 360.0).max(0.0) / 960.0 * 480.0).min(508.0);
        let show_now_line = self.hub.anchor_date() == hub_civil_today(&self.hub);

        v_flex()
            .flex_1()
            .gap_3()
            .when(!all_day.is_empty(), |el| {
                el.child(
                    h_flex()
                        .gap_2()
                        .children(all_day.into_iter().enumerate().map(|(idx, ev)| {
                            let ev_id = ev.id.clone();
                            let border = if selected_id == Some(ev.id.as_str()) {
                                surface::ObsidianAccent::Champagne.color()
                            } else {
                                cal.card_border
                            };
                            div()
                                .id(("ad-ev", idx))
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(surface_rgba(surface::calendar_card()))
                                .border_1()
                                .border_color(surface_rgba(border))
                                .text_xs()
                                .font_semibold()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.hub.select_event(&ev_id);
                                    cx.notify();
                                }))
                                .child(self.hub.calendar_all_day_chip(&ev.title))
                        })),
                )
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(520.))
                    .rounded_lg()
                    .bg(surface_rgba(cal.cell_bg))
                    .border_1()
                    .border_color(surface_rgba(cal.grid_border))
                    .children(positioned.into_iter().enumerate().map(|(idx, pos)| {
                        let ev = pos.event;
                        let ev_id = ev.id.clone();
                        let source_hex = self
                            .hub
                            .config()
                            .calendar_sources
                            .iter()
                            .find(|src| ev.source_accounts.contains(&src.account_id))
                            .map(|src| parse_hex_color(&src.color_hex))
                            .unwrap_or(0xD4_A8_4B);
                        let card_paint = surface::calendar_event_card(
                            source_hex,
                            selected_id == Some(ev.id.as_str()),
                        );
                        let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
                            .map(|dt| dt.with_timezone(&Local))
                            .unwrap_or_else(Local::now);
                        let minute_of_day = (local_start
                            .format("%H")
                            .to_string()
                            .parse::<f32>()
                            .unwrap_or(9.0)
                            * 60.0)
                            + local_start
                                .format("%M")
                                .to_string()
                                .parse::<f32>()
                                .unwrap_or(0.0);
                        let top_px = ((minute_of_day - 360.0).max(0.0) / 960.0 * 480.0).min(440.0);
                        let dur_mins =
                            ((ev.end_epoch_secs - ev.start_epoch_secs) as f32 / 60.0).max(30.0);
                        let height_px = (dur_mins / 960.0 * 480.0).clamp(44.0, 220.0);
                        let col_width = 1.0 / pos.column_count.max(1) as f32;
                        let left_frac = col_width * pos.column as f32;

                        div()
                            .id(("day-col-ev", idx))
                            .absolute()
                            .top(px(top_px + 8.0))
                            .left(relative(left_frac))
                            .w(relative(col_width))
                            .h(px(height_px))
                            .p_2()
                            .rounded_md()
                            .bg(surface_rgba(card_paint.fill))
                            .border_1()
                            .border_color(surface_rgba(card_paint.border))
                            .border_l(px(f32::from(card_paint.left_bar_width_px)))
                            .border_color(surface_rgba(card_paint.left_bar_color))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.select_event(&ev_id);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(surface_rgba(card_paint.title_color))
                                    .child(ev.title.clone()),
                            )
                            .child(
                                div()
                                    .font_family(card_paint.time_font_family)
                                    .text_xs()
                                    .text_color(surface_rgba(card_paint.time_color))
                                    .child(format_event_time(&self.hub, ev)),
                            )
                    }))
                    .when(show_now_line, |grid| {
                        grid.child(
                            h_flex()
                                .id("calendar-day-now-line")
                                .absolute()
                                .top(px(now_top_px + 8.0))
                                .left_0()
                                .right_0()
                                .items_center()
                                .child(
                                    div()
                                        .w(px(7.))
                                        .h(px(7.))
                                        .rounded_full()
                                        .bg(surface_rgba(cal.now_line_color)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .h(px(f32::from(cal.now_line_height_px)))
                                        .bg(surface_rgba(cal.now_line_color)),
                                ),
                        )
                    }),
            )
    }
    fn calendar_week_rail(&self, stage: &controller::CalendarStage) -> impl IntoElement {
        let cal = surface::calendar_obsidian_surface();
        let today = hub_civil_today(&self.hub);
        let first = NaiveDate::from_ymd_opt(stage.mini_month.year, stage.mini_month.month, 1)
            .unwrap_or_else(|| self.hub.anchor_date());
        let grid_start = first.week(Weekday::Mon).first_day();
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let week_num = format!("W{:02}", self.hub.anchor_date().iso_week().week());

        v_flex()
            .id("calendar-week-sidebar")
            .w(px(236.))
            .flex_none()
            .h_full()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(14.))
            .bg(surface_rgba(cal.sidebar_bg))
            .border_r_1()
            .border_color(surface_rgba(cal.grid_border))
            .gap(px(20.))
            .child(
                v_flex()
                    .gap(px(6.))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(text_primary)
                                    .child(first.format("%B %Y").to_string()),
                            )
                            .child(
                                div()
                                    .font_family(cal.mono_font_family)
                                    .text_size(px(11.))
                                    .text_color(text_muted)
                                    .child(week_num),
                            ),
                    )
                    .child(h_flex().w_full().gap(px(2.)).children((0..7).map(|col| {
                        let wd = grid_start + Duration::days(col);
                        div()
                            .flex_1()
                            .py(px(3.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_family(cal.mono_font_family)
                            .text_size(px(10.))
                            .text_color(text_muted)
                            .child(
                                self.hub
                                    .calendar_weekday_short(wd.weekday())
                                    .chars()
                                    .take(2)
                                    .collect::<String>(),
                            )
                    })))
                    .children((0..6).map(|row| {
                        h_flex().w_full().gap(px(2.)).children((0..7).map(|col| {
                            let day = grid_start + Duration::days(row * 7 + col);
                            let in_month = day.month() == first.month();
                            let is_today = day == today;
                            div()
                                .flex_1()
                                .h(px(24.))
                                .rounded(px(5.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .font_family(cal.mono_font_family)
                                .text_size(px(11.))
                                .when(is_today, |el| {
                                    el.bg(accent)
                                        .text_color(on_accent)
                                        .font_weight(FontWeight::SEMIBOLD)
                                })
                                .when(!is_today, |el| {
                                    el.text_color(if in_month {
                                        text_secondary
                                    } else {
                                        text_muted
                                    })
                                    .hover(move |s| s.bg(hover_bg).text_color(text_primary))
                                })
                                .child(day.format("%d").to_string())
                        }))
                    })),
            )
            .child(
                v_flex()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_muted)
                            .pb(px(4.))
                            .child(
                                self.hub
                                    .settings_calendar_sources_heading(stage.sources.len()),
                            ),
                    )
                    .children(stage.sources.iter().map(|source| {
                        let color =
                            surface::calendar_source_color(parse_hex_color(&source.color_hex));
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .px(px(6.))
                            .py(px(5.))
                            .rounded(px(6.))
                            .items_center()
                            .gap(px(9.))
                            .hover(move |s| s.bg(hover_bg))
                            .child(
                                div()
                                    .size(px(10.))
                                    .flex_none()
                                    .rounded(px(3.))
                                    .bg(surface_rgba(color)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .text_color(text_secondary)
                                    .child(source.name.clone()),
                            )
                    })),
            )
    }
    pub(crate) fn render_week_grid(
        &self,
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let stage = self.hub.calendar_stage();
        let visible = self.hub.visible_events();
        let today = hub_civil_today(&self.hub);
        let now_local = Local::now();
        let cal = surface::calendar_obsidian_surface();
        let columns = usize::from(surface::calendar_week_grid_days());
        let rail = self.calendar_week_rail(&stage);

        let start_hour: u32 = 7;
        let end_hour: u32 = 22;
        let hour_px: f32 = 60.0;
        let total_hours = (end_hour - start_hour) as usize;
        let grid_height_px = total_hours as f32 * hour_px;
        let time_col_w = px(56.);

        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let panel_bg = surface_rgba(cal.sidebar_bg);
        let grid_border = surface_rgba(cal.grid_border);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());

        let now_minutes = (now_local.hour() as f32) * 60.0 + (now_local.minute() as f32);
        let now_offset_px = ((now_minutes - (start_hour as f32) * 60.0) / 60.0 * hour_px)
            .clamp(0.0, grid_height_px);
        let week_contains_today = stage.days.iter().take(columns).any(|d| d.date == today);

        let week_header = h_flex()
            .w_full()
            .flex_none()
            .bg(panel_bg)
            .border_b_1()
            .border_color(grid_border)
            .items_stretch()
            .child(div().w(time_col_w).flex_none())
            .children(stage.days.iter().take(columns).map(|day| {
                let is_today = day.date == today;
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .px(px(10.))
                    .py(px(9.))
                    .border_l_1()
                    .border_color(grid_border)
                    .items_center()
                    .gap(px(7.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(if is_today { accent } else { text_muted })
                            .child(self.hub.calendar_weekday_short(day.date.weekday())),
                    )
                    .child(
                        div()
                            .font_family(cal.mono_font_family)
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .when(is_today, |el| {
                                el.px(px(6.))
                                    .py(px(1.))
                                    .rounded(px(5.))
                                    .bg(accent)
                                    .text_color(on_accent)
                            })
                            .when(!is_today, |el| el.text_color(text_primary))
                            .child(day.date.format("%d").to_string()),
                    )
            }));

        let time_col = v_flex()
            .w(time_col_w)
            .flex_none()
            .h(px(grid_height_px))
            .children((start_hour..end_hour).map(|h| {
                div()
                    .h(px(hour_px))
                    .pr(px(8.))
                    .pt(px(3.))
                    .flex()
                    .justify_end()
                    .font_family(cal.mono_font_family)
                    .text_size(px(10.5))
                    .text_color(text_muted)
                    .child(format!("{h:02}:00"))
            }));

        let day_tracks = stage
            .days
            .iter()
            .take(columns)
            .enumerate()
            .map(|(day_idx, day)| {
                let mut positioned_events: Vec<AnyElement> = Vec::new();
                for (ev_idx, event) in day.events.iter().enumerate() {
                    let Some(ev) = visible.iter().copied().find(|row| row.id == event.id) else {
                        continue;
                    };
                    let ev_id = ev.id.clone();
                    let all_day = ev
                        .all_day_date
                        .as_deref()
                        .map(|d| self.hub.calendar_all_day_dated(d))
                        .unwrap_or_default();
                    let card_paint = surface::calendar_event_card(
                        parse_hex_color(&event.color_hex),
                        selected_id == Some(ev.id.as_str()),
                    );

                    let (top_px, height_px) = if ev.all_day_date.is_some() {
                        (4.0 + (ev_idx as f32) * 32.0, 28.0)
                    } else {
                        let start_dt = DateTime::from_timestamp(ev.start_epoch_secs, 0)
                            .map(|dt| dt.with_timezone(&Local));
                        let end_dt = DateTime::from_timestamp(
                            ev.end_epoch_secs.max(ev.start_epoch_secs + 1800),
                            0,
                        )
                        .map(|dt| dt.with_timezone(&Local));
                        let start_min = start_dt
                            .map(|dt| dt.hour() as f32 * 60.0 + dt.minute() as f32)
                            .unwrap_or(start_hour as f32 * 60.0);
                        let end_min = end_dt
                            .map(|dt| dt.hour() as f32 * 60.0 + dt.minute() as f32)
                            .unwrap_or(start_min + 60.0);
                        let top = ((start_min - start_hour as f32 * 60.0) / 60.0 * hour_px)
                            .clamp(0.0, (grid_height_px - 32.0).max(0.0));
                        let dur = ((end_min - start_min).max(30.0) / 60.0 * hour_px)
                            .min(grid_height_px - top);
                        (top, dur.max(30.0))
                    };

                    positioned_events.push(
                        h_flex()
                            .id(("wk-ev", day_idx * 100 + ev_idx))
                            .absolute()
                            .top(px(top_px))
                            .left(px(5.))
                            .right(px(5.))
                            .h(px(height_px))
                            .items_stretch()
                            .rounded(px(6.))
                            .overflow_hidden()
                            .bg(surface_rgba(card_paint.fill))
                            .border_1()
                            .border_color(surface_rgba(card_paint.border))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.select_event(&ev_id);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(f32::from(card_paint.left_bar_width_px)))
                                    .flex_shrink_0()
                                    .h_full()
                                    .bg(surface_rgba(card_paint.left_bar_color)),
                            )
                            .child(if height_px < 44.0 {
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(7.))
                                    .gap(px(6.))
                                    .items_center()
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(11.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(surface_rgba(card_paint.title_color))
                                            .truncate()
                                            .child(ev.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_none()
                                            .font_family(card_paint.time_font_family)
                                            .text_size(px(10.5))
                                            .text_color(surface_rgba(card_paint.time_color))
                                            .child(format_short_time(ev, &all_day)),
                                    )
                                    .into_any_element()
                            } else {
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(7.))
                                    .py(px(4.))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(surface_rgba(card_paint.title_color))
                                            .truncate()
                                            .child(ev.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .font_family(card_paint.time_font_family)
                                            .text_size(px(10.5))
                                            .text_color(surface_rgba(card_paint.time_color))
                                            .child(format_short_time(ev, &all_day)),
                                    )
                                    .into_any_element()
                            })
                            .into_any_element(),
                    );
                }

                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h(px(grid_height_px))
                    .border_l_1()
                    .border_color(grid_border)
                    .child(v_flex().size_full().children((0..total_hours).map(|_| {
                        div()
                            .w_full()
                            .h(px(hour_px))
                            .border_b_1()
                            .border_color(grid_border)
                    })))
                    .children(positioned_events)
            });

        let grid_scroll = div()
            .id("calendar-week-grid-scroll")
            .flex_1()
            .w_full()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(grid_height_px))
                    .child(
                        h_flex()
                            .w_full()
                            .h(px(grid_height_px))
                            .items_stretch()
                            .child(time_col)
                            .children(day_tracks),
                    )
                    .when(week_contains_today, |canvas| {
                        canvas.child(
                            h_flex()
                                .id("calendar-week-now-line")
                                .absolute()
                                .left(time_col_w)
                                .right_0()
                                .top(px(now_offset_px))
                                .items_center()
                                .child(
                                    div()
                                        .w(px(8.))
                                        .h(px(8.))
                                        .ml(px(-4.))
                                        .rounded_full()
                                        .bg(surface_rgba(cal.now_line_color)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .h(px(f32::from(cal.now_line_height_px)))
                                        .bg(surface_rgba(cal.now_line_color)),
                                ),
                        )
                    }),
            );

        h_flex()
            .flex_1()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .items_stretch()
            .child(rail)
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .min_h_0()
                    .min_w_0()
                    .child(week_header)
                    .child(grid_scroll),
            )
    }
    pub(crate) fn render_month_grid(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cal = surface::calendar_obsidian_surface();
        let first_of_month = NaiveDate::from_ymd_opt(
            self.hub.anchor_date().year(),
            self.hub.anchor_date().month(),
            1,
        )
        .unwrap_or_else(|| self.hub.anchor_date());
        let grid_start = first_of_month.week(Weekday::Mon).first_day();

        v_flex().flex_1().gap_1().children((0..5).map(|row| {
            h_flex().flex_1().gap_1().children((0..7).map(|col| {
                let day = grid_start + Duration::days(row * 7 + col);
                let in_month = day.month() == first_of_month.month();
                let day_events: Vec<&UnifiedEvent> = events
                    .iter()
                    .copied()
                    .filter(|ev| event_falls_on_day(ev, day))
                    .collect();

                v_flex()
                    .flex_1()
                    .min_w(calendar_grid_column_min_w())
                    .p_2()
                    .rounded_sm()
                    .bg(surface_rgba(if in_month {
                        cal.cell_bg
                    } else {
                        cal.out_of_month_bg
                    }))
                    .border_1()
                    .border_color(surface_rgba(cal.grid_border))
                    .gap_1()
                    .child(
                        div()
                            .font_family(cal.mono_font_family)
                            .text_xs()
                            .font_semibold()
                            .text_color(surface_rgba(if in_month {
                                surface::ObsidianText::Primary.color()
                            } else {
                                surface::ObsidianText::Muted.color()
                            }))
                            .child(day.format("%d").to_string()),
                    )
                    .children(
                        day_events
                            .into_iter()
                            .take(3)
                            .enumerate()
                            .map(|(ev_idx, ev)| {
                                let ev_id = ev.id.clone();
                                let source_hex = self
                                    .hub
                                    .config()
                                    .calendar_sources
                                    .iter()
                                    .find(|src| ev.source_accounts.contains(&src.account_id))
                                    .map(|src| parse_hex_color(&src.color_hex))
                                    .unwrap_or(0xD4_A8_4B);
                                let card_paint = surface::calendar_event_card(
                                    source_hex,
                                    selected_id == Some(ev.id.as_str()),
                                );
                                h_flex()
                                    .id(("mo-ev", (row * 7 + col) as usize * 10 + ev_idx))
                                    .rounded_sm()
                                    .overflow_hidden()
                                    .bg(surface_rgba(card_paint.fill))
                                    .border_1()
                                    .border_color(surface_rgba(card_paint.border))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.hub.select_event(&ev_id);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .w(px(f32::from(card_paint.left_bar_width_px)))
                                            .flex_shrink_0()
                                            .h_full()
                                            .bg(surface_rgba(card_paint.left_bar_color)),
                                    )
                                    .child(
                                        div()
                                            .px_1p5()
                                            .py_0p5()
                                            .text_xs()
                                            .text_color(surface_rgba(card_paint.title_color))
                                            .child(ev.title.clone()),
                                    )
                            }),
                    )
            }))
        }))
    }
    fn render_today_slot(
        &self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let today_surface = surface::today_obsidian_surface();
        let hero_surface = surface::today_hero_slot_surface();
        let panel_bg = surface_rgba(today_surface.card_bg);
        let elevated_bg = surface_rgba(today_surface.elevated_bg);
        let hover_bg = surface_rgba(surface::ObsidianElevation::Hover.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let border_default = surface_rgba(surface::ObsidianBorder::Default.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let champagne_hover = surface_rgba(surface::ObsidianAccent::ChampagneHover.color());
        let live_bg = surface_rgba(hero_surface.live_bg);
        let live_border = surface_rgba(hero_surface.live_border);
        let live_dot = surface_rgba(hero_surface.live_dot);
        let muted_bg = surface_rgba(hero_surface.muted_bg);
        let danger_bg = surface_rgba(hero_surface.danger_bg);
        let danger_text = surface_rgba(hero_surface.danger_text);
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        match self.hub.today_slot(Local::now()) {
            controller::TodaySlot::Empty => h_flex()
                .id("today-slot")
                .w_full()
                .h(px(f32::from(hero_surface.empty_height_px)))
                .px(px(14.))
                .items_center()
                .gap(px(10.))
                .rounded_lg()
                .bg(surface_rgba(hero_surface.empty_bg))
                .border_1()
                .border_color(surface_rgba(hero_surface.empty_border))
                .child(
                    svg()
                        .path(surface::LucideIcon::Check.asset_path())
                        .size(px(15.))
                        .text_color(surface_rgba(hero_surface.empty_check_color)),
                )
                .child(
                    div()
                        .font_family("Inter")
                        .text_size(body_size)
                        .text_color(text_secondary)
                        .child(self.hub.today_nothing_to_join()),
                )
                .into_any_element(),
            controller::TodaySlot::Call {
                account_id,
                label,
                actions,
                stage_line,
                ..
            } => {
                let incoming = self.hub.incoming_call_banner();
                let is_muted = self.hub.is_call_muted();
                let answer_audio_id = account_id.clone();
                let answer_video_id = account_id.clone();
                let reject_id = account_id.clone();
                let mute_id = account_id.clone();
                let hangup_id = account_id.clone();
                let slot_label = incoming
                    .as_ref()
                    .map(|offer| offer.title.clone())
                    .unwrap_or(label);
                let answer_audio_label = incoming
                    .as_ref()
                    .map(|offer| offer.accept_audio_label)
                    .unwrap_or_else(|| self.hub.calls_accept_audio_label())
                    .to_string();
                let answer_video_label = incoming
                    .as_ref()
                    .map(|offer| offer.accept_video_label)
                    .unwrap_or_else(|| self.hub.calls_accept_video_label())
                    .to_string();
                let reject_label = self.hub.calls_reject_label().to_string();
                let mute_label = self.hub.call_mute_toggle_label().to_string();
                let hangup_label = self.hub.calls_hangup_label().to_string();
                let mut action_row = h_flex().items_center().gap(px(8.));
                if actions.answer {
                    let paint = paints.take();
                    let answer_audio_id = answer_audio_id.clone();
                    let fill = paint.fill.map(surface_rgba).unwrap_or(elevated_bg);
                    let ink = surface_rgba(paint.text);
                    action_row = action_row.child(
                        h_flex()
                            .id("today-call-answer-audio")
                            .items_center()
                            .gap(px(6.))
                            .px(px(12.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(fill)
                            .text_color(ink)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.answer_call_with_media(
                                    &answer_audio_id,
                                    xbabel_core::CallStartMedia::Audio,
                                );
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Phone.asset_path())
                                    .size(px(13.))
                                    .text_color(ink),
                            )
                            .child(div().child(answer_audio_label)),
                    );
                    let _video_paint = paints.take();
                    let answer_video_id = answer_video_id.clone();
                    action_row = action_row.child(
                        h_flex()
                            .id("today-call-answer-video")
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_default)
                            .text_color(text_primary)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.answer_call_with_media(
                                    &answer_video_id,
                                    xbabel_core::CallStartMedia::Video,
                                );
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Video.asset_path())
                                    .size(px(13.))
                                    .text_color(text_primary),
                            )
                            .child(div().child(answer_video_label)),
                    );
                }
                if actions.reject {
                    let _paint = paints.take();
                    let reject_id = reject_id.clone();
                    action_row = action_row.child(
                        h_flex()
                            .id("today-call-reject")
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(danger_bg)
                            .text_color(danger_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.reject_call(&reject_id);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::PhoneOff.asset_path())
                                    .size(px(13.))
                                    .text_color(danger_text),
                            )
                            .child(div().child(reject_label)),
                    );
                }
                if actions.mute {
                    let _paint = paints.take();
                    let mute_id = mute_id.clone();
                    let mic_icon = if is_muted {
                        surface::LucideIcon::MicOff
                    } else {
                        surface::LucideIcon::Mic
                    };
                    let mute_btn_bg = if is_muted { muted_bg } else { elevated_bg };
                    let mute_btn_text = if is_muted { danger_text } else { text_primary };
                    action_row = action_row.child(
                        h_flex()
                            .id("today-call-mute")
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(mute_btn_bg)
                            .border_1()
                            .border_color(border_default)
                            .text_color(mute_btn_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.toggle_mute(&mute_id);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(mic_icon.asset_path())
                                    .size(px(13.))
                                    .text_color(mute_btn_text),
                            )
                            .child(div().child(mute_label)),
                    );
                }
                if let Some(bar) = self.hub.compact_active_call_bar() {
                    let _paint = paints.take();
                    action_row = action_row.child(
                        h_flex()
                            .id("today-call-back-to-call")
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(elevated_bg)
                            .border_1()
                            .border_color(border_default)
                            .text_color(text_primary)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.hub.return_to_active_call();
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Phone.asset_path())
                                    .size(px(13.))
                                    .text_color(live_dot),
                            )
                            .child(div().child(bar.back_to_call_label)),
                    );
                }
                if actions.hangup {
                    let _paint = paints.take();
                    let hangup_id = hangup_id.clone();
                    action_row = action_row.child(
                        h_flex()
                            .id("today-call-hangup")
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(danger_bg)
                            .text_color(danger_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let _ = this.hub.hangup_call(&hangup_id);
                                this.camera_picker_open = false;
                                this.share_picker_open = false;
                                this.audio_popover_open = false;
                                this.call_people_popover_open = false;
                                this.sync_call_pictures(cx);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::PhoneOff.asset_path())
                                    .size(px(13.))
                                    .text_color(danger_text),
                            )
                            .child(div().child(hangup_label)),
                    );
                }
                let _leave_paint = stage_line.is_some().then(|| paints.take());
                v_flex()
                    .id("today-slot")
                    .w_full()
                    .px(px(16.))
                    .py(px(12.))
                    .rounded_lg()
                    .bg(live_bg)
                    .border_1()
                    .border_color(live_border)
                    .gap(px(10.))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded_full()
                                    .bg(live_bg)
                                    .border_1()
                                    .border_color(live_border)
                                    .min_w_0()
                                    .child(
                                        div()
                                            .size(px(6.))
                                            .rounded_full()
                                            .bg(live_dot)
                                            .flex_none(),
                                    )
                                    .child(
                                        div()
                                            .font_family("Inter")
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_size(body_size)
                                            .text_color(live_dot)
                                            .child(slot_label),
                                    ),
                            )
                            .child(action_row),
                    )
                    .when_some(stage_line, |slot, line: controller::TodayStageLine| {
                        slot.child(
                            h_flex()
                                .pt(px(8.))
                                .border_t_1()
                                .border_color(border_subtle)
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .min_w_0()
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(7.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(
                                                    svg()
                                                        .path(
                                                            surface::LucideIcon::Video.asset_path(),
                                                        )
                                                        .size(px(11.))
                                                        .text_color(text_secondary),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(meta_size)
                                                        .text_color(text_secondary)
                                                        .child(line.platform_label),
                                                ),
                                        )
                                        .child(inter_line(
                                            surface::TypeStep::Meta,
                                            self.step_size(surface::ShellStep::Meta),
                                            format!("{} · {}", line.title, line.running),
                                        )),
                                )
                                .child(
                                    h_flex()
                                        .id("today-slot-stage-leave")
                                        .items_center()
                                        .gap(px(6.))
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded_md()
                                        .bg(danger_bg)
                                        .text_color(danger_text)
                                        .text_size(meta_size)
                                        .font_weight(FontWeight::MEDIUM)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.leave_stage(cx);
                                            cx.notify();
                                        }))
                                        .child(
                                            svg()
                                                .path(surface::LucideIcon::PhoneOff.asset_path())
                                                .size(px(12.))
                                                .text_color(danger_text),
                                        )
                                        .child(div().child(line.leave_label)),
                                ),
                        )
                    })
                    .into_any_element()
            }
            controller::TodaySlot::Stage(line) => {
                let _leave_paint = paints.take();
                h_flex()
                    .id("today-slot")
                    .w_full()
                    .px(px(16.))
                    .py(px(14.))
                    .rounded_lg()
                    .bg(live_bg)
                    .border_1()
                    .border_color(live_border)
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .min_w_0()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(5.))
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded_full()
                                            .bg(live_bg)
                                            .border_1()
                                            .border_color(live_border)
                                            .child(
                                                div()
                                                    .size(px(6.))
                                                    .rounded_full()
                                                    .bg(live_dot)
                                                    .flex_none(),
                                            )
                                            .child(
                                                div()
                                                    .text_size(meta_size)
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(live_dot)
                                                    .child(line.running),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded_full()
                                            .bg(panel_bg)
                                            .border_1()
                                            .border_color(border_subtle)
                                            .child(
                                                svg()
                                                    .path(surface::LucideIcon::Video.asset_path())
                                                    .size(px(11.))
                                                    .text_color(text_secondary),
                                            )
                                            .child(
                                                div()
                                                    .text_size(meta_size)
                                                    .text_color(text_secondary)
                                                    .child(line.platform_label),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family("Inter")
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(body_size)
                                    .text_color(text_primary)
                                    .child(line.title),
                            ),
                    )
                    .child(
                        h_flex()
                            .id("today-stage-leave")
                            .items_center()
                            .gap(px(6.))
                            .px(px(12.))
                            .py(px(7.))
                            .rounded_md()
                            .bg(danger_bg)
                            .text_color(danger_text)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.leave_stage(cx);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::PhoneOff.asset_path())
                                    .size(px(13.))
                                    .text_color(danger_text),
                            )
                            .child(div().child(line.leave_label)),
                    )
                    .into_any_element()
            }
            controller::TodaySlot::Event {
                title,
                time_label,
                relative_time_label,
                is_running,
                platform_label,
                ..
            } => {
                let join_paint = paints.take();
                let join_bg = join_paint.fill.map(surface_rgba).unwrap_or(elevated_bg);
                let join_text = surface_rgba(join_paint.text);
                let join_is_filled = join_paint.fill.is_some();
                let badge_bg = surface_rgba(hero_surface.event_badge_bg);
                let badge_text = surface_rgba(hero_surface.event_badge_text);
                let event_border = surface_rgba(hero_surface.event_border);
                h_flex()
                    .id("today-slot")
                    .w_full()
                    .px(px(16.))
                    .py(px(14.))
                    .rounded_lg()
                    .bg(surface_rgba(hero_surface.event_bg))
                    .border_1()
                    .border_color(event_border)
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(cx.listener(|this, _, _, cx| {
                        match this.hub.join_today_slot(Local::now()) {
                            Ok(()) => this.stage_status = None,
                            Err(err) => {
                                this.stage_status =
                                    Some(this.hub.settings_shown_message(&err.to_string()))
                            }
                        }
                        cx.notify();
                    }))
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .min_w_0()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .flex_wrap()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(5.))
                                            .px(px(8.))
                                            .py(px(2.))
                                            .rounded_full()
                                            .bg(badge_bg)
                                            .border_1()
                                            .border_color(event_border)
                                            .when(is_running, |pill| {
                                                pill.child(
                                                    div()
                                                        .size(px(6.))
                                                        .rounded_full()
                                                        .bg(live_dot)
                                                        .flex_none(),
                                                )
                                            })
                                            .child(
                                                svg()
                                                    .path(surface::LucideIcon::Clock.asset_path())
                                                    .size(px(11.))
                                                    .text_color(badge_text),
                                            )
                                            .child(
                                                div()
                                                    .text_size(meta_size)
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(badge_text)
                                                    .child(relative_time_label),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .font_family(today_surface.time_font_family)
                                            .text_size(meta_size)
                                            .text_color(text_secondary)
                                            .child(time_label),
                                    )
                                    .when_some(platform_label, |row, platform| {
                                        row.child(
                                            h_flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(8.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(
                                                    svg()
                                                        .path(
                                                            surface::LucideIcon::Video.asset_path(),
                                                        )
                                                        .size(px(11.))
                                                        .text_color(text_secondary),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(meta_size)
                                                        .text_color(text_secondary)
                                                        .child(platform),
                                                ),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .font_family("Inter")
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(body_size)
                                    .text_color(text_primary)
                                    .child(title),
                            ),
                    )
                    .child(
                        h_flex()
                            .id("today-slot-join")
                            .items_center()
                            .gap(px(6.))
                            .px(px(14.))
                            .py(px(8.))
                            .rounded_md()
                            .bg(join_bg)
                            .text_color(join_text)
                            .text_size(body_size)
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .when(join_is_filled, |btn| {
                                btn.hover(move |s| s.bg(champagne_hover))
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                match this.hub.join_today_slot(Local::now()) {
                                    Ok(()) => this.stage_status = None,
                                    Err(err) => {
                                        this.stage_status =
                                            Some(this.hub.settings_shown_message(&err.to_string()))
                                    }
                                }
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Video.asset_path())
                                    .size(px(14.))
                                    .text_color(join_text),
                            )
                            .child(div().child(self.hub.calendar_join_now())),
                    )
                    .into_any_element()
            }
        }
    }
    /// Local-day agenda under the slot.
    fn render_today_agenda(
        &self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let today_surface = surface::today_obsidian_surface();
        let agenda_surface = surface::today_agenda_surface();
        let agenda = self.hub.today_agenda(Local::now());
        if self.hub.selected_event().is_some() {
            return self.render_today_inspector(paints, cx).into_any_element();
        }
        let panel_bg = surface_rgba(agenda_surface.panel_bg);
        let panel_border = surface_rgba(agenda_surface.panel_border);
        let row_bg = surface_rgba(agenda_surface.row_bg);
        let row_hover_bg = surface_rgba(agenda_surface.row_hover_bg);
        let row_border = surface_rgba(agenda_surface.row_border);
        let now_bg = surface_rgba(agenda_surface.now_bg);
        let now_border = surface_rgba(agenda_surface.now_border);
        let now_badge_bg = surface_rgba(agenda_surface.now_badge_bg);
        let now_badge_text = surface_rgba(agenda_surface.now_badge_text);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let past_opacity = f32::from(agenda_surface.past_opacity_percent) / 100.0;
        let past_hover_opacity = f32::from(agenda_surface.past_hover_opacity_percent) / 100.0;
        let count_label = self.hub.today_agenda_count_label(agenda.len());
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));

        let header = h_flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(surface::LucideIcon::Calendar.asset_path())
                            .size(px(14.))
                            .text_color(text_secondary),
                    )
                    .child(
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(body_size)
                            .text_color(text_primary)
                            .child(self.hub.today_agenda_heading()),
                    ),
            )
            .child(
                div()
                    .px(px(8.))
                    .py(px(2.))
                    .rounded_full()
                    .bg(row_bg)
                    .border_1()
                    .border_color(row_border)
                    .text_size(meta_size)
                    .text_color(text_secondary)
                    .child(count_label),
            );

        let body = if agenda.is_empty() {
            v_flex()
                .id("today-agenda-empty")
                .flex_1()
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
                                .path(surface::LucideIcon::Calendar.asset_path())
                                .size(px(20.))
                                .text_color(text_muted),
                        ),
                )
                .child(inter_line(
                    surface::TypeStep::Meta,
                    self.step_size(surface::ShellStep::Meta),
                    self.hub.today_day_is_free(),
                ))
                .into_any_element()
        } else {
            let now_badge_label = self.hub.today_now_badge();
            v_flex()
                .id("today-agenda")
                .flex_1()
                .gap_2()
                .children(agenda.into_iter().enumerate().map(|(idx, row)| {
                    let event_id = row.event_id.clone();
                    let is_past = row.timing == controller::TodayEventTiming::Past;
                    let is_now = row.timing == controller::TodayEventTiming::Now;
                    let bg = if is_now { now_bg } else { row_bg };
                    let border = if is_now { now_border } else { row_border };
                    let bar = (!row.source_color_hex.is_empty()).then(|| {
                        surface::calendar_source_color(parse_hex_color(&row.source_color_hex))
                    });
                    h_flex()
                        .id(("today-agenda-row", idx))
                        .items_center()
                        .gap_3()
                        .p_3()
                        .rounded_md()
                        .bg(bg)
                        .border_1()
                        .border_color(border)
                        .cursor_pointer()
                        .when(is_past, |el| el.opacity(past_opacity))
                        .hover(move |s| {
                            let s = s.bg(row_hover_bg);
                            if is_past {
                                s.opacity(past_hover_opacity)
                            } else {
                                s
                            }
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.hub.select_event(&event_id);
                            cx.notify();
                        }))
                        .when_some(bar, |el, color| {
                            el.child(
                                div()
                                    .w(px(f32::from(today_surface.agenda_bar_width_px)))
                                    .h(px(20.))
                                    .rounded_full()
                                    .flex_none()
                                    .bg(surface_rgba(color)),
                            )
                        })
                        .child(
                            div()
                                .min_w(px(96.))
                                .flex_none()
                                .font_family(today_surface.time_font_family)
                                .child(inter_line(
                                    surface::TypeStep::Meta,
                                    self.step_size(surface::ShellStep::Meta),
                                    row.time_label,
                                )),
                        )
                        .child(div().flex_1().min_w_0().child(inter_line(
                            surface::TypeStep::Body,
                            self.step_size(surface::ShellStep::Body),
                            row.title,
                        )))
                        .when(is_now || row.platform_label.is_some(), |el| {
                            el.child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .flex_none()
                                    .when(is_now, |pills| {
                                        pills.child(
                                            div()
                                                .px(px(8.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(now_badge_bg)
                                                .border_1()
                                                .border_color(now_border)
                                                .text_size(meta_size)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(now_badge_text)
                                                .child(now_badge_label),
                                        )
                                    })
                                    .when_some(row.platform_label, |pills, platform| {
                                        pills.child(
                                            h_flex()
                                                .items_center()
                                                .gap(px(4.))
                                                .px(px(8.))
                                                .py(px(2.))
                                                .rounded_full()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(row_border)
                                                .child(
                                                    svg()
                                                        .path(
                                                            surface::LucideIcon::Video.asset_path(),
                                                        )
                                                        .size(px(11.))
                                                        .text_color(text_secondary),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(meta_size)
                                                        .text_color(text_secondary)
                                                        .child(platform),
                                                ),
                                        )
                                    }),
                            )
                        })
                }))
                .into_any_element()
        };

        v_flex()
            .flex_1()
            .min_h_0()
            .p_4()
            .gap_3()
            .rounded_lg()
            .bg(panel_bg)
            .border_1()
            .border_color(panel_border)
            .child(header)
            .child(body)
            .into_any_element()
    }
    pub(crate) fn render_agenda_list(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cal = surface::calendar_obsidian_surface();
        v_flex()
            .flex_1()
            .gap_2()
            .children(events.iter().copied().enumerate().map(|(idx, ev)| {
                let ev_id = ev.id.clone();
                let join_ev_id = ev.id.clone();
                let is_selected = selected_id == Some(ev.id.as_str());
                let border = if is_selected {
                    surface::ObsidianAccent::Champagne.color()
                } else {
                    cal.grid_border
                };
                let first_link = ev.meeting_links.first().cloned();
                let platform_badge = first_link
                    .as_ref()
                    .map(|l| platform_label(l.platform))
                    .unwrap_or(self.hub.calendar_plain_badge());
                let time_summary = format_event_time(&self.hub, ev);

                div()
                    .id(("ev-row", idx))
                    .p_3()
                    .rounded_md()
                    .bg(surface_rgba(cal.cell_bg))
                    .border_1()
                    .border_color(surface_rgba(border))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.hub.select_event(&ev_id);
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(div().text_sm().font_semibold().child(ev.title.clone()))
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .bg(surface_rgba(surface::calendar_card()))
                                            .text_xs()
                                            .text_color(surface_rgba(
                                                surface::calendar_meta().color,
                                            ))
                                            .child(platform_badge),
                                    )
                                    .when_some(first_link, |el, link| {
                                        let paint = surface::calendar_action(
                                            surface::CalendarAction::Secondary,
                                        );
                                        let mut copy = surface::calendar_body();
                                        copy.size_px = self.step_size(surface::ShellStep::Body);
                                        el.child(
                                            div()
                                                .id(("agenda-join", idx))
                                                .px_2()
                                                .py_1()
                                                .rounded_sm()
                                                .font_family(copy.family)
                                                .font_weight(FontWeight(f32::from(copy.weight)))
                                                .text_size(px(f32::from(copy.size_px)))
                                                .text_color(surface_rgba(paint.text))
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.join_meeting(&join_ev_id, cx);
                                                }))
                                                .child(self.hub.calendar_join_label(
                                                    platform_label(link.platform),
                                                )),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .font_family(cal.mono_font_family)
                            .text_xs()
                            .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                            .child(
                                self.hub
                                    .calendar_agenda_meta(&time_summary, ev.source_accounts.len()),
                            ),
                    )
            }))
    }
    fn render_today_unread(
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
                    let conversation_id = row.conversation_id.clone();
                    let badge_accent = surface_rgba(row.provider_micro_icon.accent);
                    let avatar = div()
                        .relative()
                        .w(avatar_px)
                        .h(avatar_px)
                        .flex_none()
                        .child(
                            div()
                                .w(avatar_px)
                                .h(avatar_px)
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(avatar_bg)
                                .border_1()
                                .border_color(avatar_border)
                                .font_family("Inter")
                                .text_size(meta_size)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(text_primary)
                                .child(row.initials.clone()),
                        )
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
                            let _ = this.hub.open_today_unread(&conversation_id);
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

    fn render_today_drafts_preview(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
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

    fn render_today_quick_links(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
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
                                            let _ = this.hub.remove_today_quick_link(&remove_id);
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

    fn render_today_header(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let header = self.hub.today_header(Local::now());
        let mut page_header = surface::today_page_header();
        page_header.size_px = self.step_size(surface::ShellStep::Title);
        let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
        let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
        let panel_bg = surface_rgba(surface::ObsidianElevation::Panel.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_secondary = surface_rgba(surface::ObsidianText::Secondary.color());
        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let accent_tint = surface_rgba(surface::ObsidianAccent::Tint.color());
        let accent_border = surface_rgba(surface::ObsidianAccent::Border.color());
        let agenda_icon_color = if header.agenda_count > 0 {
            accent
        } else {
            text_secondary
        };
        let unread_icon_color = if header.unread_total > 0 {
            accent
        } else {
            text_secondary
        };
        let unread_text_color = if header.unread_total > 0 {
            text_primary
        } else {
            text_secondary
        };

        h_flex()
            .id("today-executive-header")
            .w_full()
            .items_center()
            .justify_between()
            .gap_4()
            .pb(px(16.))
            .border_b_1()
            .border_color(border_subtle)
            .child(
                v_flex()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_family(page_header.family)
                            .font_weight(FontWeight(f32::from(page_header.weight)))
                            .text_size(px(f32::from(page_header.size_px)))
                            .text_color(surface_rgba(page_header.color))
                            .child(header.title),
                    )
                    .child(
                        div()
                            .font_family(page_header.family)
                            .text_size(body_size)
                            .text_color(text_secondary)
                            .child(header.date_label),
                    ),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded_full()
                            .bg(panel_bg)
                            .border_1()
                            .border_color(border_subtle)
                            .child(
                                svg()
                                    .path(surface::LucideIcon::Calendar.asset_path())
                                    .size(px(13.))
                                    .text_color(agenda_icon_color),
                            )
                            .child(
                                div()
                                    .text_size(meta_size)
                                    .text_color(text_secondary)
                                    .child(header.agenda_summary),
                            ),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded_full()
                            .bg(panel_bg)
                            .border_1()
                            .border_color(border_subtle)
                            .child(
                                svg()
                                    .path(surface::LucideIcon::MessageSquare.asset_path())
                                    .size(px(13.))
                                    .text_color(unread_icon_color),
                            )
                            .child(
                                div()
                                    .text_size(meta_size)
                                    .text_color(unread_text_color)
                                    .child(header.unread_summary),
                            ),
                    )
                    .child(
                        div()
                            .id("today-header-new-event")
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(12.))
                            .py(px(6.))
                            .rounded_md()
                            .bg(accent_tint)
                            .border_1()
                            .border_color(accent_border)
                            .text_color(accent)
                            .text_size(meta_size)
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .hover(move |s| s.bg(accent_border))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.hub.set_section(HubSection::Calendar);
                                this.open_new_event_editor(window, cx);
                                cx.notify();
                            }))
                            .child(
                                svg()
                                    .path(surface::LucideIcon::CalendarPlus.asset_path())
                                    .size(px(13.))
                                    .text_color(accent),
                            )
                            .child(div().child(header.new_event_label)),
                    ),
            )
    }

    pub(crate) fn render_today(
        &mut self,
        paints: &mut TodayPaints,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let day_header = self.render_today_header(cx);
        let arrangement = surface::today_arrangement();
        let mut main = v_flex().flex_1().min_h_0().gap_3();
        for region in arrangement.main {
            main = main.child(match region {
                surface::TodayRegion::Slot => self.render_today_slot(paints, cx).into_any_element(),
                surface::TodayRegion::Agenda => {
                    self.render_today_agenda(paints, cx).into_any_element()
                }
                surface::TodayRegion::Unread => {
                    self.render_today_unread(paints, cx).into_any_element()
                }
            });
        }
        let beside = match arrangement.beside {
            surface::TodayRegion::Unread => self.render_today_unread(paints, cx).into_any_element(),
            surface::TodayRegion::Slot => self.render_today_slot(paints, cx).into_any_element(),
            surface::TodayRegion::Agenda => self.render_today_agenda(paints, cx).into_any_element(),
        };
        let beside_column = v_flex()
            .gap_3()
            .child(beside)
            .children(self.render_today_drafts_preview(cx))
            .child(self.render_today_quick_links(cx));
        div()
            .id("today-scroll")
            .flex_1()
            .h_full()
            .w_full()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                h_flex()
                    .w_full()
                    .justify_center()
                    .px(px(24.))
                    .py(px(20.))
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(px(1080.))
                            .gap(px(20.))
                            .child(day_header)
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_start()
                                    .gap(px(20.))
                                    .child(main)
                                    .child(beside_column),
                            ),
                    ),
            )
    }

    fn section_page_header(&self) -> impl IntoElement {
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

    fn today_actions(&self) -> Vec<surface::TodayAction> {
        use surface::TodayAction::{CommitOrEnter, Other};
        let mut actions = vec![Other, Other];
        match self.hub.today_slot(Local::now()) {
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
                if self.hub.compact_active_call_bar().is_some() {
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
        if let Some(ev) = self.hub.selected_event() {
            actions.push(Other);
            if !ev.meeting_links.is_empty() && self.hub.selected_event_offers_join(Local::now()) {
                actions.push(CommitOrEnter);
            }
            if !ev.read_only {
                actions.extend([Other, Other, Other, Other]);
            }
        }
        if self.hub.today_unread_column().show_all_chats {
            actions.push(Other);
        }
        actions
    }

    fn today_role_button<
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

    pub(crate) fn render_center(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.hub.calendar_view();
        let events = self.hub.events_for_active_view();
        let selected_id = self.hub.selected_event().map(|ev| ev.id.clone());
        let sync_errors = self.hub.last_sync_errors().to_vec();
        let period_label = self.hub.calendar_period_label(self.hub.anchor_date());
        let on_today = self.hub.section() == HubSection::Today;
        let mut today_paints = on_today
            .then(|| TodayPaints::from_actions(&self.today_actions(), self.front_surface()));
        let new_event_paint = today_paints.as_mut().map(|paints| paints.take());
        let sync_paint = today_paints.as_mut().map(|paints| paints.take());
        let on_calendar = self.hub.section() == HubSection::Calendar;
        let empty_connect = on_calendar
            && !self.editor_open
            && events.is_empty()
            && self.hub.config().calendar_sources.is_empty();
        let new_event_role = if on_calendar && !self.editor_open && !empty_connect {
            surface::CalendarAction::CommitOrEnter
        } else {
            surface::CalendarAction::Secondary
        };
        let connect_role = if empty_connect {
            surface::CalendarAction::CommitOrEnter
        } else {
            surface::CalendarAction::Secondary
        };
        let paints: Vec<surface::ActionPaint> = surface::calendar_front_actions(&[
            surface::CalendarAction::Secondary,
            surface::CalendarAction::Secondary,
            surface::CalendarAction::Secondary,
            new_event_role,
            surface::CalendarAction::Secondary,
            connect_role,
        ])
        .into_iter()
        .map(|paint| {
            let (fill, text) =
                surface::section_button(self.front_surface(), paint.fill, paint.text);
            surface::ActionPaint { fill, text }
        })
        .collect();
        let mut page_header = surface::calendar_page_header();
        page_header.size_px = self.step_size(surface::ShellStep::Title);
        let mut meta = surface::calendar_meta();
        meta.size_px = self.step_size(surface::ShellStep::Meta);

        let header = h_flex()
            .items_center()
            .justify_between()
            .pb_3()
            .border_b_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(if on_calendar {
                        div()
                            .font_family(page_header.family)
                            .font_weight(FontWeight(f32::from(page_header.weight)))
                            .text_size(px(f32::from(page_header.size_px)))
                            .text_color(surface_rgba(page_header.color))
                            .child(self.hub.section_heading())
                            .into_any_element()
                    } else {
                        self.section_page_header().into_any_element()
                    })
                    .when(on_calendar, |el| {
                        el.child(self.calendar_action_control(
                            "btn-prev-period",
                            "◀",
                            paints[0],
                            |this, _, _| this.hub.step_period(-1),
                            cx,
                        ))
                        .child(self.calendar_action_control(
                            "btn-today",
                            self.hub.calendar_jump_today(),
                            paints[1],
                            |this, _, _| this.hub.jump_today(Local::now()),
                            cx,
                        ))
                        .child(self.calendar_action_control(
                            "btn-next-period",
                            "▶",
                            paints[2],
                            |this, _, _| this.hub.step_period(1),
                            cx,
                        ))
                        .child(
                            div()
                                .font_family(meta.family)
                                .font_weight(FontWeight(f32::from(meta.weight)))
                                .text_size(px(f32::from(meta.size_px)))
                                .text_color(surface_rgba(meta.color))
                                .child(period_label),
                        )
                    }),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(if on_calendar {
                        self.calendar_action_control(
                            "btn-new-event",
                            self.hub.calendar_new_event(),
                            paints[3],
                            |this, window, cx| {
                                this.hub.set_section(HubSection::Calendar);
                                this.open_new_event_editor(window, cx);
                            },
                            cx,
                        )
                        .into_any_element()
                    } else {
                        match new_event_paint {
                            Some(paint) => self
                                .today_role_button(
                                    "btn-new-event",
                                    self.hub.calendar_new_event(),
                                    paint,
                                    |this, window, cx| {
                                        this.hub.set_section(HubSection::Calendar);
                                        this.open_new_event_editor(window, cx);
                                    },
                                    cx,
                                )
                                .into_any_element(),
                            None => Self::pill_button(
                                "btn-new-event",
                                self.hub.calendar_new_event(),
                                true,
                                |this, window, cx| {
                                    this.hub.set_section(HubSection::Calendar);
                                    this.open_new_event_editor(window, cx);
                                },
                                cx,
                            )
                            .into_any_element(),
                        }
                    })
                    .child(if on_calendar {
                        self.calendar_action_control(
                            "btn-sync-now",
                            if self.sync_in_flight {
                                self.hub.calendar_sync_busy()
                            } else {
                                self.hub.calendar_sync_idle()
                            },
                            paints[4],
                            |this, _, cx| this.trigger_sync(cx),
                            cx,
                        )
                        .into_any_element()
                    } else {
                        match sync_paint {
                            Some(paint) => self
                                .today_role_button(
                                    "btn-sync-now",
                                    if self.sync_in_flight {
                                        self.hub.calendar_sync_busy()
                                    } else {
                                        self.hub.calendar_sync_idle()
                                    },
                                    paint,
                                    |this, _, cx| this.trigger_sync(cx),
                                    cx,
                                )
                                .into_any_element(),
                            None => Self::pill_button(
                                "btn-sync-now",
                                if self.sync_in_flight {
                                    self.hub.calendar_sync_busy()
                                } else {
                                    self.hub.calendar_sync_idle()
                                },
                                false,
                                |this, _, cx| this.trigger_sync(cx),
                                cx,
                            )
                            .into_any_element(),
                        }
                    })
                    .when(self.hub.shows_calendar_view_controls(), |row| {
                        row.child(self.calendar_view_control(
                            "view-day",
                            self.hub.calendar_view_day(),
                            view == CalendarView::Day,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Day),
                            cx,
                        ))
                        .child(self.calendar_view_control(
                            "view-week",
                            self.hub.calendar_view_week(),
                            view == CalendarView::Week,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Week),
                            cx,
                        ))
                        .child(self.calendar_view_control(
                            "view-month",
                            self.hub.calendar_view_month(),
                            view == CalendarView::Month,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Month),
                            cx,
                        ))
                        .child(self.calendar_view_control(
                            "view-agenda",
                            self.hub.calendar_view_agenda(),
                            view == CalendarView::Agenda,
                            |this, _, _| this.hub.set_calendar_view(CalendarView::Agenda),
                            cx,
                        ))
                    }),
            );

        let body = match self.hub.section() {
            HubSection::Today => self
                .render_today(today_paints.as_mut().expect("Today paints"), cx)
                .into_any_element(),
            HubSection::Calendar => {
                if self.editor_open {
                    self.render_event_editor(cx).into_any_element()
                } else if empty_connect {
                    let mut body = surface::calendar_body();
                    body.size_px = self.step_size(surface::ShellStep::Body);
                    let mut hint = surface::calendar_meta();
                    hint.size_px = self.step_size(surface::ShellStep::Meta);
                    v_flex()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .p_6()
                        .rounded_lg()
                        .bg(surface_rgba(surface::calendar_card()))
                        .border_1()
                        .border_color(surface_rgba(surface::ObsidianBorder::Default.color()))
                        .child(
                            div()
                                .font_family(body.family)
                                .font_weight(FontWeight(f32::from(body.weight)))
                                .text_size(px(f32::from(body.size_px)))
                                .text_color(surface_rgba(body.color))
                                .child(self.hub.calendar_empty_title()),
                        )
                        .child(
                            div()
                                .font_family(hint.family)
                                .font_weight(FontWeight(f32::from(hint.weight)))
                                .text_size(px(f32::from(hint.size_px)))
                                .text_color(surface_rgba(hint.color))
                                .child(self.hub.calendar_empty_hint()),
                        )
                        .child(self.calendar_action_control(
                            "empty-go-settings",
                            self.hub.calendar_connect(),
                            paints[5],
                            |this, _, _| this.hub.set_section(HubSection::Settings),
                            cx,
                        ))
                        .into_any_element()
                } else {
                    match view {
                        CalendarView::Day => self
                            .render_day_columns(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Week => self
                            .render_week_grid(selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Month => self
                            .render_month_grid(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Agenda => self
                            .render_agenda_list(&events, selected_id.as_deref(), cx)
                            .into_any_element(),
                    }
                }
            }
            HubSection::Settings => self.render_settings(cx).into_any_element(),
            HubSection::Chats => self.render_chats(cx).into_any_element(),
            HubSection::Groups => self.render_chats(cx).into_any_element(),
            HubSection::Channels => self.render_chats(cx).into_any_element(),
            HubSection::Personen => self.render_personen(cx).into_any_element(),
            HubSection::Calls => self.render_calls(cx).into_any_element(),
            HubSection::Drafts => self.render_drafts(cx).into_any_element(),
        };

        if let Some(paints) = today_paints {
            paints.finish();
        }

        let active_stage = self.hub.stage_bar().cloned();
        let active_reminder = self.hub.reminder_banner().cloned();
        let stage_status = self.stage_status.clone();
        let show_call_banner = self.hub.call_bar().is_some();

        let flush_section = matches!(
            self.hub.section(),
            HubSection::Today
                | HubSection::Chats
                | HubSection::Groups
                | HubSection::Channels
                | HubSection::Personen
                | HubSection::Calls
                | HubSection::Settings
                | HubSection::Drafts
        );
        let flush_calendar = on_calendar && !self.editor_open;
        let mut root = v_flex().flex_1().h_full().min_h_0().min_w_0();
        if flush_calendar {
            root = root.child(div().px(px(18.)).pt(px(10.)).child(header));
        } else if !flush_section {
            root = root.p_5().gap_4().child(header);
        }
        root.when(show_call_banner, |el| el.child(self.render_call_banner(cx)))
            .when_some(active_stage, |el, stage| {
                let elapsed = Utc::now()
                    .timestamp()
                    .saturating_sub(stage.started_epoch_secs);
                let timer_str = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
                let mute_label = self.hub.meeting_stage_mute_label();
                let status_line = stage_status.clone();
                let mut face = surface::shell_chrome(surface::ShellChrome::StageBar);
                face.title.size_px = self.step_size(surface::ShellStep::Title);
                face.body.size_px = self.step_size(surface::ShellStep::Body);
                face.meta.size_px = self.step_size(surface::ShellStep::Meta);
                let front = self.front_surface();
                let text_button = surface::chrome_commit(
                    surface::ShellChrome::StageBar,
                    front,
                    surface::Commit::Absent,
                    false,
                )
                .unwrap_or(face.button);
                let warning = surface::chrome_status(
                    surface::ShellChrome::StageBar,
                    surface::StatusRole::Warning,
                );
                let provider_page = surface::meeting_stage_surface();
                let _provider_page = provider_page.provider_page;
                el.child(
                    h_flex()
                        .p_3()
                        .rounded_md()
                        .bg(surface_rgba(face.card))
                        .when_some(provider_page.hub_card, |bar, card| {
                            bar.bg(surface_rgba(card))
                        })
                        .border_1()
                        .border_color(surface_rgba(face.meta.color))
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .font_family(face.meta.family)
                                        .font_weight(FontWeight(f32::from(face.meta.weight)))
                                        .text_size(px(f32::from(face.meta.size_px)))
                                        .text_color(surface_rgba(face.meta.color))
                                        .child(format!(
                                            "{} · {} · {timer_str}",
                                            self.hub.meeting_stage_live_label(),
                                            platform_label(stage.link.platform)
                                        )),
                                )
                                .child(
                                    div()
                                        .font_family(face.body.family)
                                        .font_weight(FontWeight(f32::from(face.body.weight)))
                                        .text_size(px(f32::from(face.body.size_px)))
                                        .text_color(surface_rgba(face.body.color))
                                        .child(stage.title),
                                )
                                .when(self.hub.incoming_call_on_meeting_stage(), |row| {
                                    row.child(
                                        div()
                                            .font_family(face.body.family)
                                            .font_weight(FontWeight(f32::from(face.body.weight)))
                                            .text_size(px(f32::from(face.body.size_px)))
                                            .text_color(surface_rgba(warning.color))
                                            .when_some(
                                                warning.button_background,
                                                |line, background| {
                                                    line.bg(surface_rgba(background))
                                                },
                                            )
                                            .child(self.hub.meeting_stage_incoming_call_label()),
                                    )
                                })
                                .when_some(status_line, |el, msg| {
                                    el.child(
                                        div()
                                            .font_family(face.meta.family)
                                            .font_weight(FontWeight(f32::from(face.meta.weight)))
                                            .text_size(px(f32::from(face.meta.size_px)))
                                            .text_color(surface_rgba(face.meta.color))
                                            .child(msg),
                                    )
                                }),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .child({
                                    let muted = stage.muted;
                                    let paint = if muted {
                                        surface::navigation(surface::NavigationState::Active)
                                    } else {
                                        surface::NavigationPaint {
                                            background: text_button.fill,
                                            text: text_button.text,
                                        }
                                    };
                                    div()
                                        .id("stage-mute")
                                        .px_3()
                                        .py_2()
                                        .rounded_md()
                                        .font_family(face.body.family)
                                        .font_weight(FontWeight(f32::from(face.body.weight)))
                                        .text_size(px(f32::from(face.body.size_px)))
                                        .text_color(surface_rgba(paint.text))
                                        .when_some(paint.background, |button, background| {
                                            button.bg(surface_rgba(background))
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_stage_mute(cx);
                                            cx.notify();
                                        }))
                                        .child(mute_label)
                                })
                                .child(
                                    div()
                                        .id("stage-leave")
                                        .px_3()
                                        .py_2()
                                        .rounded_md()
                                        .font_family(face.body.family)
                                        .font_weight(FontWeight(f32::from(face.body.weight)))
                                        .text_size(px(f32::from(face.body.size_px)))
                                        .text_color(surface_rgba(text_button.text))
                                        .when_some(text_button.fill, |button, fill| {
                                            button.bg(surface_rgba(fill))
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.leave_stage(cx);
                                            cx.notify();
                                        }))
                                        .child(self.hub.meeting_stage_leave_label()),
                                ),
                        ),
                )
            })
            .when_some(active_reminder, |el, rem| {
                let rem_join_id = rem.event_id.clone();
                let rem_dismiss_id = rem.event_id.clone();
                let rem_has_link = rem.primary_link.is_some();
                let mins = (rem.seconds_until_start.max(0) + 59) / 60;
                let platform = rem
                    .primary_link
                    .as_ref()
                    .map(|link| platform_label(link.platform));
                let mut face = surface::shell_chrome(surface::ShellChrome::ReminderBanner);
                face.title.size_px = self.step_size(surface::ShellStep::Title);
                face.body.size_px = self.step_size(surface::ShellStep::Body);
                face.meta.size_px = self.step_size(surface::ShellStep::Meta);
                let warning = surface::chrome_status(
                    surface::ShellChrome::ReminderBanner,
                    surface::StatusRole::Warning,
                );
                let commit = if rem_has_link {
                    surface::Commit::Present
                } else {
                    surface::Commit::Absent
                };
                let section_has_commit = match self.hub.section() {
                    HubSection::Today
                    | HubSection::Calendar
                    | HubSection::Chats
                    | HubSection::Groups
                    | HubSection::Channels
                    | HubSection::Personen
                    | HubSection::Calls
                    | HubSection::Drafts
                    | HubSection::Settings => true,
                };
                let join = surface::chrome_commit(
                    surface::ShellChrome::ReminderBanner,
                    self.front_surface(),
                    commit,
                    section_has_commit,
                )
                .unwrap_or(face.button);
                el.child(
                    h_flex()
                        .p_3()
                        .rounded_md()
                        .bg(surface_rgba(face.card))
                        .border_1()
                        .border_color(surface_rgba(warning.color))
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .font_family(face.body.family)
                                .font_weight(FontWeight(f32::from(face.body.weight)))
                                .text_size(px(f32::from(face.body.size_px)))
                                .text_color(surface_rgba(warning.color))
                                .when_some(warning.button_background, |line, background| {
                                    line.bg(surface_rgba(background))
                                })
                                .child(self.hub.calendar_reminder_line(&rem.title, mins, platform)),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .when(rem_has_link, |el| {
                                    let join_fill = join.fill;
                                    let join_text = join.text;
                                    el.child(
                                        div()
                                            .id("rem-join")
                                            .px_3()
                                            .py_2()
                                            .rounded_md()
                                            .font_family(face.body.family)
                                            .font_weight(FontWeight(f32::from(face.body.weight)))
                                            .text_size(px(f32::from(face.body.size_px)))
                                            .text_color(surface_rgba(join_text))
                                            .when_some(join_fill, |button, fill| {
                                                button.bg(surface_rgba(fill))
                                            })
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.join_meeting(&rem_join_id, cx);
                                                cx.notify();
                                            }))
                                            .child(self.hub.calendar_join_now()),
                                    )
                                })
                                .child(
                                    div()
                                        .id("rem-dismiss")
                                        .px_1()
                                        .py_1()
                                        .font_family(face.body.family)
                                        .font_weight(FontWeight(f32::from(face.body.weight)))
                                        .text_size(px(f32::from(face.body.size_px)))
                                        .text_color(surface_rgba(face.button.text))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, _| {
                                            this.hub.dismiss_reminder(&rem_dismiss_id);
                                        }))
                                        .child(self.hub.calendar_dismiss()),
                                ),
                        ),
                )
            })
            .when_some(
                self.stage_status
                    .clone()
                    .filter(|_| self.hub.active_stage().is_none()),
                |el, err_msg| {
                    let error = surface::chrome_status(
                        surface::ShellChrome::StageBar,
                        surface::StatusRole::Error,
                    );
                    let mut face = surface::shell_chrome(surface::ShellChrome::StageBar);
                    face.meta.size_px = self.step_size(surface::ShellStep::Meta);
                    el.child(
                        div()
                            .p_2()
                            .rounded_md()
                            .font_family(face.meta.family)
                            .font_weight(FontWeight(f32::from(face.meta.weight)))
                            .text_size(px(f32::from(face.meta.size_px)))
                            .text_color(surface_rgba(error.color))
                            .when_some(error.button_background, |line, background| {
                                line.bg(surface_rgba(background))
                            })
                            .child(self.hub.visible_notice(&err_msg)),
                    )
                },
            )
            .when(!sync_errors.is_empty(), |el| {
                let msg = sync_errors
                    .iter()
                    .map(|e| {
                        format!(
                            "{}: {}",
                            e.source_name,
                            self.hub.settings_shown_message(&e.message)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" | ");
                let error = surface::chrome_status(
                    surface::ShellChrome::ReminderBanner,
                    surface::StatusRole::Error,
                );
                let mut face = surface::shell_chrome(surface::ShellChrome::ReminderBanner);
                face.meta.size_px = self.step_size(surface::ShellStep::Meta);
                el.child(
                    div()
                        .p_2()
                        .rounded_md()
                        .font_family(face.meta.family)
                        .font_weight(FontWeight(f32::from(face.meta.weight)))
                        .text_size(px(f32::from(face.meta.size_px)))
                        .text_color(surface_rgba(error.color))
                        .when_some(error.button_background, |line, background| {
                            line.bg(surface_rgba(background))
                        })
                        .child(self.hub.calendar_sync_notice(&msg)),
                )
            })
            .child(v_flex().flex_1().h_full().min_h_0().min_w_0().child(body))
    }
    fn render_today_inspector(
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
    fn inspector_details(
        &self,
        mut paints: Option<&mut TodayPaints>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let conflicts = self.hub.selected_event_conflicts();
        let offers_join = self.hub.selected_event_offers_join(Local::now());
        match self.hub.selected_event() {
            Some(ev) => {
                let sources = ev
                    .source_accounts
                    .iter()
                    .map(|a| {
                        let ctx = self
                            .hub
                            .config()
                            .accounts
                            .iter()
                            .find(|cfg| &cfg.id == a)
                            .map(|cfg| match cfg.context {
                                ContextKind::Work => self.hub.calendar_context_work(),
                                ContextKind::Personal => self.hub.calendar_context_personal(),
                            })
                            .unwrap_or(self.hub.calendar_context_unknown());
                        format!("{} ({ctx})", a.0)
                    })
                    .collect::<Vec<_>>()
                    .join(", ");

                let current_rsvp = ev.rsvp_status;
                let conflict_names = conflicts
                    .iter()
                    .map(|c| c.title.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");

                let ev_join_id = ev.id.clone();
                let first_link = ev.meeting_links.first().cloned();
                let show_babelfish = self.hub.event_babelfish_actions_visible();
                let on_today = paints.is_some();
                let body_size = px(f32::from(self.step_size(surface::ShellStep::Body)));
                let meta_size = px(f32::from(self.step_size(surface::ShellStep::Meta)));
                let join_paint = paints.as_mut().and_then(|paints| {
                    (first_link.is_some() && offers_join).then(|| paints.take())
                });
                let edit_paints = paints.as_mut().and_then(|paints| {
                    (!ev.read_only)
                        .then(|| (paints.take(), paints.take(), paints.take(), paints.take()))
                });

                v_flex()
                    .gap_3()
                    .child(if on_today {
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(body_size)
                            .text_color(surface_rgba(surface::ObsidianText::Primary.color()))
                            .child(ev.title.clone())
                            .into_any_element()
                    } else {
                        div()
                            .text_base()
                            .font_bold()
                            .text_color(surface_rgba(
                                surface::shell_type(surface::ShellStep::Title).color,
                            ))
                            .child(ev.title.clone())
                            .into_any_element()
                    })
                    .when(show_babelfish, |el| {
                        el.child(
                            h_flex()
                                .id("babelfish-event-actions")
                                .gap_2()
                                .child(Self::pill_button(
                                    "event-babelfish-summary",
                                    self.hub.calendar_summarize(),
                                    false,
                                    |this, _, cx| {
                                        match crate::babelfish::babelfish_ui_outcome(
                                            this.hub.summarize_selected_event(),
                                        ) {
                                            crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                this.stage_status = None;
                                                this.hub.select_draft(Some(&draft_id));
                                                this.hub.set_section(HubSection::Drafts);
                                            }
                                            crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                this.stage_status = Some(this.hub.settings_shown_message(&message));
                                            }
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .child(Self::pill_button(
                                    "event-babelfish-translate",
                                    self.hub.calendar_translate(),
                                    false,
                                    |this, _, cx| {
                                        match crate::babelfish::babelfish_ui_outcome(
                                            this.hub.translate_selected_event(None),
                                        ) {
                                            crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                                                this.stage_status = None;
                                                this.hub.select_draft(Some(&draft_id));
                                                this.hub.set_section(HubSection::Drafts);
                                            }
                                            crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                                                this.stage_status = Some(this.hub.settings_shown_message(&message));
                                            }
                                        }
                                        cx.notify();
                                    },
                                    cx,
                                )),
                        )
                    })
                    .child(if on_today {
                        inter_line(
                            surface::TypeStep::Meta, self.step_size(surface::ShellStep::Meta),
                            format_event_time(&self.hub, ev),
                        )
                        .into_any_element()
                    } else {
                        div()
                            .text_xs()
                            .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                            .child(format_event_time(&self.hub, ev))
                            .into_any_element()
                    })
                    .when_some(first_link, |el, link| {
                        let join_id = ev_join_id.clone();
                        el.child(
                            v_flex()
                                .gap_1()
                                .when(offers_join, |col| {
                                    let on_calendar =
                                        self.hub.section() == HubSection::Calendar;
                                    col.child(if on_calendar {
                                        self.calendar_action_control(
                                            "insp-join",
                                            self.hub.calendar_join_label(platform_label(
                                                link.platform,
                                            )),
                                            surface::calendar_action(
                                                surface::CalendarAction::Secondary,
                                            ),
                                            move |this, _, cx| this.join_meeting(&join_id, cx),
                                            cx,
                                        )
                                        .into_any_element()
                                    } else {
                                        match join_paint {
                                            Some(paint) => {
                                                let join_id = join_id.clone();
                                                let join_bg = paint
                                                    .fill
                                                    .map(surface_rgba)
                                                    .unwrap_or_else(|| {
                                                        surface_rgba(
                                                            surface::ObsidianAccent::Champagne
                                                                .color(),
                                                        )
                                                    });
                                                let join_text = if paint.fill.is_some() {
                                                    surface_rgba(paint.text)
                                                } else {
                                                    surface_rgba(
                                                        surface::ObsidianAccent::OnChampagne
                                                            .color(),
                                                    )
                                                };
                                                let champagne_hover = surface_rgba(
                                                    surface::ObsidianAccent::ChampagneHover.color(),
                                                );
                                                h_flex()
                                                    .child(
                                                        h_flex()
                                                            .id("insp-join")
                                                            .items_center()
                                                            .gap(px(6.))
                                                            .px(px(14.))
                                                            .py(px(8.))
                                                            .rounded_md()
                                                            .bg(join_bg)
                                                            .text_color(join_text)
                                                            .text_size(body_size)
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .cursor_pointer()
                                                            .hover(move |s| s.bg(champagne_hover))
                                                            .on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    cx.stop_propagation();
                                                                    this.join_meeting(&join_id, cx);
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(
                                                                svg()
                                                                    .path(
                                                                        surface::LucideIcon::Video
                                                                            .asset_path(),
                                                                    )
                                                                    .size(px(14.))
                                                                    .text_color(join_text),
                                                            )
                                                            .child(
                                                                div().child(
                                                                    self.hub.calendar_join_label(
                                                                        platform_label(
                                                                            link.platform,
                                                                        ),
                                                                    ),
                                                                ),
                                                            ),
                                                    )
                                                    .into_any_element()
                                            }
                                            None => {
                                                let join_id = join_id.clone();
                                                Self::pill_button(
                                                    "insp-join",
                                                    self.hub.calendar_join_label(platform_label(
                                                        link.platform,
                                                    )),
                                                    true,
                                                    move |this, _, cx| {
                                                        this.join_meeting(&join_id, cx)
                                                    },
                                                    cx,
                                                )
                                                .into_any_element()
                                            }
                                        }
                                    })
                                })
                                .child(if on_today {
                                    inter_line(surface::TypeStep::Meta, self.step_size(surface::ShellStep::Meta), link.url.clone())
                                        .into_any_element()
                                } else if self.hub.section() == HubSection::Calendar {
                                    let mut meta = surface::calendar_meta();
                                    meta.size_px = self.step_size(surface::ShellStep::Meta);
                                    div()
                                        .font_family(meta.family)
                                        .text_size(px(f32::from(meta.size_px)))
                                        .text_color(surface_rgba(meta.color))
                                        .child(link.url.clone())
                                        .into_any_element()
                                } else {
                                    div()
                                        .text_xs()
                                        .text_color(surface_rgba(surface::ChromeRole::Muted.color()))
                                        .child(link.url.clone())
                                        .into_any_element()
                                }),
                        )
                    })
                    .when(!conflicts.is_empty(), |el| {
                        let warn = surface::status_banner_paint(surface::StatusRole::Warning);
                        el.child(
                            div()
                                .p_2()
                                .rounded_md()
                                .bg(surface_rgba(warn.background))
                                .border_1()
                                .border_color(surface_rgba(warn.border))
                                .text_xs()
                                .text_color(surface_rgba(warn.text))
                                .child(self.hub.calendar_conflict_line(&conflict_names)),
                        )
                    })
                    .child(div().text_xs().child(self.hub.calendar_sources_line(&sources)))
                    .child(div().text_xs().child(if ev.read_only {
                        self.hub.calendar_status_read_only()
                    } else {
                        self.hub.calendar_status_writable()
                    }))
                    .when(!ev.read_only, |el| {
                        el.child(match edit_paints {
                            Some((_yes, _maybe, _no, edit)) => {
                                let agenda_surface = surface::today_agenda_surface();
                                let panel_bg = surface_rgba(agenda_surface.panel_bg);
                                let hover_bg = surface_rgba(agenda_surface.row_hover_bg);
                                let border_subtle = surface_rgba(agenda_surface.row_border);
                                let border_default =
                                    surface_rgba(surface::ObsidianBorder::Default.color());
                                let active_bg =
                                    surface_rgba(surface::ObsidianAccent::Tint.color());
                                let active_border =
                                    surface_rgba(surface::ObsidianAccent::Border.color());
                                let active_text =
                                    surface_rgba(surface::ObsidianAccent::Champagne.color());
                                let inactive_text =
                                    surface_rgba(surface::ObsidianText::Secondary.color());
                                let edit_text = surface_rgba(edit.text);
                                let rsvp_pill = |id: &'static str,
                                                 label: &'static str,
                                                 status: RsvpStatus,
                                                 cx: &mut Context<Self>| {
                                    let active = current_rsvp == Some(status);
                                    div()
                                        .id(id)
                                        .px(px(10.))
                                        .py(px(5.))
                                        .rounded_sm()
                                        .text_size(meta_size)
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(if active { active_text } else { inactive_text })
                                        .when(active, |pill| {
                                            pill.bg(active_bg)
                                                .border_1()
                                                .border_color(active_border)
                                        })
                                        .when(!active, |pill| {
                                            pill.hover(move |s| s.bg(hover_bg))
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            let _ = this.hub.rsvp_selected_event(status);
                                            cx.notify();
                                        }))
                                        .child(label)
                                };
                                v_flex()
                                    .gap_2()
                                    .child(inter_line(
                                        surface::TypeStep::Meta,
                                        self.step_size(surface::ShellStep::Meta),
                                        self.hub.calendar_rsvp(),
                                    ))
                                    .child(
                                        h_flex().child(
                                            h_flex()
                                                .p(px(2.))
                                                .gap(px(2.))
                                                .rounded_md()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_subtle)
                                                .child(rsvp_pill(
                                                    "rsvp-yes",
                                                    self.hub.calendar_rsvp_yes(),
                                                    RsvpStatus::Accepted,
                                                    cx,
                                                ))
                                                .child(rsvp_pill(
                                                    "rsvp-maybe",
                                                    self.hub.calendar_rsvp_maybe(),
                                                    RsvpStatus::Tentative,
                                                    cx,
                                                ))
                                                .child(rsvp_pill(
                                                    "rsvp-no",
                                                    self.hub.calendar_rsvp_no(),
                                                    RsvpStatus::Declined,
                                                    cx,
                                                )),
                                        ),
                                    )
                                    .child(
                                        h_flex().child(
                                            div()
                                                .id("insp-edit")
                                                .px(px(10.))
                                                .py(px(5.))
                                                .rounded_md()
                                                .bg(panel_bg)
                                                .border_1()
                                                .border_color(border_default)
                                                .text_size(meta_size)
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(edit_text)
                                                .cursor_pointer()
                                                .hover(move |s| s.bg(hover_bg))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    cx.stop_propagation();
                                                    this.open_edit_event_editor(window, cx);
                                                    this.hub.set_section(HubSection::Calendar);
                                                    cx.notify();
                                                }))
                                                .child(self.hub.calendar_editor_edit()),
                                        ),
                                    )
                                    .into_any_element()
                            }
                            None => v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(surface_rgba(
                                            surface::ObsidianText::Secondary.color(),
                                        ))
                                        .child(self.hub.calendar_rsvp()),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child(Self::pill_button(
                                            "rsvp-yes",
                                            self.hub.calendar_rsvp_yes(),
                                            current_rsvp == Some(RsvpStatus::Accepted),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Accepted);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            "rsvp-maybe",
                                            self.hub.calendar_rsvp_maybe(),
                                            current_rsvp == Some(RsvpStatus::Tentative),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Tentative);
                                            },
                                            cx,
                                        ))
                                        .child(Self::pill_button(
                                            "rsvp-no",
                                            self.hub.calendar_rsvp_no(),
                                            current_rsvp == Some(RsvpStatus::Declined),
                                            |this, _, _| {
                                                let _ = this
                                                    .hub
                                                    .rsvp_selected_event(RsvpStatus::Declined);
                                            },
                                            cx,
                                        )),
                                )
                                .child(Self::pill_button(
                                    "insp-edit",
                                    self.hub.calendar_editor_edit(),
                                    false,
                                    |this, window, cx| {
                                        this.open_edit_event_editor(window, cx);
                                        this.hub.set_section(HubSection::Calendar);
                                    },
                                    cx,
                                ))
                                .into_any_element(),
                        })
                    })
                    .child(div().text_xs().child(
                        self.hub.calendar_ical_line(ev.ical_uid.as_deref().unwrap_or("—")),
                    ))
                    .when_some(ev.location.clone(), |el, loc| {
                        el.child(div().text_xs().child(self.hub.calendar_location_line(&loc)))
                    })
                    .into_any_element()
            }
            None => div()
                .text_xs()
                .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                .child(self.hub.calendar_select_prompt())
                .into_any_element(),
        }
    }
    pub(crate) fn render_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let inspector_w = surface::shell_geometry_px(surface::shell_geometry().inspector_width_px);
        v_flex()
            .w(inspector_w)
            .flex_none()
            .h_full()
            .bg(surface_rgba(surface::ObsidianElevation::Panel.color()))
            .border_l_1()
            .border_color(surface_rgba(surface::ObsidianBorder::Subtle.color()))
            .p_4()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                    .child(self.hub.calendar_inspector()),
            )
            .child(self.inspector_details(None, cx))
    }
}
