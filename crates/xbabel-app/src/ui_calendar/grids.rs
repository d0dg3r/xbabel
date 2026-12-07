use super::*;

impl XbabelHubView {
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
}
