use super::*;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use xbabel_core::UnifiedEvent;

const ZURICH: Tz = chrono_tz::Europe::Zurich;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("date")
}

fn at(date: NaiveDate, h: u32, min: u32) -> DateTime<Utc> {
    ZURICH
        .from_local_datetime(&date.and_hms_opt(h, min, 0).expect("time"))
        .earliest()
        .expect("local time")
        .with_timezone(&Utc)
}

fn timed(id: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: id.into(),
        start_epoch_secs: start.timestamp(),
        end_epoch_secs: end.timestamp(),
        ..UnifiedEvent::default()
    }
}

fn grid(days: &[NaiveDate], events: &[UnifiedEvent], now: DateTime<Utc>, factor: f32) -> TimeGrid {
    let refs: Vec<&UnifiedEvent> = events.iter().collect();
    time_grid(&TimeGridInput {
        days,
        events: &refs,
        zone: ZURICH,
        now,
        viewport_px: 600.0,
        text_factor: factor,
    })
}

#[test]
fn minute_of_day_maps_to_48_px_per_hour_times_the_text_size_factor() {
    assert_eq!(time_grid_minute_y(9 * 60 + 30, 1.0), 456.0);
    assert_eq!(time_grid_minute_y(9 * 60 + 30, 1.25), 570.0);
}

#[test]
fn a_five_minute_event_gets_fifteen_minutes_of_height() {
    let monday = day(2026, 6, 15);
    let ev = timed("short", at(monday, 9, 0), at(monday, 9, 5));
    let layout = grid(&[monday], &[ev], at(day(2026, 1, 1), 12, 0), 1.0);
    assert_eq!(layout.parts.len(), 1);
    assert_eq!(layout.parts[0].top_px, 432.0);
    assert_eq!(layout.parts[0].height_px, 12.0);
}

#[test]
fn an_event_across_midnight_splits_into_two_days_with_the_same_event_id() {
    let monday = day(2026, 6, 15);
    let tuesday = day(2026, 6, 16);
    let ev = timed("late", at(monday, 23, 0), at(tuesday, 1, 0));
    let layout = grid(&[monday, tuesday], &[ev], at(day(2026, 1, 1), 12, 0), 1.0);
    let placed: Vec<(&str, usize, f32, f32)> = layout
        .parts
        .iter()
        .map(|p| (p.event_id.as_str(), p.day_column, p.top_px, p.height_px))
        .collect();
    assert_eq!(
        placed,
        vec![("late", 0, 1104.0, 48.0), ("late", 1, 0.0, 48.0)]
    );
}

#[test]
fn a_nine_oclock_event_sits_at_the_same_y_on_both_daylight_saving_days() {
    let off_season = day(2026, 1, 1);
    for dst_day in [day(2026, 3, 29), day(2026, 10, 25)] {
        let ev = timed("nine", at(dst_day, 9, 0), at(dst_day, 10, 0));
        let layout = grid(&[dst_day], &[ev], at(off_season, 12, 0), 1.0);
        assert_eq!(layout.parts[0].top_px, 432.0, "{dst_day}");
        assert_eq!(layout.hour_rows, (0..24).collect::<Vec<u32>>(), "{dst_day}");
    }
}

#[test]
fn the_grid_opens_at_seven_without_an_earlier_event() {
    let monday = day(2026, 6, 15);
    let ev = timed("standup", at(monday, 9, 0), at(monday, 9, 15));
    let layout = grid(&[monday], &[ev], at(day(2026, 1, 1), 12, 0), 1.0);
    assert_eq!(layout.opening_offset_px, 336.0);
}

#[test]
fn the_grid_opens_half_an_hour_before_an_earlier_event_in_view() {
    let monday = day(2026, 6, 15);
    let ev = timed("early", at(monday, 5, 0), at(monday, 6, 0));
    let layout = grid(&[monday], &[ev], at(day(2026, 1, 1), 12, 0), 1.0);
    assert_eq!(layout.opening_offset_px, 216.0);
}

#[test]
fn the_grid_opens_with_now_in_the_upper_third_when_today_is_in_view() {
    let monday = day(2026, 6, 15);
    let early = timed("early", at(monday, 5, 0), at(monday, 6, 0));
    let layout = grid(&[monday], &[early], at(monday, 15, 0), 1.0);
    let now_in_view = 720.0 - layout.opening_offset_px;
    assert!(
        (0.0..=200.0).contains(&now_in_view),
        "now sits {now_in_view} px below the top of a 600 px view"
    );
}

