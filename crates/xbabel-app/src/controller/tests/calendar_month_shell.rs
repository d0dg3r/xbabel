//! The month view in `ui_calendar/grids.rs` draws what `surface::month_grid` returns.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

const GRIDS: &str = include_str!("../../ui_calendar/grids.rs");

fn calls(call: &str) -> bool {
    let compact: String = GRIDS.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn month_view_draws_the_week_rows_of_the_surface_month_grid() {
    assert!(calls(".children(month.weeks.iter().map(|week| {"));
    assert!(!calls("(0..5).map(|row|"));
}

#[test]
fn month_view_draws_a_weekday_header() {
    assert!(calls(
        ".child(self.hub.calendar_weekday_short(day.weekday()))"
    ));
}

#[test]
fn month_view_draws_the_iso_week_number_column() {
    assert!(calls(".child(week.iso_week.to_string())"));
}

#[test]
fn month_cell_content_sits_at_the_top_of_a_row_of_equal_height() {
    assert!(calls("h_flex() .flex_1() .min_h_0() .items_stretch()"));
    assert!(calls(".overflow_hidden() .justify_start()"));
}

#[test]
fn month_view_places_bars_and_chips_from_the_surface_month_layout() {
    assert!(calls(
        "let month = surface::month_layout(&surface::MonthLayoutInput {"
    ));
    assert!(calls("let items = week.items.iter().enumerate()"));
    assert!(calls(".children(items)"));
}

#[test]
fn more_in_a_month_cell_opens_the_day_through_the_hub() {
    assert!(calls(".child(self.hub.calendar_month_more(*more))"));
    assert!(calls("this.hub.open_day_from_month(day);"));
}
