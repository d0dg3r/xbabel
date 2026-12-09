use super::*;

impl XbabelHubView {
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
                                    .child(self.hub.calendar_rail_month_title()),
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
}
