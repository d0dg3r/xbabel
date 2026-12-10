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
    /// The week: seven columns of the shared time grid.
    pub(crate) fn render_week_grid(
        &self,
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let columns = usize::from(surface::calendar_week_grid_days());
        let days: Vec<NaiveDate> = self
            .hub
            .calendar_stage()
            .days
            .iter()
            .take(columns)
            .map(|d| d.date)
            .collect();
        self.render_time_grid(&days, selected_id, cx)
    }

    /// The time grid for day (one column) and week (seven columns): hour axis 00–24,
    /// opening offset and cards from `surface::time_grid`.
    pub(crate) fn render_time_grid(
        &self,
        days: &[NaiveDate],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let stage = self.hub.calendar_stage();
        let visible = self.hub.visible_events();
        let today = hub_civil_today(&self.hub);
        let zone = hub_zone(&self.hub);
        let cal = surface::calendar_obsidian_surface();
        let rail = self.calendar_week_rail(&stage);
        let no_events = Vec::new();
        let events_of = |date: NaiveDate| {
            stage
                .days
                .iter()
                .find(|d| d.date == date)
                .map(|d| &d.events)
                .unwrap_or(&no_events)
        };

        // The grid scrolls inside itself; it opens once per shown range at the opening offset.
        let scroll = WEEK_GRID_SCROLL.with(|cell| cell.borrow().handle.clone());
        let viewport_px = f32::from(scroll.bounds().size.height);
        let text_factor = surface::time_grid_text_factor(self.hub.hub_text_size());
        let grid = surface::time_grid(&surface::TimeGridInput {
            days,
            events: &visible,
            zone,
            now: hub_clock_now(),
            viewport_px,
            text_factor,
        });
        seed_week_grid_scroll(
            days.first().map(|first| (*first, days.len())),
            viewport_px,
            grid.opening_offset_px,
            cx,
        );

        let hour_px = surface::time_grid_hour_px(text_factor);
        let grid_height_px = surface::time_grid_minute_y(24 * 60, text_factor);
        let time_col_w = px(56.);

        let accent = surface_rgba(surface::ObsidianAccent::Champagne.color());
        let on_accent = surface_rgba(surface::ObsidianAccent::OnChampagne.color());
        let panel_bg = surface_rgba(cal.sidebar_bg);
        let grid_border = surface_rgba(cal.grid_border);
        let text_primary = surface_rgba(surface::ObsidianText::Primary.color());
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());

        let week_header = h_flex()
            .w_full()
            .flex_none()
            .bg(panel_bg)
            .border_b_1()
            .border_color(grid_border)
            .items_stretch()
            .child(div().w(time_col_w).flex_none())
            .children(days.iter().map(|date| {
                let is_today = *date == today;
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
                            .child(self.hub.calendar_weekday_short(date.weekday())),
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
                            .child(date.format("%d").to_string()),
                    )
            }));

        let time_col = v_flex()
            .w(time_col_w)
            .flex_none()
            .h(px(grid_height_px))
            .children(grid.hour_rows.iter().map(|h| {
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

        // All-day row: bars across their day columns, at most three rows, then «+N» per day.
        // It sits outside the vertical scroll, so it stays put while the hours move.
        let columns = days.len().max(1) as f32;
        let bar_step_px = ALL_DAY_BAR_PX + ALL_DAY_BAR_GAP_PX;
        let shown_rows = grid
            .all_day
            .bars
            .iter()
            .map(|bar| bar.slot_row + 1)
            .max()
            .unwrap_or(0);
        let more_row = usize::from(grid.all_day.more_per_day.iter().any(|more| *more > 0));
        let mut all_day_items: Vec<AnyElement> = Vec::new();
        for (bar_idx, bar) in grid.all_day.bars.iter().enumerate() {
            let Some(ev) = visible.iter().copied().find(|row| row.id == bar.event_id) else {
                continue;
            };
            let color = days
                .get(bar.first_column)
                .and_then(|date| events_of(*date).iter().find(|e| e.id == ev.id))
                .map(|e| e.color_hex.clone());
            let Some(color) = color else {
                continue;
            };
            let label = if ev.all_day_date.is_some() {
                self.hub.calendar_all_day_word().to_string()
            } else {
                hub_short_time(ev, zone)
            };
            all_day_items.push(week_event_card(
                ("wk-allday-bar", bar_idx),
                WeekCardPlace {
                    top_px: ALL_DAY_BAR_GAP_PX + bar.slot_row as f32 * bar_step_px,
                    height_px: ALL_DAY_BAR_PX,
                    left: bar.first_column as f32 / columns,
                    width: (bar.last_column - bar.first_column + 1) as f32 / columns,
                    one_line: true,
                },
                ev,
                label,
                &color,
                selected_id,
                cx,
            ));
        }
        for (day_idx, more) in grid.all_day.more_per_day.iter().enumerate() {
            if *more == 0 {
                continue;
            }
            all_day_items.push(
                div()
                    .absolute()
                    .top(px(ALL_DAY_BAR_GAP_PX + shown_rows as f32 * bar_step_px))
                    .left(relative(day_idx as f32 / columns))
                    .w(relative(1.0 / columns))
                    .h(px(ALL_DAY_BAR_PX))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .font_family(cal.mono_font_family)
                    .text_size(px(10.5))
                    .text_color(text_muted)
                    .child(format!("+{more}"))
                    .into_any_element(),
            );
        }
        let all_day_rows = shown_rows + more_row;
        let all_day_row = (all_day_rows > 0).then(|| {
            h_flex()
                .id("calendar-all-day-row")
                .w_full()
                .flex_none()
                .bg(panel_bg)
                .border_b_1()
                .border_color(grid_border)
                .child(div().w(time_col_w).flex_none())
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .h(px(ALL_DAY_BAR_GAP_PX + all_day_rows as f32 * bar_step_px))
                        .children(all_day_items),
                )
        });

        let day_tracks = days.iter().enumerate().map(|(day_idx, date)| {
            let day_events = events_of(*date);
            let color_of = |id: &str| {
                day_events
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| e.color_hex.clone())
            };
            let mut positioned_events: Vec<AnyElement> = Vec::new();
            for (part_idx, part) in grid
                .parts
                .iter()
                .filter(|p| p.day_column == day_idx)
                .enumerate()
            {
                let Some(ev) = visible.iter().copied().find(|row| row.id == part.event_id) else {
                    continue;
                };
                let Some(color) = color_of(&ev.id) else {
                    continue;
                };
                let count = part.overlap_count.max(1) as f32;
                positioned_events.push(week_event_card(
                    ("wk-ev", day_idx * 100 + part_idx),
                    WeekCardPlace {
                        top_px: part.top_px,
                        height_px: part.height_px,
                        left: part.overlap_column as f32 / count,
                        width: 1.0 / count,
                        one_line: part.one_line,
                    },
                    ev,
                    hub_short_time(ev, zone),
                    &color,
                    selected_id,
                    cx,
                ));
            }

            div()
                .relative()
                .flex_1()
                .min_w_0()
                .h(px(grid_height_px))
                .border_l_1()
                .border_color(grid_border)
                .child(
                    v_flex()
                        .size_full()
                        .children(grid.hour_rows.iter().map(|_| {
                            div()
                                .w_full()
                                .h(px(hour_px))
                                .border_b_1()
                                .border_color(grid_border)
                        })),
                )
                .children(positioned_events)
        });

        let grid_scroll = div()
            .id("calendar-week-grid-scroll")
            .flex_1()
            .w_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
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
                    .when_some(grid.now_line, |canvas, now| {
                        canvas.child(
                            h_flex()
                                .id("calendar-week-now-line")
                                .absolute()
                                .left(time_col_w)
                                .right_0()
                                .top(px(now.y_px))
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
                // Header, all-day row and hours share one horizontal scroll once the
                // columns reach the ADR-0020 floor.
                div()
                    .id("calendar-time-grid-hscroll")
                    .flex_1()
                    .h_full()
                    .min_h_0()
                    .min_w_0()
                    .overflow_x_scroll()
                    .child(
                        v_flex()
                            .size_full()
                            .min_w(time_col_w + calendar_grid_column_min_w() * days.len() as f32)
                            .child(week_header)
                            .children(all_day_row)
                            .child(grid_scroll),
                    ),
            )
    }
}

/// Height of one all-day bar and the gap between its rows.
const ALL_DAY_BAR_PX: f32 = 22.0;
const ALL_DAY_BAR_GAP_PX: f32 = 2.0;

/// Where one card sits in its day track: px from the top, overlap share of the width.
struct WeekCardPlace {
    top_px: f32,
    height_px: f32,
    left: f32,
    width: f32,
    one_line: bool,
}

fn week_event_card(
    id: (&'static str, usize),
    place: WeekCardPlace,
    ev: &UnifiedEvent,
    time_label: String,
    color_hex: &str,
    selected_id: Option<&str>,
    cx: &mut Context<XbabelHubView>,
) -> AnyElement {
    let card_paint = surface::calendar_event_card(
        parse_hex_color(color_hex),
        selected_id == Some(ev.id.as_str()),
    );
    let ev_id = ev.id.clone();
    let title = div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(surface_rgba(card_paint.title_color))
        .truncate()
        .child(ev.title.clone());
    let time = div()
        .font_family(card_paint.time_font_family)
        .text_size(px(10.5))
        .text_color(surface_rgba(card_paint.time_color))
        .child(time_label);
    // Under 30 minutes: time first, then the title, on one line.
    let body = if place.one_line {
        h_flex()
            .flex_1()
            .min_w_0()
            .px(px(7.))
            .gap(px(6.))
            .items_center()
            .overflow_hidden()
            .child(time.flex_none())
            .child(title.flex_1().min_w_0().text_size(px(11.5)))
            .into_any_element()
    } else {
        v_flex()
            .flex_1()
            .min_w_0()
            .px(px(7.))
            .py(px(4.))
            .overflow_hidden()
            .child(title.text_size(px(12.)))
            .child(time)
            .into_any_element()
    };
    div()
        .absolute()
        .top(px(place.top_px))
        .left(relative(place.left))
        .w(relative(place.width))
        .h(px(place.height_px))
        .px(px(2.))
        .child(
            h_flex()
                .id(id)
                .size_full()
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
                .child(body),
        )
        .into_any_element()
}

/// Start time of a timed event on the Hub's wall clock.
fn hub_short_time(ev: &UnifiedEvent, zone: chrono_tz::Tz) -> String {
    DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&zone).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.start_epoch_secs.to_string())
}

