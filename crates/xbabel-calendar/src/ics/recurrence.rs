//! The dates an `RRULE` names (RFC 5545 3.3.10), counted in the wall-clock time of the event.

use super::zone::WallClock;
use super::{IcsDateTime, parse_ics_datetime};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, Timelike, Weekday};
use xbabel_core::diagnostics::{BreakClass, record_break};

/// Periods (days, weeks, months or years) walked for one event. A series without `COUNT`
/// starts right before the window, so its age takes none of them.
const MAX_PERIODS: i64 = 40_000;

#[derive(Clone, Copy, PartialEq)]
enum Freq {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

enum Until {
    Day(NaiveDate),
    Instant(i64),
}

/// How much of a rule the reader understands.
#[derive(Clone, Copy, PartialEq)]
enum Read {
    Full,
    /// Every day is known, further times of a day are not.
    Days,
    /// Only the first date is known.
    FirstDate,
}

pub(super) struct RRule {
    freq: Freq,
    interval: i64,
    count: Option<usize>,
    until: Option<Until>,
    by_month: Vec<u32>,
    by_month_day: Vec<i32>,
    /// A weekday, and which one of the month or year it is (0: each).
    by_day: Vec<(i32, Weekday)>,
    by_set_pos: Vec<i32>,
    week_start: Weekday,
    read: Read,
}

fn list<T>(value: &str, item: impl Fn(&str) -> Option<T>) -> Option<Vec<T>> {
    value.split(',').map(|part| item(part.trim())).collect()
}

fn number(raw: &str) -> Option<i32> {
    raw.parse::<i32>()
        .ok()
        .filter(|n| *n != 0 && n.abs() <= 366)
}

/// `FR`, `2TU`, `-1SU`.
fn weekday(raw: &str) -> Option<(i32, Weekday)> {
    let (nth, name) = raw.split_at_checked(raw.len().checked_sub(2)?)?;
    let day = match name.to_ascii_uppercase().as_str() {
        "MO" => Weekday::Mon,
        "TU" => Weekday::Tue,
        "WE" => Weekday::Wed,
        "TH" => Weekday::Thu,
        "FR" => Weekday::Fri,
        "SA" => Weekday::Sat,
        "SU" => Weekday::Sun,
        _ => return None,
    };
    let nth = if nth.is_empty() { 0 } else { number(nth)? };
    Some((nth, day))
}

impl RRule {
    /// The rule of an event that starts at the wall-clock time `first`.
    pub(super) fn parse(raw: &str, first: NaiveDateTime) -> Self {
        let mut rule = Self {
            freq: Freq::Daily,
            interval: 1,
            count: None,
            until: None,
            by_month: Vec::new(),
            by_month_day: Vec::new(),
            by_day: Vec::new(),
            by_set_pos: Vec::new(),
            week_start: Weekday::Mon,
            read: Read::Full,
        };
        let mut has_freq = false;
        let mut more_times = false;
        for part in raw.trim().split(';').filter(|part| !part.is_empty()) {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            let value = value.trim();
            let names_only = |unit: u32| value.parse::<u32>().ok() == Some(unit);
            let known = match key.trim().to_ascii_uppercase().as_str() {
                "FREQ" => match value.to_ascii_uppercase().as_str() {
                    "DAILY" => Some(Freq::Daily),
                    "WEEKLY" => Some(Freq::Weekly),
                    "MONTHLY" => Some(Freq::Monthly),
                    "YEARLY" => Some(Freq::Yearly),
                    _ => None,
                }
                .map(|freq| {
                    rule.freq = freq;
                    has_freq = true;
                }),
                "INTERVAL" => value
                    .parse::<u32>()
                    .ok()
                    .map(|n| rule.interval = i64::from(n.max(1))),
                "COUNT" => value.parse().ok().map(|n| rule.count = Some(n)),
                "UNTIL" => parse_ics_datetime(&[], value).map(|until| {
                    rule.until = Some(match until {
                        IcsDateTime::Date(day) => Until::Day(day),
                        IcsDateTime::DateTime(moment) => Until::Instant(moment.timestamp()),
                    });
                }),
                "BYMONTH" => list(value, |n| {
                    n.parse::<u32>().ok().filter(|n| (1..=12).contains(n))
                })
                .map(|months| rule.by_month = months),
                "BYMONTHDAY" => list(value, number).map(|days| rule.by_month_day = days),
                "BYDAY" => list(value, weekday).map(|days| rule.by_day = days),
                "BYSETPOS" => list(value, number).map(|places| rule.by_set_pos = places),
                "WKST" => weekday(value).map(|(_, day)| rule.week_start = day),
                "BYHOUR" if names_only(first.hour()) => Some(()),
                "BYMINUTE" if names_only(first.minute()) => Some(()),
                "BYSECOND" if names_only(first.second()) => Some(()),
                "BYHOUR" | "BYMINUTE" | "BYSECOND" => {
                    more_times = true;
                    Some(())
                }
                other if other.starts_with("X-") => Some(()),
                _ => None,
            };
            if known.is_none() {
                rule.read = Read::FirstDate;
            }
        }
        if !has_freq {
            rule.read = Read::FirstDate;
        }
        if more_times && rule.read == Read::Full {
            // `COUNT` also counts the times that are not read.
            rule.read = match rule.count {
                Some(_) => Read::FirstDate,
                None => Read::Days,
            };
        }
        rule
    }

