//! Month grid geometry: the weeks a month touches, Monday first.
//! Pure functions: the anchor date comes from the Hub, no clock is read here.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// One week row of the month grid.
#[derive(Debug, Clone, PartialEq)]
pub struct MonthWeek {
    /// The Monday that starts the row.
    pub monday: NaiveDate,
    /// ISO 8601 week number of the row (week 53 of 2026 holds 31 December 2026).
    pub iso_week: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonthGrid {
    /// Week rows from the Monday on or before the 1st to the Sunday on or after the last day.
    pub weeks: Vec<MonthWeek>,
}

/// Lays out the month that holds `anchor`: four to six week rows.
pub fn month_grid(anchor: NaiveDate) -> MonthGrid {
    let first = anchor.with_day(1).unwrap_or(anchor);
    let last = first
        .checked_add_months(chrono::Months::new(1))
        .map(|next| next - Duration::days(1))
        .unwrap_or(first);
    let mut monday = first.week(Weekday::Mon).first_day();
    let mut weeks = Vec::new();
    while monday <= last {
        weeks.push(MonthWeek {
            monday,
            iso_week: monday.iso_week().week(),
        });
        monday += Duration::days(7);
    }
    MonthGrid { weeks }
}
