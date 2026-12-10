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
