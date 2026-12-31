use super::*;

/// One height for every new-chat card row: the rail copy line plus its vertical padding.
const NEUER_CHAT_ROW_HEIGHT_PX: f32 = 26.;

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
        let has_query = !self.hub.people_search().shared_text().trim().is_empty();
        div()
            .id(SharedString::from(format!("{scope}-directory-search-box")))
            .relative()
            .when(scope == "chats-list", |field| field.w_full())
            .when(scope != "chats-list", |field| field.w(px(265.)))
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
                                        .spoken(
                                            ("calls-people-hit", idx),
                                            Role::Button,
                                            format!("{title}, {subtitle}"),
                                        )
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

    pub(super) fn render_neuer_chat_hits(
        &self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let lines = self.hub.neuer_chat_card_lines();
        let card_bg = surface_rgba(surface::ObsidianElevation::Elevated.color());
        let input_bg = surface_rgba(surface::ObsidianElevation::Input.color());
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let field = h_flex()
            .items_center()
            .gap(px(6.))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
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
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.neuer_chat_input).appearance(false)),
                    ),
            )
            .child(self.obsidian_icon_button(
                "neuer-chat-close",
                surface::LucideIcon::Close,
                self.hub.neuer_chat_close_label(),
                |this, window, cx| this.close_neuer_chat_card(window, cx),
                cx,
            ));
        let mut list = v_flex()
            .id("neuer-chat")
            .mx(px(10.))
            .my(px(8.))
            .p(px(8.))
            .gap(px(4.))
            .rounded(px(8.))
            .bg(card_bg)
            .border_1()
            .border_color(border_subtle)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key.as_str() == "escape" && this.hub.on_neuer_chat_escape() {
                    this.neuer_chat_input
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(field);
        for (index, line) in lines.into_iter().enumerate() {
            list = list.child(Self::neuer_chat_card_row(index, line, cx));
        }
        list
    }

    /// «+» opens the new-chat card above the rows and puts the caret in its one field.
    pub(super) fn open_neuer_chat_card(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hub.begin_neuer_chat();
        let placeholder = self.hub.neuer_chat_placeholder();
        self.neuer_chat_input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx);
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    /// The `X` icon button: close the card and clear its query.
    fn close_neuer_chat_card(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hub.close_neuer_chat();
        self.neuer_chat_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    /// One new-chat card row. Every row has the same text step, indent and height. A **Person**
    /// without a chat route keeps that size, is dimmed, and carries the Hub's reason.
    fn neuer_chat_card_row(
        index: usize,
        line: crate::controller::NeuerChatCardLine,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let copy = surface::rail_and_filter_copy();
        let text = surface::navigation(surface::NavigationState::Inactive).text;
        let muted = surface::ObsidianText::Muted.color();
        let border_subtle = surface_rgba(surface::ObsidianBorder::Subtle.color());
        let spoken = match line.unavailable_reason {
            Some(reason) => format!("{}, {reason}", line.label),
            None => line.label.to_string(),
        };
        let mut row = h_flex()
            .spoken(("neuer-chat-row", index), Role::ListItem, spoken)
            .h(px(NEUER_CHAT_ROW_HEIGHT_PX))
            .px(px(f32::from(copy.pad_x_px)))
            .items_center()
            .gap(px(6.))
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .line_height(px(f32::from(copy.line_px)))
            .text_color(surface_rgba(text))
            .child(div().min_w_0().truncate().child(line.label));
        if let Some(reason) = line.unavailable_reason {
            return row
                .text_color(surface_rgba(muted))
                .child(div().flex_none().child(reason))
                .into_any_element();
        }
        if line.path_labels.is_empty() {
            return row
                .cursor_pointer()
                // no-role: `row` has its role and name above.
                .on_click(cx.listener(move |this, _, _, cx| {
                    let _ = this.hub.choose_neuer_chat_row(index);
                    cx.notify();
                }))
                .into_any_element();
        }
        for (path_index, label) in line.path_labels.into_iter().enumerate() {
            row = row.child(
                div()
                    .spoken(
                        SharedString::from(format!("neuer-chat-path-{index}-{path_index}")),
                        Role::Button,
                        label.clone(),
                    )
                    .flex_none()
                    .px(px(6.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(border_subtle)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let _ = this.hub.choose_neuer_chat_path(index, path_index);
                        cx.notify();
                    }))
                    .child(label),
            );
        }
        row.into_any_element()
    }

    pub(crate) fn schedule_list_filter_sync(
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

    pub(super) fn render_chat_context_inspector(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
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
                .spoken(id, Role::Button, label)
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
                    // no-role: the button around this has its role and name.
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
                        .spoken(
                            ("chat-inspector-event", idx),
                            Role::ListItem,
                            format!("{}, {}", ev.title, ev.time_label),
                        )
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
                        .spoken(
                            ("chat-inspector-mail", idx),
                            Role::ListItem,
                            format!("{}, {}", mail.subject, mail.date_label),
                        )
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
                                .spoken(
                                    "chat-inspector-close",
                                    Role::Button,
                                    self.hub.chats_inspector_close_label(),
                                )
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

    /// The calm icon empty state of the stage while no **Conversation** or **Channel** is open.
    pub(super) fn render_conversation_empty_view(&self) -> AnyElement {
        let sentence = self.hub.conversation_empty_view().unwrap_or_default();
        v_flex()
            .flex_1()
            .h_full()
            .items_center()
            .justify_center()
            .child(self.obsidian_empty_state(
                "chat-stage-empty",
                self.hub.chat_list_header().icon,
                sentence,
            ))
            .into_any_element()
    }

    /// A Summarize or Translate click: the old message goes, or the reason why nothing started
    /// shows. While a request runs the click does nothing. The result comes with
    /// [`Self::apply_babelfish_outcome`] on the tick.
    pub(super) fn start_babelfish(
        &mut self,
        start: impl FnOnce(&mut HubController) -> Result<(), xbabel_babelfish::BabelfishError>,
    ) {
        if self.hub.babelfish_busy() {
            return;
        }
        self.stage_status = start(&mut self.hub)
            .err()
            .map(|err| self.hub.settings_shown_message(&err.message));
    }

    /// A Summarize or Translate result: open the new draft, or show why it failed.
    pub(crate) fn apply_babelfish_outcome(
        &mut self,
        result: Result<xbabel_core::DraftProposal, xbabel_babelfish::BabelfishError>,
    ) {
        match crate::babelfish::babelfish_ui_outcome(result) {
            crate::babelfish::BabelfishUiOutcome::DraftCreated { draft_id } => {
                self.stage_status = self.hub.show_finished_draft(&draft_id);
            }
            crate::babelfish::BabelfishUiOutcome::Failed { message } => {
                self.stage_status = Some(self.hub.settings_shown_message(&message));
            }
        }
    }
}
