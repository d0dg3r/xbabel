use super::*;
use chrono::NaiveDate;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("date")
}

#[test]
fn february_2027_touches_four_weeks() {
    assert_eq!(month_grid(day(2027, 2, 14)).weeks.len(), 4);
}

#[test]
fn march_2027_touches_five_weeks() {
    assert_eq!(month_grid(day(2027, 3, 1)).weeks.len(), 5);
}

#[test]
fn august_2027_touches_six_weeks() {
    assert_eq!(month_grid(day(2027, 8, 31)).weeks.len(), 6);
}

#[test]
fn january_2027_opens_with_iso_week_53_of_2026_then_week_1() {
    let weeks: Vec<u32> = month_grid(day(2027, 1, 10))
        .weeks
        .iter()
        .map(|w| w.iso_week)
        .collect();
    assert_eq!(weeks, vec![53, 1, 2, 3, 4]);
}

const ZURICH: chrono_tz::Tz = chrono_tz::Europe::Zurich;

fn all_day(id: &str, first: NaiveDate, after_last: NaiveDate) -> xbabel_core::UnifiedEvent {
    xbabel_core::UnifiedEvent {
        id: id.into(),
        title: id.into(),
        all_day_date: Some(first.format("%Y-%m-%d").to_string()),
        all_day_end_date: Some(after_last.format("%Y-%m-%d").to_string()),
        ..xbabel_core::UnifiedEvent::default()
    }
}

fn layout(anchor: NaiveDate, events: &[xbabel_core::UnifiedEvent], slots: usize) -> MonthLayout {
    let refs: Vec<&xbabel_core::UnifiedEvent> = events.iter().collect();
    month_layout(&MonthLayoutInput {
        anchor,
        events: &refs,
        zone: ZURICH,
        cell_height_px: MONTH_CELL_HEADER_PX + slots as f32 * MONTH_ITEM_STEP_PX,
        text_factor: 1.0,
    })
}

#[test]
fn an_event_from_friday_to_tuesday_wraps_into_two_bar_segments_on_two_week_rows() {
    // Friday 5 March 2027 to Tuesday 9 March 2027, both included.
    let trip = all_day("trip", day(2027, 3, 5), day(2027, 3, 10));
    let month = layout(day(2027, 3, 1), &[trip], 4);
    let segments: Vec<(NaiveDate, usize, usize)> = month
        .weeks
        .iter()
        .flat_map(|week| {
            week.items
                .iter()
                .filter(|item| item.event_id == "trip")
                .map(|item| (week.monday, item.first_column, item.last_column))
        })
        .collect();
    assert_eq!(
        segments,
        vec![(day(2027, 3, 1), 4, 6), (day(2027, 3, 8), 0, 1)]
    );
}

#[test]
fn a_cell_that_fits_three_items_with_five_events_shows_two_and_three_more() {
    let wednesday = day(2027, 3, 10);
    let events: Vec<xbabel_core::UnifiedEvent> = (1..=5)
        .map(|n| {
            all_day(
                &format!("ev{n}"),
                wednesday,
                wednesday + chrono::Duration::days(1),
            )
        })
        .collect();
    let month = layout(day(2027, 3, 1), &events, 3);
    let week = month
        .weeks
        .iter()
        .find(|week| week.monday == day(2027, 3, 8))
        .expect("week of 8 March");
    let shown = week
        .items
        .iter()
        .filter(|item| item.first_column == 2)
        .count();
    assert_eq!((shown, week.more_per_day[2]), (2, 3));
}

#[test]
fn a_bar_over_one_full_day_shows_in_pieces_on_the_days_with_room() {
    // Two slots. Wednesday 3 March 2027 holds four items, so it has one slot and «+N more».
    let events = [
        all_day("early", day(2027, 3, 1), day(2027, 3, 6)),
        all_day("trip", day(2027, 3, 1), day(2027, 3, 6)),
        all_day("full-1", day(2027, 3, 3), day(2027, 3, 4)),
        all_day("full-2", day(2027, 3, 3), day(2027, 3, 4)),
    ];
    let month = layout(day(2027, 3, 1), &events, 2);
    let week = &month.weeks[0];
    let pieces = |id: &str| -> Vec<(usize, usize, usize)> {
        week.items
            .iter()
            .filter(|item| item.event_id == id)
            .map(|item| (item.first_column, item.last_column, item.slot_row))
            .collect()
    };
    assert_eq!(pieces("trip"), vec![(0, 1, 1), (3, 4, 1)]);
    assert_eq!(week.more_per_day, vec![0, 0, 3, 0, 0, 0, 0]);
    // A bar with room on every day stays one piece.
    assert_eq!(pieces("early"), vec![(0, 4, 0)]);
}