    /// Say that dates may be missing. Neither the event nor the rule is named.
    pub(super) fn note_unread_parts(&self) {
        if self.read != Read::Full {
            record_break(
                "calendar",
                BreakClass::ExpectedInput,
                "A repeating event has a rule that is only read in part",
                "calendar_rule_part",
            );
        }
    }

    fn is_past_until(&self, at: NaiveDateTime, instant: i64) -> bool {
        match self.until {
            Some(Until::Day(last)) => at.date() > last,
            Some(Until::Instant(last)) => instant > last,
            None => false,
        }
    }

    /// The occurrences that start in the window, as wall-clock time and instant.
    pub(super) fn occurrences(
        &self,
        first: NaiveDateTime,
        clock: &WallClock<'_>,
        window: std::ops::RangeInclusive<i64>,
    ) -> Vec<(NaiveDateTime, i64)> {
        let mut found = Vec::new();
        self.walk(first, Some(*window.start()), |at| {
            let instant = clock.instant(at).timestamp();
            if instant > *window.end() || self.is_past_until(at, instant) {
                return false;
            }
            if window.contains(&instant) {
                found.push((at, instant));
            }
            true
        });
        found
    }

    /// No occurrence ends later than this. `None` for a series without an end, or one whose
    /// end the reader cannot tell. `first` and `start` are the start of the first occurrence.
    pub(super) fn last_end(&self, first: NaiveDateTime, start: i64, length: i64) -> Option<i64> {
        match self.until {
            Some(Until::Instant(last)) => return Some(last + length),
            Some(Until::Day(last)) => {
                let day_end = last.and_hms_opt(23, 59, 59)?;
                return Some(day_end.and_utc().timestamp() + length);
            }
            None => {}
        }
        let count = self.count.filter(|_| self.read == Read::Full)?;
        let mut seen = 0;
        let mut last = first;
        self.walk(first, None, |at| {
            seen += 1;
            last = at;
            true
        });
        (seen >= count.max(1)).then(|| start + (last - first).num_seconds() + length)
    }

    /// Call `visit` with each occurrence in order, until it returns `false`. Occurrences that
    /// lie well before `from` may be left out.
    fn walk(
        &self,
        first: NaiveDateTime,
        from: Option<i64>,
        mut visit: impl FnMut(NaiveDateTime) -> bool,
    ) {
        // The first date always belongs to the series, even where the rule does not name it.
        let mut left = self.count.unwrap_or(usize::MAX).max(1) - 1;
        if !visit(first) || self.read == Read::FirstDate {
            return;
        }
        let skipped = match (from, self.count) {
            (Some(from), None) => self.periods_before(first, from),
            _ => 0,
        };
        for step in skipped..skipped.saturating_add(MAX_PERIODS) {
            let Some(days) = step
                .checked_mul(self.interval)
                .and_then(|periods| self.days_of_period(first.date(), periods))
            else {
                return;
            };
            for day in days.into_iter().filter(|day| *day > first.date()) {
                if left == 0 || !visit(day.and_time(first.time())) {
                    return;
                }
                left -= 1;
            }
        }
    }

    /// Steps of the rule that lie before `from` for sure.
    fn periods_before(&self, first: NaiveDateTime, from: i64) -> i64 {
        let days = (from - first.and_utc().timestamp()).div_euclid(86_400);
        let longest = match self.freq {
            Freq::Daily => 1,
            Freq::Weekly => 7,
            Freq::Monthly => 31,
            Freq::Yearly => 366,
        };
        (days / longest / self.interval - 2).max(0)
    }

