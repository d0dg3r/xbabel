use super::*;

impl XbabelHubView {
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
    /// The agenda: one localized date heading per local day, then its rows. A row shows
    /// the title and time; the join action is an icon button with the platform logo.
    pub(crate) fn render_agenda_list(
        &self,
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cal = surface::calendar_obsidian_surface();
        let mut heading = surface::calendar_meta();
        heading.size_px = self.step_size(surface::ShellStep::Meta);
        let mut row_index = 0usize;
        v_flex()
            .flex_1()
            .gap_4()
            .children(self.hub.calendar_agenda().into_iter().map(|day| {
                let rows: Vec<AnyElement> = day
                    .rows
                    .into_iter()
                    .map(|row| {
                        row_index += 1;
                        self.render_agenda_row(row_index, row, selected_id, &cal, cx)
                    })
                    .collect();
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .font_family(heading.family)
                            .font_weight(FontWeight(600.))
                            .text_size(px(f32::from(heading.size_px)))
                            .text_color(surface_rgba(surface::ObsidianText::Secondary.color()))
                            .child(day.heading),
                    )
                    .children(rows)
            }))
    }

    fn render_agenda_row(
        &self,
        idx: usize,
        row: controller::AgendaRow,
        selected_id: Option<&str>,
        cal: &surface::CalendarObsidianSurface,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ev_id = row.event_id.clone();
        let join_ev_id = row.event_id.clone();
        let border = if selected_id == Some(row.event_id.as_str()) {
            surface::ObsidianAccent::Champagne.color()
        } else {
            cal.grid_border
        };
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
                    .child(
                        v_flex()
                            .gap_1()
                            .min_w_0()
                            .child(div().text_sm().font_semibold().child(row.title))
                            .child(
                                div()
                                    .font_family(cal.mono_font_family)
                                    .text_xs()
                                    .text_color(surface_rgba(
                                        surface::ObsidianText::Secondary.color(),
                                    ))
                                    .child(row.time_label),
                            ),
                    )
                    .when_some(row.join, |el, join| {
                        el.child(self.obsidian_mark_button(
                            ("agenda-join", idx),
                            surface::meeting_platform_mark(join.platform),
                            join.tooltip,
                            move |this, _, cx| {
                                cx.stop_propagation();
                                this.join_meeting(&join_ev_id, cx);
                            },
                            cx,
                        ))
                    }),
            )
            .into_any_element()
    }
}