/// Scroll state of the week grid for this session. Ticket 04 moves it into the shell.
struct WeekGridScroll {
    handle: ScrollHandle,
    /// First day and column count of the range the grid last opened for.
    opened_for: Option<(NaiveDate, usize)>,
    waiting_for_layout: bool,
}

thread_local! {
    static WEEK_GRID_SCROLL: std::cell::RefCell<WeekGridScroll> =
        std::cell::RefCell::new(WeekGridScroll {
            handle: ScrollHandle::new(),
            opened_for: None,
            waiting_for_layout: false,
        });
}

/// Scrolls a newly shown week to its opening offset. The viewport height is known only after
/// the first layout, so the first frame asks for one more render.
fn seed_week_grid_scroll(
    week: Option<(NaiveDate, usize)>,
    viewport_px: f32,
    opening_offset_px: f32,
    cx: &mut Context<XbabelHubView>,
) {
    let ask_again = WEEK_GRID_SCROLL.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.opened_for == week {
            return false;
        }
        if viewport_px <= 0.0 {
            let ask = !state.waiting_for_layout;
            state.waiting_for_layout = true;
            return ask;
        }
        state
            .handle
            .set_offset(point(px(0.), px(-opening_offset_px)));
        state.opened_for = week;
        state.waiting_for_layout = false;
        false
    });
    if ask_again {
        cx.notify();
    }
}