    /// The days of the period that lies `periods` after the one of `first`, in order. `None`
    /// past the end of the calendar.
    fn days_of_period(&self, first: NaiveDate, periods: i64) -> Option<Vec<NaiveDate>> {
        let mut days = match self.freq {
            Freq::Daily => {
                let day = first.checked_add_signed(Duration::try_days(periods)?)?;
                let of_month = self.by_month_day.is_empty() || self.is_listed_day_of_month(day);
                if of_month && self.is_listed_weekday(day) {
                    vec![day]
                } else {
                    Vec::new()
                }
            }
            Freq::Weekly => {
                let monday = first.week(self.week_start).checked_first_day()?;
                let start = monday.checked_add_signed(Duration::try_weeks(periods)?)?;
                let of_series = |day: &NaiveDate| match self.by_day.is_empty() {
                    true => day.weekday() == first.weekday(),
                    false => self.is_listed_weekday(*day),
                };
                start.iter_days().take(7).filter(of_series).collect()
            }
            Freq::Monthly => {
                let month = first
                    .with_day(1)?
                    .checked_add_months(Months::new(u32::try_from(periods).ok()?))?;
                self.days_of_span(first, month, next_month(month)?)
            }
            Freq::Yearly => {
                let year = first.year().checked_add(i32::try_from(periods).ok()?)?;
                self.days_of_year(first, year)?
            }
        };
        if !self.by_month.is_empty() {
            days.retain(|day| self.by_month.contains(&day.month()));
        }
        if !self.by_set_pos.is_empty() {
            let last = days.len() as i32;
            let mut place = 0;
            days.retain(|_| {
                place += 1;
                self.by_set_pos.contains(&place) || self.by_set_pos.contains(&(place - last - 1))
            });
        }
        Some(days)
    }

    fn days_of_year(&self, first: NaiveDate, year: i32) -> Option<Vec<NaiveDate>> {
        let start = NaiveDate::from_ymd_opt(year, 1, 1)?;
        if self.by_day.is_empty() && self.by_month_day.is_empty() {
            let months = match self.by_month.is_empty() {
                true => vec![first.month()],
                false => (1..=12).collect(),
            };
            let same_day = |month| NaiveDate::from_ymd_opt(year, month, first.day());
            return Some(months.into_iter().filter_map(same_day).collect());
        }
        if self.by_month.is_empty() && self.by_month_day.is_empty() {
            // `BYDAY=20MO` alone counts in the year.
            let next_year = NaiveDate::from_ymd_opt(year.checked_add(1)?, 1, 1)?;
            return Some(self.days_of_span(first, start, next_year));
        }
        let mut days = Vec::new();
        for month in 1..=12 {
            let month = NaiveDate::from_ymd_opt(year, month, 1)?;
            days.extend(self.days_of_span(first, month, next_month(month)?));
        }
        Some(days)
    }

    /// The days from `start` up to `end` the rule names. A numbered weekday counts in them.
    fn days_of_span(&self, first: NaiveDate, start: NaiveDate, end: NaiveDate) -> Vec<NaiveDate> {
        let listed = |day: &NaiveDate| {
            if self.by_day.is_empty() && self.by_month_day.is_empty() {
                return day.day() == first.day();
            }
            let of_month = self.by_month_day.is_empty() || self.is_listed_day_of_month(*day);
            let from_start = ((*day - start).num_days() / 7 + 1) as i32;
            let from_end = -(((end - *day).num_days() - 1) / 7 + 1) as i32;
            let of_week = self.by_day.is_empty()
                || self.by_day.iter().any(|(nth, weekday)| {
                    *weekday == day.weekday() && [0, from_start, from_end].contains(nth)
                });
            of_month && of_week
        };
        let days = start.iter_days().take_while(|day| *day < end);
        days.filter(listed).collect()
    }

    fn is_listed_weekday(&self, day: NaiveDate) -> bool {
        self.by_day.is_empty()
            || self
                .by_day
                .iter()
                .any(|(_, listed)| *listed == day.weekday())
    }

    fn is_listed_day_of_month(&self, day: NaiveDate) -> bool {
        let from_start = day.day() as i32;
        let from_end = next_month(day).map(|next| (day - next).num_days() as i32);
        self.by_month_day
            .iter()
            .any(|listed| *listed == from_start || Some(*listed) == from_end)
    }
}

/// The first day of the month after the one of `day`.
fn next_month(day: NaiveDate) -> Option<NaiveDate> {
    day.with_day(1)?.checked_add_months(Months::new(1))
}
