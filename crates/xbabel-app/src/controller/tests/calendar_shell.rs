//! The calendar shell files draw the view data the Hub calendar catalog hands them.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const INSPECTOR: &str = include_str!("../../ui_calendar/inspector.rs");
const MAIN: &str = include_str!("../../main.rs");
const EDITOR: &str = include_str!("../../ui_calendar/editor.rs");
const CENTER: &str = include_str!("../../ui_calendar/center.rs");
const GRIDS: &str = include_str!("../../ui_calendar/grids.rs");
const WEEK: &str = include_str!("../../ui_calendar/week.rs");
const LEFT_COLUMN: &str = include_str!("../../ui_calendar/left_column.rs");
const TIME_GRID_SCROLL: &str = include_str!("../../ui_calendar/time_grid_scroll.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn inspector_shell_draws_the_event_inspector_view_data() {
    assert!(calls(INSPECTOR, "self.hub.event_inspector()"));
}

#[test]
fn inspector_shell_draws_rsvp_through_the_segmented_control() {
    assert!(calls(
        INSPECTOR,
        "self.obsidian_segmented_control(\"insp-rsvp\""
    ));
    assert!(calls(INSPECTOR, "this.hub.rsvp_selected_event(status)"));
}

#[test]
fn inspector_shell_draws_the_invitation_note_in_place_of_the_answer() {
    assert!(calls(INSPECTOR, ".child(self.inspector_answer(&view, cx))"));
    assert!(calls(
        INSPECTOR,
        "match view.invitation_note { Some(note) =>"
    ));
}

#[test]
fn inspector_shell_draws_the_failed_reply_under_the_answer() {
    assert!(calls(
        INSPECTOR,
        ".when_some(view.reply_error.clone(), |column, error| {"
    ));
}

#[test]
fn agenda_shell_draws_the_days_the_hub_groups() {
    assert!(calls(GRIDS, "self.hub.calendar_agenda()"));
}

#[test]
fn right_column_shell_docks_and_switches_between_inspector_and_editor() {
    assert!(calls(MAIN, "self.hub.calendar_right_column_shown()"));
    assert!(calls(
        INSPECTOR,
        ".child(match self.hub.calendar_right_column() {"
    ));
}

#[test]
fn editor_shell_picks_the_date_from_the_mini_month() {
    assert!(calls(EDITOR, "self.hub.editor_mini_month()"));
    assert!(calls(EDITOR, "this.hub.pick_editor_date(date)"));
}

#[test]
fn editor_shell_offers_the_target_calendar_choice() {
    assert!(calls(EDITOR, ".child(self.editor_target_choice(cx))"));
    assert!(calls(
        EDITOR,
        "let targets = self.hub.editor_target_sources();"
    ));
    assert!(calls(EDITOR, "this.hub.choose_editor_target_source(&id)"));
}

#[test]
fn calendar_header_shell_switches_views_through_the_segmented_control() {
    assert!(calls(
        CENTER,
        "self.obsidian_segmented_control(\"calendar-view-switch\""
    ));
    assert!(calls(CENTER, "this.hub.set_calendar_view(value)"));
}

#[test]
fn calendar_header_shell_paints_new_event_with_the_hub_role() {
    assert!(calls(
        CENTER,
        "let new_event_role = self.hub.calendar_new_event_role();"
    ));
}

#[test]
fn left_column_shell_draws_the_rail_month_title_the_hub_names() {
    assert!(calls(
        LEFT_COLUMN,
        ".child(self.hub.calendar_rail_month_title())"
    ));
}

#[test]
fn center_dispatch_draws_the_shared_left_column_next_to_every_view() {
    assert!(calls(
        CENTER,
        "let view_body = match view { CalendarView::Day =>"
    ));
    assert!(calls(CENTER, "self.calendar_left_column(view_body, cx)"));
    assert!(!calls(WEEK, "fn calendar_week_rail("));
    assert!(!calls(WEEK, ".child(rail)"));
}

#[test]
fn left_column_toggles_a_source_through_the_hub() {
    assert!(calls(
        LEFT_COLUMN,
        "this.hub.toggle_calendar_source_shown(&id)"
    ));
    assert!(calls(LEFT_COLUMN, "if source.shown {"));
}

