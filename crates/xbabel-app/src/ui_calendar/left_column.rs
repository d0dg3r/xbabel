//! The calendar's left column: mini month and **CalendarSource** toggles, drawn by the
//! center dispatch next to the day, week, month and agenda views alike.
use super::*;

impl XbabelHubView {
    /// One calendar view with the shared left column on its left.
    pub(crate) fn calendar_left_column(
        &self,
        view_body: AnyElement,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let stage = self.hub.calendar_stage();
        h_flex()
            .flex_1()
            .w_full()
            .h_full()
            .min_h_0()
            .min_w_0()
            .items_stretch()
            .child(self.calendar_source_rail(&stage, cx))
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .min_h_0()
                    .min_w_0()
                    .child(view_body),
            )
    }

    /// The mini month and the **CalendarSource** toggles, one piece for day, week, month
    /// and agenda.
    fn calendar_source_rail(
        &self,
        stage: &controller::CalendarStage,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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
            .id("calendar-left-column")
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
                    .children(stage.sources.iter().enumerate().map(|(row, source)| {
                        let color =
                            surface::calendar_source_color(parse_hex_color(&source.color_hex));
                        let id = source.id.clone();
                        // A hidden source keeps its row; its swatch turns into an outline.
                        let swatch = div().size(px(10.)).flex_none().rounded(px(3.));
                        let swatch = if source.shown {
                            swatch.bg(surface_rgba(color))
                        } else {
                            swatch.border_1().border_color(surface_rgba(color))
                        };
                        h_flex()
                            .spoken(
                                ("calendar-source-toggle", row),
                                Role::CheckBox,
                                source.name.clone(),
                            )
                            .aria_toggled(source.shown.into())
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.hub.toggle_calendar_source_shown(&id);
                                cx.notify();
                            }))
                            .w_full()
                            .min_w_0()
                            .px(px(6.))
                            .py(px(5.))
                            .rounded(px(6.))
                            .items_center()
                            .gap(px(9.))
                            .hover(move |s| s.bg(hover_bg))
                            .child(swatch)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .text_color(if source.shown {
                                        text_secondary
                                    } else {
                                        text_muted
                                    })
                                    .child(source.name.clone()),
                            )
                    })),
            )
    }
}
