use super::*;

impl XbabelHubView {
    pub(super) fn render_chat_list_column(&mut self, cx: &mut Context<Self>) -> AnyElement {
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
        let on_channels = self.hub.section() == HubSection::Channels;
        let on_groups = self.hub.section() == HubSection::Groups;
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

        let list_header = self.hub.chat_list_header();
        let header_accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let text_secondary_header = surface_rgba(surface::ObsidianText::Secondary.color());
        let today_unread = surface::today_unread_surface();
        let header_pill = if list_header.unread_rows > 0 {
            (
                surface_rgba(today_unread.count_pill_bg),
                surface_rgba(today_unread.count_pill_border),
                surface_rgba(today_unread.count_pill_text),
            )
        } else {
            (
                surface_rgba(today_unread.muted_pill_bg),
                surface_rgba(today_unread.muted_pill_border),
                surface_rgba(today_unread.muted_pill_text),
            )
        };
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
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .min_w_0()
                            .child(
                                svg()
                                    .path(list_header.icon.asset_path())
                                    .size(px(15.))
                                    .flex_none()
                                    .text_color(if list_header.unread_rows > 0 {
                                        header_accent
                                    } else {
                                        text_secondary_header
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(text_primary)
                                    .truncate()
                                    .child(pane_heading),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .px(px(7.))
                                    .py(px(1.))
                                    .rounded_full()
                                    .bg(header_pill.0)
                                    .border_1()
                                    .border_color(header_pill.1)
                                    .font_family("JetBrains Mono")
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(header_pill.2)
                                    .child(list_header.unread_rows.to_string()),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .child(self.obsidian_icon_button(
                                "chat-refresh",
                                surface::LucideIcon::RefreshCw,
                                self.hub.chats_refresh_label(),
                                |this, _, _| {
                                    this.hub.retry_missing_avatars();
                                    this.hub.refresh_live_inbox_at(Local::now().hour() as u8);
                                },
                                cx,
                            ))
                            .when(
                                self.hub.conversation_list_shows_neuer_chat() && !neuer_chat,
                                |actions| {
                                    actions.child(self.obsidian_icon_button(
                                        "neuer-chat",
                                        surface::LucideIcon::Plus,
                                        self.hub.neuer_chat_label(),
                                        |this, _, _| this.hub.begin_neuer_chat(),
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
                                self.obsidian_icon_button(
                                    "chat-load-more",
                                    surface::LucideIcon::ChevronDown,
                                    label,
                                    |this, _, _| this.hub.load_more_conversations(),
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
                                            let avatar_shape = if on_groups {
                                                surface::AvatarShape::Squircle
                                            } else {
                                                surface::AvatarShape::Circle
                                            };
                                            let avatar = div()
                                                .relative()
                                                .w(avatar_px)
                                                .h(avatar_px)
                                                .flex_none()
                                                .child(obsidian_avatar(ObsidianAvatarProps {
                                                    image: row.image.as_deref(),
                                                    initials: row.initials.clone(),
                                                    shape: avatar_shape,
                                                    size: avatar_px,
                                                    text_size: px(12.),
                                                    bg_override: Some(active_bg),
                                                    border_override: Some(border_default),
                                                    text_color_override: Some(text_primary),
                                                }))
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
                                    let channel_logo = obsidian_avatar(ObsidianAvatarProps {
                                        image: row.image.as_deref(),
                                        initials: crate::ui_call_cockpit::call_participant_monogram(
                                            &row.title,
                                        ),
                                        shape: surface::AvatarShape::Squircle,
                                        size: px(28.),
                                        text_size: px(11.),
                                        bg_override: Some(active_bg),
                                        border_override: Some(border_default),
                                        text_color_override: Some(text_primary),
                                    });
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
                                                .gap(px(10.))
                                                .child(channel_logo)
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
                                                                        .text_size(px(12.5))
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        )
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
                                                                            .text_color(
                                                                                text_primary,
                                                                            )
                                                                            .child(
                                                                                unread.to_string(),
                                                                            ),
                                                                    )
                                                                }),
                                                        )
                                                        .child(
                                                            div()
                                                                .truncate()
                                                                .text_size(px(11.5))
                                                                .text_color(text_secondary)
                                                                .child(row.latest_line),
                                                        ),
                                                ),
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

        left_pane.into_any_element()
    }
}
