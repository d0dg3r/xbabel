//! Month grid geometry: the weeks a month touches, Monday first, and the items per cell.
//! Pure functions: the anchor date comes from the Hub, no clock is read here.

use super::calendar_span::{event_days, first_fit_slot_rows};
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use chrono_tz::Tz;
use xbabel_core::UnifiedEvent;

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

/// Top of a month cell that holds the day number, at text size factor 1.0.
pub const MONTH_CELL_HEADER_PX: f32 = 26.0;
/// Height of one chip or bar in a month cell, at text size factor 1.0.
pub const MONTH_ITEM_PX: f32 = 18.0;
/// One item plus the gap below it, at text size factor 1.0.
pub const MONTH_ITEM_STEP_PX: f32 = 20.0;

/// What the month layout needs: the anchor, the **UnifiedEvent**s, the Hub's zone and the
/// height one cell gets on screen.
pub struct MonthLayoutInput<'a> {
    pub anchor: NaiveDate,
    pub events: &'a [&'a UnifiedEvent],
    pub zone: Tz,
    pub cell_height_px: f32,
    pub text_factor: f32,
}

/// One item in a week row: a chip on one day or a bar across several, with its slot row.
#[derive(Debug, Clone, PartialEq)]
pub struct MonthItem {
    pub event_id: String,
    pub first_column: usize,
    pub last_column: usize,
    pub slot_row: usize,
}

/// A week row with its items and, per day column, the «+N more» count (0 for none).
#[derive(Debug, Clone, PartialEq)]
pub struct MonthWeekLayout {
    pub monday: NaiveDate,
    pub iso_week: u32,
    pub items: Vec<MonthItem>,
    pub more_per_day: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonthLayout {
    pub weeks: Vec<MonthWeekLayout>,
    /// Item slots one cell holds; a day with more items gives its last slot to «+N more».
    pub slots_per_cell: usize,
}

/// How many item slots fit below the day number of a cell this tall.
pub fn month_cell_slots(cell_height_px: f32, text_factor: f32) -> usize {
    let room = cell_height_px - MONTH_CELL_HEADER_PX * text_factor;
    (room / (MONTH_ITEM_STEP_PX * text_factor) + 0.001)
        .floor()
        .max(0.0) as usize
}

/// Lays the **UnifiedEvent**s into the week rows of the anchor's month. Multi-day events
/// are bars that end at Sunday and go on in the next row; what does not fit a cell
/// counts as «+N more» for that day.
pub fn month_layout(input: &MonthLayoutInput) -> MonthLayout {
    let slots = month_cell_slots(input.cell_height_px, input.text_factor);
    let spans: Vec<(&UnifiedEvent, NaiveDate, NaiveDate)> = input
        .events
        .iter()
        .filter_map(|ev| {
            let (first, after_last) = event_days(ev, input.zone)?;
            Some((*ev, first, after_last))
        })
        .collect();
    let weeks = month_grid(input.anchor)
        .weeks
        .into_iter()
        .map(|week| week_layout(week, &spans, slots))
        .collect();
    MonthLayout {
        weeks,
        slots_per_cell: slots,
    }
}

fn week_layout(
    week: MonthWeek,
    spans: &[(&UnifiedEvent, NaiveDate, NaiveDate)],
    slots: usize,
) -> MonthWeekLayout {
    let after_sunday = week.monday + Duration::days(7);
    let mut placed: Vec<(&UnifiedEvent, usize, usize)> = spans
        .iter()
        .filter(|(_, first, after_last)| *first < after_sunday && *after_last > week.monday)
        .map(|(ev, first, after_last)| {
            let from = (*first).max(week.monday);
            let to = (*after_last - Duration::days(1)).min(after_sunday - Duration::days(1));
            let column = |d: NaiveDate| (d - week.monday).num_days() as usize;
            (*ev, column(from), column(to))
        })
        .collect();
    // Earlier start first, then the longer bar, then the earlier event.
    placed.sort_by(|a, b| {
        (a.1, b.2 - b.1, a.0.start_epoch_secs, &a.0.id).cmp(&(
            b.1,
            a.2 - a.1,
            b.0.start_epoch_secs,
            &b.0.id,
        ))
    });
    let columns: Vec<(usize, usize)> = placed.iter().map(|(_, from, to)| (*from, *to)).collect();
    let packed: Vec<MonthItem> = placed
        .into_iter()
        .zip(first_fit_slot_rows(&columns))
        .map(|((event, first_column, last_column), slot_row)| MonthItem {
            event_id: event.id.clone(),
            first_column,
            last_column,
            slot_row,
        })
        .collect();
    // A full day keeps its last slot for «+N more»; a bar shows in pieces on the days with room.
    let mut per_day = [0usize; 7];
    for item in &packed {
        for count in &mut per_day[item.first_column..=item.last_column] {
            *count += 1;
        }
    }
    let shown_rows: Vec<usize> = per_day
        .iter()
        .map(|count| {
            if *count > slots {
                slots.saturating_sub(1)
            } else {
                slots
            }
        })
        .collect();
    let mut items = Vec::new();
    let mut more_per_day = vec![0; 7];
    for item in packed {
        // `piece` is the column where the running piece of the bar starts.
        let mut piece = None;
        for col in item.first_column..=item.last_column {
            if item.slot_row < shown_rows[col] {
                let first_column = *piece.get_or_insert(col);
                if col == item.last_column || item.slot_row >= shown_rows[col + 1] {
                    items.push(MonthItem {
                        first_column,
                        last_column: col,
                        ..item.clone()
                    });
                    piece = None;
                }
            } else {
                more_per_day[col] += 1;
            }
        }
    }
    MonthWeekLayout {
        monday: week.monday,
        iso_week: week.iso_week,
        items,
        more_per_day,
    }
}