#[test]
fn the_now_line_sits_in_todays_column_at_the_current_minute() {
    let monday = day(2026, 6, 15);
    let tuesday = day(2026, 6, 16);
    let layout = grid(&[monday, tuesday], &[], at(tuesday, 15, 0), 1.0);
    assert_eq!(
        layout.now_line,
        Some(TimeGridNowLine {
            day_column: 1,
            y_px: 720.0
        })
    );
}

#[test]
fn two_events_in_the_repeated_autumn_hour_get_two_overlap_columns() {
    let autumn = day(2026, 10, 25);
    let utc = |h: u32, m: u32| Utc.with_ymd_and_hms(2026, 10, 25, h, m, 0).unwrap();
    // 02:15–02:45 summer time, then 02:15–02:45 winter time.
    let first = timed("summer", utc(0, 15), utc(0, 45));
    let second = timed("winter", utc(1, 15), utc(1, 45));
    let layout = grid(&[autumn], &[first, second], at(day(2026, 1, 1), 12, 0), 1.0);
    let columns: Vec<(&str, usize, usize)> = layout
        .parts
        .iter()
        .map(|p| (p.event_id.as_str(), p.overlap_column, p.overlap_count))
        .collect();
    assert_eq!(columns, vec![("summer", 0, 2), ("winter", 1, 2)]);
}

#[test]
fn a_thirty_minute_part_is_too_short_for_two_lines_at_standard_size() {
    let monday = day(2026, 6, 15);
    let half = timed("half", at(monday, 10, 0), at(monday, 10, 30));
    let hour = timed("hour", at(monday, 11, 0), at(monday, 12, 0));
    let layout = grid(&[monday], &[half, hour], at(day(2026, 1, 1), 12, 0), 1.0);
    let lines: Vec<(&str, bool)> = layout
        .parts
        .iter()
        .map(|p| (p.event_id.as_str(), p.one_line))
        .collect();
    assert_eq!(lines, vec![("half", true), ("hour", false)]);
}

#[test]
fn the_larger_hub_text_size_needs_a_taller_card_for_two_lines() {
    let monday = day(2026, 6, 15);
    let shorter = timed("shorter", at(monday, 10, 0), at(monday, 10, 45));
    let longer = timed("longer", at(monday, 11, 0), at(monday, 11, 50));
    let layout = grid(
        &[monday],
        &[shorter, longer],
        at(day(2026, 1, 1), 12, 0),
        1.25,
    );
    let lines: Vec<(&str, bool)> = layout
        .parts
        .iter()
        .map(|p| (p.event_id.as_str(), p.one_line))
        .collect();
    assert_eq!(lines, vec![("shorter", true), ("longer", false)]);
}

#[test]
fn the_larger_hub_text_size_makes_an_hour_60_px_tall() {
    use xbabel_core::HubTextSize;
    assert_eq!(
        time_grid_hour_px(time_grid_text_factor(HubTextSize::Standard)),
        48.0
    );
    assert_eq!(
        time_grid_hour_px(time_grid_text_factor(HubTextSize::Larger)),
        60.0
    );
}

#[test]
fn overlapping_events_in_the_one_day_grid_sit_side_by_side() {
    let monday = day(2026, 6, 15);
    let review = timed("review", at(monday, 9, 0), at(monday, 10, 0));
    let standup = timed("standup", at(monday, 9, 30), at(monday, 10, 30));
    let lunch = timed("lunch", at(monday, 12, 0), at(monday, 13, 0));
    let layout = grid(
        &[monday],
        &[review, standup, lunch],
        at(day(2026, 1, 1), 12, 0),
        1.0,
    );
    let columns: Vec<(&str, usize, usize)> = layout
        .parts
        .iter()
        .map(|p| (p.event_id.as_str(), p.overlap_column, p.overlap_count))
        .collect();
    assert_eq!(
        columns,
        vec![("review", 0, 2), ("standup", 1, 2), ("lunch", 0, 1)]
    );
}

fn all_day(id: &str, first: NaiveDate, end_exclusive: NaiveDate) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: id.into(),
        all_day_date: Some(first.format("%Y-%m-%d").to_string()),
        all_day_end_date: Some(end_exclusive.format("%Y-%m-%d").to_string()),
        ..UnifiedEvent::default()
    }
}

fn week_of(monday: NaiveDate) -> Vec<NaiveDate> {
    (0..7).map(|i| monday + chrono::Duration::days(i)).collect()
}

