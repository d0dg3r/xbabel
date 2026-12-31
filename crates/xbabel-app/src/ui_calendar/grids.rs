use super::*;

impl XbabelHubView {
    /// The month: one row per week the month touches, rows of equal height. Bars, chips and
    /// «+N more» come from `surface::month_layout` for the height a cell gets.
    pub(crate) fn render_month_grid(
        &self,
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cal = surface::calendar_obsidian_surface();
        let anchor = self.hub.anchor_date();
        let month_of = anchor.month();
        let week_col_w = px(28.);
        let row_gap_px = 4.0;
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
        let text_factor = surface::time_grid_text_factor(self.hub.hub_text_size());
        let visible = self.hub.calendar_events();

        // The rows' height is known after layout; the canvas below reports it.
        let rows_px = self.time_grid_scrolls.month_rows_px();
        let week_count = surface::month_grid(anchor).weeks.len().max(1) as f32;
        let cell_height_px = (rows_px.get() - row_gap_px * (week_count - 1.0)) / week_count;
        let month = surface::month_layout(&surface::MonthLayoutInput {
            anchor,
            events: &visible,
            zone: self.hub.hub_tz(),
            cell_height_px,
            text_factor,
        });
        let header_px = surface::MONTH_CELL_HEADER_PX * text_factor;
        let item_px = surface::MONTH_ITEM_PX * text_factor;
        let step_px = surface::MONTH_ITEM_STEP_PX * text_factor;
        let more_row = month.slots_per_cell.saturating_sub(1) as f32;

        let header_days: Vec<NaiveDate> = month
            .weeks
            .first()
            .map(|week| {
                (0..7)
                    .map(|col| week.monday + Duration::days(col))
                    .collect()
            })
            .unwrap_or_default();

        // Weekday header, then one row per week the month touches; rows share the height.
        let weekday_header = h_flex()
            .flex_none()
            .gap_1()
            .child(div().w(week_col_w).flex_none())
            .children(header_days.iter().map(|day| {
                div()
                    .flex_1()
                    .min_w(calendar_grid_column_min_w())
                    .px_2()
                    .text_xs()
                    .text_color(text_muted)
                    .child(self.hub.calendar_weekday_short(day.weekday()))
            }));

        let rows_seen = rows_px.clone();
        let rows_probe = canvas(
            move |bounds, window, _| {
                let height = f32::from(bounds.size.height);
                if (rows_seen.get() - height).abs() > 0.5 {
                    rows_seen.set(height);
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_1()
            .child(weekday_header)
            .child(
                v_flex()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .gap_1()
                    .child(rows_probe)
                    .children(month.weeks.iter().map(|week| {
                        let cells = (0..7).map(|col| {
                            let day = week.monday + Duration::days(col);
                            let in_month = day.month() == month_of;
                            v_flex()
                                .flex_1()
                                .min_w(calendar_grid_column_min_w())
                                .min_h_0()
                                .overflow_hidden()
                                .justify_start()
                                .px_2()
                                .pt(px(6.))
                                .rounded_sm()
                                .bg(surface_rgba(if in_month {
                                    cal.cell_bg
                                } else {
                                    cal.out_of_month_bg
                                }))
                                .border_1()
                                .border_color(surface_rgba(cal.grid_border))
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
                        });
                        let row_key = week.monday.num_days_from_ce() as usize * 100;
                        let items = week.items.iter().enumerate().filter_map(|(idx, item)| {
                            let ev = visible.iter().copied().find(|ev| ev.id == item.event_id)?;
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
                            let span = (item.last_column - item.first_column + 1) as f32;
                            Some(
                                div()
                                    .absolute()
                                    .top(px(header_px + item.slot_row as f32 * step_px))
                                    .left(relative(item.first_column as f32 / 7.0))
                                    .w(relative(span / 7.0))
                                    .h(px(item_px))
                                    .px(px(3.))
                                    .child(
                                        h_flex()
                                            .spoken(
                                                ("mo-ev", row_key + idx),
                                                Role::ListItem,
                                                self.hub.event_spoken(ev),
                                            )
                                            .size_full()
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
                                                    .text_xs()
                                                    .truncate()
                                                    .text_color(surface_rgba(
                                                        card_paint.title_color,
                                                    ))
                                                    .child(ev.title.clone()),
                                            ),
                                    ),
                            )
                        });
                        // «+N more» takes the cell's last slot and opens that day in the day view.
                        let mores = week
                            .more_per_day
                            .iter()
                            .enumerate()
                            .filter(|(_, more)| **more > 0);
                        let mores = mores.map(|(col, more)| {
                            let day = week.monday + Duration::days(col as i64);
                            div()
                                .spoken(
                                    ("mo-more", row_key + col),
                                    Role::Button,
                                    self.hub.calendar_month_more(*more),
                                )
                                .absolute()
                                .top(px(header_px + more_row * step_px))
                                .left(relative(col as f32 / 7.0))
                                .w(relative(1.0 / 7.0))
                                .h(px(item_px))
                                .px_2()
                                .flex()
                                .items_center()
                                .font_family(cal.mono_font_family)
                                .text_xs()
                                .text_color(text_muted)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.hub.open_day_from_month(day);
                                    cx.notify();
                                }))
                                .child(self.hub.calendar_month_more(*more))
                        });

                        h_flex()
                            .flex_1()
                            .min_h_0()
                            .items_stretch()
                            .gap_1()
                            .child(
                                div()
                                    .w(week_col_w)
                                    .flex_none()
                                    .pt_2()
                                    .font_family(cal.mono_font_family)
                                    .text_xs()
                                    .text_color(text_muted)
                                    .child(week.iso_week.to_string()),
                            )
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_w_0()
                                    .child(h_flex().size_full().children(cells))
                                    .children(items)
                                    .children(mores),
                            )
                    })),
            )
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
            .spoken(
                ("ev-row", idx),
                Role::ListItem,
                format!("{}, {}", row.title, row.time_label),
            )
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