#[test]
fn week_view_draws_the_hours_and_parts_of_the_surface_time_grid() {
    assert!(calls(WEEK, "surface::time_grid(&surface::TimeGridInput {"));
    assert!(calls(WEEK, ".children(grid.hour_rows.iter()"));
    assert!(calls(WEEK, ".filter(|p| p.day_column == day_idx)"));
    assert!(calls(WEEK, ".overflow_y_scroll() .track_scroll(&scroll)"));
}

#[test]
fn week_view_reads_no_wall_clock() {
    for clock in ["Local::now", "Utc::now", "SystemTime::now"] {
        assert!(!WEEK.contains(clock), "week.rs reads {clock}");
    }
}

#[test]
fn week_view_puts_time_and_title_on_one_line_for_a_short_card() {
    assert!(calls(WEEK, "one_line: part.one_line,"));
    assert!(calls(WEEK, "if place.one_line { h_flex()"));
}

#[test]
fn day_view_draws_one_column_of_the_shared_time_grid() {
    assert!(calls(
        CENTER,
        "CalendarView::Day => self .render_time_grid(&[self.hub.anchor_date()],"
    ));
    assert!(calls(
        WEEK,
        "surface::time_grid(&surface::TimeGridInput { days,"
    ));
}

#[test]
fn the_old_day_renderer_is_gone() {
    assert!(!calls(GRIDS, "fn render_day_columns("));
    assert!(!calls(GRIDS, "/ 960.0 * 480.0"));
}

#[test]
fn time_grid_cards_take_their_overlap_column_from_the_surface_parts() {
    assert!(calls(WEEK, "left: part.overlap_column as f32 / count,"));
    assert!(calls(WEEK, "width: 1.0 / count,"));
}

#[test]
fn time_grid_draws_the_all_day_bars_and_plus_n_of_the_surface_row() {
    assert!(calls(WEEK, "grid.all_day.bars.iter()"));
    assert!(calls(WEEK, "grid.all_day.more_per_day.iter()"));
    assert!(!calls(WEEK, "\"wk-allday\""));
}

#[test]
fn header_all_day_row_and_hours_share_one_horizontal_scroll_at_the_column_floor() {
    assert!(calls(
        WEEK,
        ".overflow_x_scroll() .child( v_flex() .size_full() \
         .min_w(time_col_w + calendar_grid_column_min_w() * days.len() as f32) \
         .child(week_header) .children(all_day_row) .child(grid_scroll),"
    ));
}

#[test]
fn the_time_grid_scroll_lives_in_the_shell_state_one_per_view() {
    assert!(calls(
        MAIN,
        "time_grid_scrolls: ui_calendar::TimeGridScrolls,"
    ));
    assert!(calls(
        WEEK,
        "let scroll_state = self.time_grid_scrolls.of(self.hub.calendar_view());"
    ));
    assert!(!WEEK.contains("thread_local!"));
}

#[test]
fn the_time_grid_scroll_asks_the_surface_when_to_go_to_the_opening() {
    assert!(calls(
        TIME_GRID_SCROLL,
        "surface::time_grid_scroll_to(self.opened.get(), &frame)"
    ));
}

#[test]
fn inspector_shell_draws_a_pending_answer_under_the_answer() {
    assert!(calls(
        INSPECTOR,
        ".when_some(view.answer_pending, |column, pending| column.child(pending))"
    ));
}

#[test]
fn inspector_shell_runs_the_chosen_answer_on_the_background_executor() {
    assert!(calls(
        INSPECTOR,
        "if let Ok(Some(answer)) = this.hub.rsvp_selected_event(status) { this.run_answer_in_background(answer, cx); }"
    ));
    assert!(calls(
        INSPECTOR,
        "cx.background_executor().spawn(async move {"
    ));
    assert!(calls(
        INSPECTOR,
        "run_event_answer(answer, &OsKeyringSecretStore, &xbabel_mail::LiveSmtpSender::default()"
    ));
    assert!(calls(INSPECTOR, "view.hub.apply_event_answer(answered)"));
}
