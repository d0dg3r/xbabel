//! Month grid geometry: the weeks a month touches, Monday first, and the items per cell.
//! Pure functions: the anchor date comes from the Hub, no clock is read here.

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Weekday};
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
    (room / (MONTH_ITEM_STEP_PX * text_factor) + 0.001).floor().max(0.0) as usize
}

/// The cell height that holds exactly `slots` items.
pub fn month_cell_height_px(slots: usize, text_factor: f32) -> f32 {
    (MONTH_CELL_HEADER_PX + slots as f32 * MONTH_ITEM_STEP_PX) * text_factor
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
    let mut rows: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut packed = Vec::new();
    for (event, first_column, last_column) in placed {
        let slot_row = rows
            .iter()
            .position(|taken| {
                taken
                    .iter()
                    .all(|(from, to)| last_column < *from || first_column > *to)
            })
            .unwrap_or(rows.len());
        if slot_row == rows.len() {
            rows.push(Vec::new());
        }
        rows[slot_row].push((first_column, last_column));
        packed.push(MonthItem {
            event_id: event.id.clone(),
            first_column,
            last_column,
            slot_row,
        });
    }
    // A full day keeps its last slot for «+N more»; a bar shows only where every day has room.
    let mut per_day = [0usize; 7];
    for item in &packed {
        for count in &mut per_day[item.first_column..=item.last_column] {
            *count += 1;
        }
    }
    let shown_rows: Vec<usize> = per_day
        .iter()
        .map(|count| if *count > slots { slots.saturating_sub(1) } else { slots })
        .collect();
    let mut items = Vec::new();
    let mut more_per_day = vec![0; 7];
    for item in packed {
        if (item.first_column..=item.last_column).all(|col| item.slot_row < shown_rows[col]) {
            items.push(item);
        } else {
            for more in &mut more_per_day[item.first_column..=item.last_column] {
                *more += 1;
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

/// First day and the day after the last day an event covers in `zone`.
/// A timed event that ends at local midnight does not touch the next day.
fn event_days(event: &UnifiedEvent, zone: Tz) -> Option<(NaiveDate, NaiveDate)> {
    if let Some(flagged) = event.all_day_date.as_deref() {
        let first = NaiveDate::parse_from_str(flagged, "%Y-%m-%d").ok()?;
        let after_last = event
            .all_day_end_date
            .as_deref()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .filter(|end| *end > first)
            .unwrap_or(first + Duration::days(1));
        return Some((first, after_last));
    }
    let wall = |secs: i64| {
        DateTime::from_timestamp(secs, 0).map(|dt| dt.with_timezone(&zone).naive_local())
    };
    let start = wall(event.start_epoch_secs)?;
    let end = wall(event.end_epoch_secs.max(event.start_epoch_secs))?;
    let after_last = if end > start && end.time() == NaiveTime::MIN {
        end.date()
    } else {
        end.date() + Duration::days(1)
    };
    Some((start.date(), after_last))
}
