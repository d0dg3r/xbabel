use super::*;

impl XbabelHubView {
    pub(crate) fn render_center(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.hub.calendar_view();
        let events = self.hub.events_for_active_view();
        let selected_id = self.hub.selected_event().map(|ev| ev.id.clone());
        let sync_errors = self.hub.last_sync_errors().to_vec();
        let period_label = self.hub.calendar_period_label(self.hub.anchor_date());
        let on_today = self.hub.section() == HubSection::Today;
        let now = Local::now();
        let mut today_paints = on_today.then(|| {
            TodayPaints::from_actions(
                &today_actions_for(&self.hub, now),
                self.front_surface(),
                now,
            )
        });
        let new_event_paint = today_paints.as_mut().map(|paints| paints.take());
        let sync_paint = today_paints.as_mut().map(|paints| paints.take());
        let on_calendar = self.hub.section() == HubSection::Calendar;
        let empty_connect =
            on_calendar && events.is_empty() && self.hub.config().calendar_sources.is_empty();
        let new_event_role = self.hub.calendar_new_event_role();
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
                        // RefreshCw with the old label as tooltip: «+ New event» stays the
                        // one filled primary action of the header.
                        self.obsidian_icon_button(
                            "btn-sync-now",
                            surface::LucideIcon::RefreshCw,
                            if self.hub.hub_sync_running() {
                                self.hub.calendar_sync_busy()
                            } else {
                                self.hub.calendar_sync_idle()
                            },
                            |this, _, cx| this.trigger_sync(cx),
                            cx,
                        )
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
                        row.child(self.calendar_view_switch(view, cx))
                    }),
            );

        let body = match self.hub.section() {
            HubSection::Today => self
                .render_today(today_paints.as_mut().expect("Today paints"), cx)
                .into_any_element(),
            HubSection::Calendar => {
                if empty_connect {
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
                    // The left column is shared: drawn here once, next to whichever view shows.
                    let view_body = match view {
                        CalendarView::Day => self
                            .render_time_grid(&[self.hub.anchor_date()], selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Week => self
                            .render_week_grid(selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Month => self
                            .render_month_grid(selected_id.as_deref(), cx)
                            .into_any_element(),
                        CalendarView::Agenda => self
                            .render_agenda_list(selected_id.as_deref(), cx)
                            .into_any_element(),
                    };
                    self.calendar_left_column(view_body, cx).into_any_element()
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
        // The header keeps its height and style while the right column shows the editor.
        let mut root = v_flex().flex_1().h_full().min_h_0().min_w_0();
        if on_calendar {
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
                                        .spoken("stage-mute", Role::Button, mute_label)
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
                                        .spoken(
                                            "stage-leave",
                                            Role::Button,
                                            self.hub.meeting_stage_leave_label(),
                                        )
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
                                            .spoken(
                                                "rem-join",
                                                Role::Button,
                                                self.hub.calendar_join_now(),
                                            )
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
                                        .spoken(
                                            "rem-dismiss",
                                            Role::Button,
                                            self.hub.calendar_dismiss(),
                                        )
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

    /// «Tag | Woche | Monat | Agenda» as one segmented control.
    fn calendar_view_switch(&self, view: CalendarView, cx: &mut Context<Self>) -> AnyElement {
        let segment = |id: &'static str, label: &'static str, value: CalendarView| Segment {
            id: id.into(),
            label: label.into(),
            active: view == value,
            on_click: Box::new(
                move |this: &mut Self, _: &mut Window, _: &mut Context<Self>| {
                    this.hub.set_calendar_view(value)
                },
            ),
        };
        self.obsidian_segmented_control(
            "calendar-view-switch",
            vec![
                segment("view-day", self.hub.calendar_view_day(), CalendarView::Day),
                segment(
                    "view-week",
                    self.hub.calendar_view_week(),
                    CalendarView::Week,
                ),
                segment(
                    "view-month",
                    self.hub.calendar_view_month(),
                    CalendarView::Month,
                ),
                segment(
                    "view-agenda",
                    self.hub.calendar_view_agenda(),
                    CalendarView::Agenda,
                ),
            ],
            cx,
        )
    }

    /// A text action of the calendar header and inspector («Heute», «+ Neuer Termin»).
    pub(super) fn calendar_action_control<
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
        let mut copy = surface::calendar_body();
        copy.size_px = self.step_size(surface::ShellStep::Body);
        let label: SharedString = label.into();
        div()
            .spoken(id, Role::Button, label.clone())
            .px_3()
            .py_2()
            .rounded_md()
            .font_family(copy.family)
            .font_weight(FontWeight(f32::from(copy.weight)))
            .text_size(px(f32::from(copy.size_px)))
            .text_color(surface_rgba(paint.text))
            .cursor_pointer()
            .when_some(paint.fill, |row, fill| row.bg(surface_rgba(fill)))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
            .child(label)
    }
}
