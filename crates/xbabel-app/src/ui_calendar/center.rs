use super::*;

impl XbabelHubView {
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
                        el.child(
                            self.obsidian_icon_button(
                                "btn-prev-period",
                                surface::calendar_step_icon(surface::CalendarStep::Previous),
                                self.hub
                                    .calendar_step_label(surface::CalendarStep::Previous),
                                |this, _, _| this.hub.step_period(-1),
                                cx,
                            ),
                        )
                        .child(self.calendar_action_control(
                            "btn-today",
                            self.hub.calendar_jump_today(),
                            paints[1],
                            |this, _, _| this.hub.jump_today(Local::now()),
                            cx,
                        ))
                        .child(self.obsidian_icon_button(
                            "btn-next-period",
                            surface::calendar_step_icon(surface::CalendarStep::Next),
                            self.hub.calendar_step_label(surface::CalendarStep::Next),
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
                            if self.hub.hub_sync_running() {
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
                                    if self.hub.hub_sync_running() {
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
                                if self.hub.hub_sync_running() {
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
                    .map(|e| format!("{}: {}", e.source_name, self.hub.sync_error_shown_line(e)))
                    .collect::<Vec<_>>()
                    .join(" | ");
                let error = surface::chrome_status(
                    surface::ShellChrome::ReminderBanner,
                    surface::StatusRole::Error,
                );
                let mut face = surface::shell_chrome(surface::ShellChrome::ReminderBanner);
                face.meta.size_px = self.step_size(surface::ShellStep::Meta);
                el.child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .p_2()
                        .rounded_md()
                        .font_family(face.meta.family)
                        .font_weight(FontWeight(f32::from(face.meta.weight)))
                        .text_size(px(f32::from(face.meta.size_px)))
                        .text_color(surface_rgba(error.color))
                        .when_some(error.button_background, |line, background| {
                            line.bg(surface_rgba(background))
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(self.hub.calendar_sync_notice(&msg)),
                        )
                        .children(self.sync_notice_sign_in_controls(cx)),
                )
            })
            .child(v_flex().flex_1().h_full().min_h_0().min_w_0().child(body))
    }
    /// One «Erneut anmelden» per expired Google **Account** in the sync notice. A click opens
    /// that **Account** in **Settings**, where the sign-in reports its result, and starts it.
    fn sync_notice_sign_in_controls(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let offers = self.hub.google_sign_in_offers();
        let label = self
            .hub
            .settings_account_action_label(SettingsAccountAction::SignInAgain);
        let paint = surface::calendar_front_actions(&[surface::CalendarAction::Secondary])
            .into_iter()
            .map(|paint| {
                let (fill, text) =
                    surface::section_button(self.front_surface(), paint.fill, paint.text);
                surface::ActionPaint { fill, text }
            })
            .next()
            .expect("one paint");
        let name_each = offers.len() > 1;
        offers
            .into_iter()
            .enumerate()
            .map(|(idx, offer)| {
                let shown = if name_each {
                    format!("{label} · {}", offer.account_name)
                } else {
                    label.to_string()
                };
                let account_id = offer.account_id;
                self.calendar_action_control(
                    ("sync-notice-sign-in", idx),
                    shown,
                    paint,
                    move |this, _, cx| {
                        this.hub.set_section(HubSection::Settings);
                        this.hub.select_settings_area(SettingsArea::Accounts);
                        this.hub.select_settings_account(account_id.clone());
                        this.sign_google_account_in_again(&account_id, cx);
                    },
                    cx,
                )
                .into_any_element()
            })
            .collect()
    }

    pub(super) fn inspector_details(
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
