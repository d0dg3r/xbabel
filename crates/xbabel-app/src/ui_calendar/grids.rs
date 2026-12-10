use super::*;

impl XbabelHubView {
    pub(crate) fn render_month_grid(
        &self,
        events: &[&UnifiedEvent],
        selected_id: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cal = surface::calendar_obsidian_surface();
        let month = surface::month_grid(self.hub.anchor_date());
        let month_of = self.hub.anchor_date().month();
        let week_col_w = px(28.);
        let text_muted = surface_rgba(surface::ObsidianText::Muted.color());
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

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_1()
            .child(weekday_header)
            .children(month.weeks.iter().map(|week| {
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
                    .children((0..7).map(|col| {
                        let day = week.monday + Duration::days(col);
                        let in_month = day.month() == month_of;
                        let day_events: Vec<&UnifiedEvent> = events
                            .iter()
                            .copied()
                            .filter(|ev| event_falls_on_day(ev, day))
                            .collect();

                        v_flex()
                            .flex_1()
                            .min_w(calendar_grid_column_min_w())
                            .min_h_0()
                            .overflow_hidden()
                            .justify_start()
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
                            .children(day_events.into_iter().take(3).enumerate().map(
                                |(ev_idx, ev)| {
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
                                        .id((
                                            "mo-ev",
                                            day.num_days_from_ce() as usize * 10 + ev_idx,
                                        ))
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
                                },
                            ))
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
