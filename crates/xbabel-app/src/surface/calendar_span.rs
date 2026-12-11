//! What the time grid's all-day row and the month grid share: the Hub's wall clock, the days
//! a **UnifiedEvent** covers, and first-fit packing of day spans into slot rows.

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, NaiveTime};
use chrono_tz::Tz;
use xbabel_core::UnifiedEvent;

/// Wall-clock time of an epoch second in `zone`.
pub(crate) fn local_wall(epoch_secs: i64, zone: Tz) -> Option<NaiveDateTime> {
    DateTime::from_timestamp(epoch_secs, 0).map(|dt| dt.with_timezone(&zone).naive_local())
}

/// First day and the day after the last day an event covers in `zone`.
/// A flagged all-day event uses its dates; a timed event that ends at local midnight
/// does not touch the next day.
pub(crate) fn event_days(event: &UnifiedEvent, zone: Tz) -> Option<(NaiveDate, NaiveDate)> {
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
    let start = local_wall(event.start_epoch_secs, zone)?;
    let end = local_wall(event.end_epoch_secs.max(event.start_epoch_secs), zone)?;
    let after_last = if end > start && end.time() == NaiveTime::MIN {
        end.date()
    } else {
        end.date() + Duration::days(1)
    };
    Some((start.date(), after_last))
}

/// Slot row per span (first and last column, both included), in the given order: the lowest
/// row where the span overlaps no span already placed.
pub(crate) fn first_fit_slot_rows(spans: &[(usize, usize)]) -> Vec<usize> {
    let mut rows: Vec<Vec<(usize, usize)>> = Vec::new();
    spans
        .iter()
        .map(|&(first, last)| {
            let slot_row = rows
                .iter()
                .position(|taken| taken.iter().all(|(from, to)| last < *from || first > *to))
                .unwrap_or(rows.len());
            if slot_row == rows.len() {
                rows.push(Vec::new());
            }
            rows[slot_row].push((first, last));
            slot_row
        })
        .collect()
}