#[test]
fn a_three_day_all_day_event_in_the_week_is_one_bar_across_three_columns() {
    let days = week_of(day(2026, 6, 15));
    let trip = all_day("trip", day(2026, 6, 16), day(2026, 6, 19));
    let layout = grid(&days, &[trip], at(day(2026, 1, 1), 12, 0), 1.0);
    assert_eq!(
        layout.all_day.bars,
        vec![AllDayBar {
            event_id: "trip".into(),
            first_column: 1,
            last_column: 3,
            slot_row: 0,
        }]
    );
    assert!(layout.parts.is_empty());
}

#[test]
fn a_fourth_all_day_bar_on_a_day_becomes_plus_one_for_that_day() {
    let days = week_of(day(2026, 6, 15));
    let (tue, wed) = (day(2026, 6, 16), day(2026, 6, 17));
    let events = [
        all_day("trip", tue, day(2026, 6, 19)),
        all_day("a", tue, wed),
        all_day("b", tue, wed),
        all_day("c", tue, wed),
    ];
    let layout = grid(&days, &events, at(day(2026, 1, 1), 12, 0), 1.0);
    assert_eq!(layout.all_day.bars.len(), 3);
    assert!(layout.all_day.bars.iter().all(|bar| bar.slot_row < 3));
    assert_eq!(layout.all_day.more_per_day, vec![0, 1, 0, 0, 0, 0, 0]);
}

#[test]
fn a_timed_event_of_exactly_24_hours_is_an_all_day_bar_not_a_grid_part() {
    let days = week_of(day(2026, 6, 15));
    let (mon, tue) = (day(2026, 6, 15), day(2026, 6, 16));
    let shift = timed("shift", at(mon, 9, 0), at(tue, 9, 0));
    let layout = grid(&days, &[shift], at(day(2026, 1, 1), 12, 0), 1.0);
    assert!(layout.parts.is_empty());
    assert_eq!(
        layout.all_day.bars,
        vec![AllDayBar {
            event_id: "shift".into(),
            first_column: 0,
            last_column: 1,
            slot_row: 0,
        }]
    );
}

#[test]
fn the_opening_follows_a_settling_viewport_until_the_user_scrolls() {
    // The first frame measured 910 px; the window settled at 815 px; nobody scrolled.
    let opened = TimeGridOpened {
        opening: 1,
        viewport_px: 910.0,
        offset_px: 242.0,
    };
    let frame = TimeGridScrollFrame {
        opening: 1,
        viewport_px: 815.0,
        opening_offset_px: 337.0,
        scrolled_px: 242.0,
        max_scroll_px: 337.0,
    };
    assert_eq!(
        time_grid_scroll_to(Some(opened), &frame),
        Some(TimeGridOpened {
            opening: 1,
            viewport_px: 815.0,
            offset_px: 337.0,
        })
    );
}

#[test]
fn a_grid_the_user_scrolled_keeps_its_position_when_the_window_resizes() {
    let opened = TimeGridOpened {
        opening: 1,
        viewport_px: 815.0,
        offset_px: 337.0,
    };
    let frame = TimeGridScrollFrame {
        opening: 1,
        viewport_px: 700.0,
        opening_offset_px: 400.0,
        scrolled_px: 120.0,
        max_scroll_px: 337.0,
    };
    assert_eq!(time_grid_scroll_to(Some(opened), &frame), None);
}

#[test]
fn at_noon_in_an_815_px_view_the_grid_opens_with_now_in_the_upper_third_and_24_at_the_bottom() {
    let friday = day(2026, 12, 11);
    let refs: Vec<&UnifiedEvent> = Vec::new();
    let layout = time_grid(&TimeGridInput {
        days: &[friday],
        events: &refs,
        zone: ZURICH,
        now: at(friday, 12, 0),
        viewport_px: 815.0,
        text_factor: 1.0,
    });
    assert_eq!(layout.opening_offset_px + 815.0, 1152.0);
    let now_in_view = 576.0 - layout.opening_offset_px;
    assert!(now_in_view < 815.0 / 3.0, "now sits {now_in_view} px down");
}

#[test]
fn the_continuation_of_an_event_from_the_day_before_does_not_pull_the_opening_earlier() {
    let sunday = day(2026, 6, 14);
    let monday = day(2026, 6, 15);
    let late = timed("late", at(sunday, 22, 0), at(monday, 2, 0));
    let layout = grid(&[monday], &[late], at(day(2026, 1, 1), 12, 0), 1.0);
    assert_eq!(layout.opening_offset_px, 336.0);
}
