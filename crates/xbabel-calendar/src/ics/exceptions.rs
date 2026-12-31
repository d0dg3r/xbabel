//! The dates taken out of a series (`EXDATE`), added to it (`RDATE`), or replaced by an event of
//! their own (`RECURRENCE-ID`), RFC 5545 3.8.4.4 and 3.8.5.

use std::collections::{HashMap, HashSet};

use chrono::{NaiveDate, NaiveDateTime};

use super::zone::{VTimezone, WallClock};
use super::{IcsDateTime, IcsProp, find_prop, parse_fetched_datetime};

/// How the text names one date of a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum SeriesDate {
    Instant(i64),
    Day(NaiveDate),
}

impl SeriesDate {
    /// The start of this date in epoch seconds; a day starts at midnight UTC like an all-day
    /// event does.
    pub(super) fn epoch_secs(self) -> i64 {
        match self {
            SeriesDate::Instant(instant) => instant,
            SeriesDate::Day(day) => day.and_time(chrono::NaiveTime::MIN).and_utc().timestamp(),
        }
    }
}

/// The dates of each series that have an event of their own, by `UID`.
pub(super) struct Replaced(HashMap<String, HashSet<SeriesDate>>);

impl Replaced {
    pub(super) fn in_events(events: &[Vec<IcsProp>], zones: &[VTimezone]) -> Self {
        let mut replaced: HashMap<String, HashSet<SeriesDate>> = HashMap::new();
        for props in events {
            if let Some((_, uid)) = find_prop(props, "UID")
                && let Some(date) = replaced_date(props, zones)
            {
                let dates = replaced.entry(uid.trim().to_owned()).or_default();
                dates.insert(date);
            }
        }
        Self(replaced)
    }
}

/// The date of its series this event stands for, by `RECURRENCE-ID`.
pub(super) fn replaced_date(props: &[IcsProp], zones: &[VTimezone]) -> Option<SeriesDate> {
    dates(props, "RECURRENCE-ID", zones).next()
}

/// A replaced date that does not take place.
pub(super) fn is_cancelled(props: &[IcsProp]) -> bool {
    find_prop(props, "STATUS")
        .is_some_and(|(_, value)| value.trim().eq_ignore_ascii_case("CANCELLED"))
}

/// Add the `RDATE`s of `props` to `dates` of its series and take the `EXDATE`s and the `replaced`
/// dates out. Each date is the wall-clock time on `clock` and its instant; `first` is the start
/// of the series.
pub(super) fn apply(
    props: &[IcsProp],
    zones: &[VTimezone],
    replaced: &Replaced,
    clock: &WallClock,
    first: NaiveDateTime,
    window: std::ops::RangeInclusive<i64>,
    found: &mut Vec<(NaiveDateTime, i64)>,
) {
    let added = dates(props, "RDATE", zones).filter_map(|date| match date {
        // On a timed series a day means that day at the time of the series.
        SeriesDate::Day(day) => {
            let at = day.and_time(first.time());
            Some((at, clock.instant(at).timestamp()))
        }
        // Only a day has a use for the wall-clock time below.
        SeriesDate::Instant(instant) => {
            let at = chrono::DateTime::from_timestamp(instant, 0)?.naive_utc();
            Some((at, instant))
        }
    });
    found.extend(added.filter(|(_, instant)| window.contains(instant)));
    found.sort_by_key(|(_, instant)| *instant);
    found.dedup_by_key(|(_, instant)| *instant);

    let mut gone: HashSet<SeriesDate> = dates(props, "EXDATE", zones).collect();
    if let Some((_, uid)) = find_prop(props, "UID")
        && let Some(dates) = replaced.0.get(uid.trim())
    {
        gone.extend(dates);
    }
    found.retain(|(at, instant)| {
        !gone.contains(&SeriesDate::Instant(*instant))
            && !gone.contains(&SeriesDate::Day(at.date()))
    });
}

/// Every date the properties `name` list. Of a period only the start counts.
fn dates<'a>(
    props: &'a [IcsProp],
    name: &'a str,
    zones: &'a [VTimezone],
) -> impl Iterator<Item = SeriesDate> + 'a {
    props
        .iter()
        .filter(move |(of, _, _)| of == name)
        .flat_map(|(_, params, value)| value.split(',').map(move |date| (params, date)))
        .filter_map(move |(params, date)| {
            let start = date.split('/').next()?;
            Some(match parse_fetched_datetime(params, start, zones)? {
                IcsDateTime::Date(day) => SeriesDate::Day(day),
                IcsDateTime::DateTime(instant) => SeriesDate::Instant(instant.timestamp()),
            })
        })
}
