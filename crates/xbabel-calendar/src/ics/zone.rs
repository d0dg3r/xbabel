//! Wall-clock times of an **Invitation** read as instants: a `DTSTART`/`DTEND` with a `TZID`
//! is read in that zone. The zone is looked up by its IANA name; Microsoft (Teams, Exchange,
//! Outlook) names its zones the Windows way (`W. Europe Standard Time`), and the common ones
//! map to their IANA zone (CLDR `windowsZones`, territory `001`). A name neither knows (an
//! Outlook «Customized Time Zone») is read by the `STANDARD`/`DAYLIGHT` rules of the text's own
//! `VTIMEZONE` with that `TZID`. A floating time (no `TZID`, no `Z`) is read in the local zone
//! of this machine.

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Utc, Weekday};
use chrono_tz::Tz;

use super::{IcsDateTime, IcsParam, parse_ics_datetime, parse_property_line, unfold_lines};

/// A `VTIMEZONE` of the text: its `TZID` and its `STANDARD`/`DAYLIGHT` observances.
pub(super) struct VTimezone {
    tzid: String,
    observances: Vec<Observance>,
}

/// One `STANDARD` or `DAYLIGHT`: from its first onset (`DTSTART`, a wall-clock time), and each
/// year again by a `FREQ=YEARLY;BYMONTH=…;BYDAY=…` rule, the offset is `TZOFFSETTO`.
#[derive(Default)]
struct Observance {
    first_onset: Option<NaiveDateTime>,
    offset_to_secs: Option<i64>,
    yearly: Option<(u32, i64, Weekday)>,
}

/// Every `VTIMEZONE` of an iCalendar text.
pub(super) fn vtimezones(raw_ics: &str) -> Vec<VTimezone> {
    let mut zones: Vec<VTimezone> = Vec::new();
    let mut in_zone = false;
    let mut observance: Option<Observance> = None;
    for line in unfold_lines(raw_ics) {
        let Some((name, _, value)) = parse_property_line(&line) else {
            continue;
        };
        let value = value.trim();
        match (name.as_str(), value.to_ascii_uppercase().as_str()) {
            ("BEGIN", "VTIMEZONE") => {
                in_zone = true;
                zones.push(VTimezone {
                    tzid: String::new(),
                    observances: Vec::new(),
                });
            }
            ("END", "VTIMEZONE") => in_zone = false,
            ("BEGIN", "STANDARD" | "DAYLIGHT") if in_zone => {
                observance = Some(Observance::default());
            }
            ("END", "STANDARD" | "DAYLIGHT") => {
                if let (Some(done), Some(zone)) = (observance.take(), zones.last_mut()) {
                    zone.observances.push(done);
                }
            }
            _ => match (observance.as_mut(), zones.last_mut()) {
                (Some(current), _) if in_zone => match name.as_str() {
                    "DTSTART" => {
                        current.first_onset =
                            NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S").ok();
                    }
                    "TZOFFSETTO" => current.offset_to_secs = utc_offset_secs(value),
                    "RRULE" => current.yearly = yearly_rule(value),
                    _ => {}
                },
                (None, Some(zone)) if in_zone && name == "TZID" => {
                    zone.tzid = value.trim_matches('"').to_string();
                }
                _ => {}
            },
        }
    }
    zones
}

/// `+0100`, `-0500` or `+053000` as seconds east of UTC.
fn utc_offset_secs(raw: &str) -> Option<i64> {
    let (sign, digits) = match raw.split_at_checked(1)? {
        ("+", rest) => (1, rest),
        ("-", rest) => (-1, rest),
        _ => return None,
    };
    let field = |range: std::ops::Range<usize>| -> Option<i64> {
        digits.get(range).map_or(Some(0), |part| part.parse().ok())
    };
    let hours: i64 = digits.get(0..2)?.parse().ok()?;
    Some(sign * (hours * 3_600 + field(2..4)? * 60 + field(4..6)?))
}

/// `FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU` as (month, nth weekday, weekday).
fn yearly_rule(raw: &str) -> Option<(u32, i64, Weekday)> {
    let mut month = None;
    let mut day = None;
    for part in raw.split(';') {
        match part.split_once('=')? {
            (key, value) if key.eq_ignore_ascii_case("BYMONTH") => month = value.parse().ok(),
            (key, value) if key.eq_ignore_ascii_case("BYDAY") => {
                let (nth, weekday) = value.split_at_checked(value.len().checked_sub(2)?)?;
                let weekday = match weekday.to_ascii_uppercase().as_str() {
                    "MO" => Weekday::Mon,
                    "TU" => Weekday::Tue,
                    "WE" => Weekday::Wed,
                    "TH" => Weekday::Thu,
                    "FR" => Weekday::Fri,
                    "SA" => Weekday::Sat,
                    "SU" => Weekday::Sun,
                    _ => return None,
                };
                day = Some((nth.parse().unwrap_or(1), weekday));
            }
            _ => {}
        }
    }
    let (nth, weekday) = day?;
    Some((month?, nth, weekday))
}

/// The `nth` `weekday` of a month; a negative `nth` counts from the month's end.
fn nth_weekday(year: i32, month: u32, nth: i64, weekday: Weekday) -> Option<NaiveDate> {
    if nth >= 0 {
        let first = NaiveDate::from_ymd_opt(year, month, 1)?;
        let ahead = (7 + i64::from(weekday.num_days_from_monday())
            - i64::from(first.weekday().num_days_from_monday()))
            % 7;
        return Some(first + Duration::days(ahead + 7 * (nth.max(1) - 1)));
    }
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)?
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)?
    };
    let last = next_month - Duration::days(1);
    let back = (7 + i64::from(last.weekday().num_days_from_monday())
        - i64::from(weekday.num_days_from_monday()))
        % 7;
    Some(last - Duration::days(back + 7 * (-nth - 1)))
}

impl Observance {
    /// The latest onset at or before the wall-clock time `local`.
    fn last_onset(&self, local: NaiveDateTime) -> Option<NaiveDateTime> {
        let first = self.first_onset?;
        if first > local {
            return None;
        }
        let Some((month, nth, weekday)) = self.yearly else {
            return Some(first);
        };
        [local.year(), local.year() - 1]
            .into_iter()
            .filter_map(|year| Some(nth_weekday(year, month, nth, weekday)?.and_time(first.time())))
            .find(|onset| *onset <= local && *onset >= first)
            .or(Some(first))
    }
}

impl VTimezone {
    /// A wall-clock time read by the observance whose onset came last.
    fn instant(&self, local: NaiveDateTime) -> Option<chrono::DateTime<Utc>> {
        let offset = self
            .observances
            .iter()
            .filter_map(|observance| {
                Some((observance.last_onset(local)?, observance.offset_to_secs?))
            })
            .max_by_key(|(onset, _)| *onset)?
            .1;
        Some(Utc.from_utc_datetime(&(local - Duration::seconds(offset))))
    }
}

/// A `DATE-TIME` property value as an instant. Dates and UTC (`Z`) values read as
/// `parse_ics_datetime` reads them; a local time with a `TZID` is read in that zone, by the
/// text's own `VTIMEZONE` when the name is unknown. A floating time (no `TZID`) is read in the
/// local zone of this machine.
pub(super) fn parse_zoned_datetime(
    params: &[IcsParam],
    raw: &str,
    zones: &[VTimezone],
) -> Option<IcsDateTime> {
    let parsed = parse_ics_datetime(params, raw)?;
    let value = raw.trim();
    if matches!(parsed, IcsDateTime::Date(_)) || value.ends_with('Z') {
        return Some(parsed);
    }
    let Ok(local) = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S") else {
        return Some(parsed);
    };
    let Some((_, tzid)) = params.iter().find(|(key, _)| key == "TZID") else {
        return Some(IcsDateTime::DateTime(in_zone(Local, local)));
    };
    if let Some(zone) = resolve_tzid(tzid) {
        return Some(IcsDateTime::DateTime(in_zone(zone, local)));
    }
    let tzid = tzid.trim().trim_matches('"');
    let own = zones.iter().find(|zone| zone.tzid == tzid);
    match own.and_then(|zone| zone.instant(local)) {
        Some(instant) => Some(IcsDateTime::DateTime(instant)),
        None => Some(parsed),
    }
}

/// How a wall-clock time of a fetched event becomes an instant. A `TZID` is read in its zone,
/// by the text's own `VTIMEZONE` when the name is unknown; a `Z` time, a date and a floating
/// time (no `TZID`) are read as UTC, as the fetch always did.
pub(super) enum WallClock<'a> {
    Utc,
    Zone(Tz),
    Own(&'a VTimezone),
}

impl<'a> WallClock<'a> {
    /// The zone a `DTSTART`/`DTEND` value is read in.
    pub(super) fn of(params: &[IcsParam], raw: &str, zones: &'a [VTimezone]) -> Self {
        if raw.trim().ends_with('Z') {
            return Self::Utc;
        }
        let Some((_, tzid)) = params.iter().find(|(key, _)| key == "TZID") else {
            return Self::Utc;
        };
        if let Some(zone) = resolve_tzid(tzid) {
            return Self::Zone(zone);
        }
        let tzid = tzid.trim().trim_matches('"');
        match zones.iter().find(|zone| zone.tzid == tzid) {
            Some(own) => Self::Own(own),
            None => Self::Utc,
        }
    }

    /// The instant of the wall-clock time `local`; UTC when the `VTIMEZONE` has no rule for it.
    pub(super) fn instant(&self, local: NaiveDateTime) -> chrono::DateTime<Utc> {
        match self {
            Self::Utc => Utc.from_utc_datetime(&local),
            Self::Zone(zone) => in_zone(*zone, local),
            Self::Own(own) => own
                .instant(local)
                .unwrap_or_else(|| Utc.from_utc_datetime(&local)),
        }
    }
}

/// The IANA name of a `TZID` parameter's zone.
pub(super) fn iana_zone_name(params: &[IcsParam]) -> Option<String> {
    let (_, tzid) = params.iter().find(|(key, _)| key == "TZID")?;
    resolve_tzid(tzid).map(|zone| zone.name().to_string())
}

/// A `TZID` as a zone: its IANA name, or a Windows zone name the table knows.
fn resolve_tzid(tzid: &str) -> Option<Tz> {
    let name = tzid.trim().trim_matches('"');
    name.parse::<Tz>()
        .ok()
        .or_else(|| windows_zone_to_iana(name)?.parse().ok())
}

/// The IANA zone of a Windows zone name (CLDR `windowsZones.xml`, territory `001`).
fn windows_zone_to_iana(name: &str) -> Option<&'static str> {
    Some(match name {
        "UTC" | "Coordinated Universal Time" => "Etc/UTC",
        "GMT Standard Time" => "Europe/London",
        "Greenwich Standard Time" => "Atlantic/Reykjavik",
        "W. Europe Standard Time" => "Europe/Berlin",
        "Central Europe Standard Time" => "Europe/Budapest",
        "Central European Standard Time" => "Europe/Warsaw",
        "Romance Standard Time" => "Europe/Paris",
        "E. Europe Standard Time" => "Europe/Chisinau",
        "FLE Standard Time" => "Europe/Kyiv",
        "GTB Standard Time" => "Europe/Bucharest",
        "Turkey Standard Time" => "Europe/Istanbul",
        "Russian Standard Time" => "Europe/Moscow",
        "Israel Standard Time" => "Asia/Jerusalem",
        "Egypt Standard Time" => "Africa/Cairo",
        "South Africa Standard Time" => "Africa/Johannesburg",
        "W. Central Africa Standard Time" => "Africa/Lagos",
        "Arabian Standard Time" => "Asia/Dubai",
        "India Standard Time" => "Asia/Kolkata",
        "China Standard Time" => "Asia/Shanghai",
        "Singapore Standard Time" => "Asia/Singapore",
        "Tokyo Standard Time" => "Asia/Tokyo",
        "Korea Standard Time" => "Asia/Seoul",
        "AUS Eastern Standard Time" => "Australia/Sydney",
        "New Zealand Standard Time" => "Pacific/Auckland",
        "Atlantic Standard Time" => "America/Halifax",
        "Eastern Standard Time" => "America/New_York",
        "Central Standard Time" => "America/Chicago",
        "Mountain Standard Time" => "America/Denver",
        "US Mountain Standard Time" => "America/Phoenix",
        "Pacific Standard Time" => "America/Los_Angeles",
        "Alaskan Standard Time" => "America/Anchorage",
        "Hawaiian Standard Time" => "Pacific/Honolulu",
        "E. South America Standard Time" => "America/Sao_Paulo",
        _ => return None,
    })
}

/// A wall-clock time in `zone`. A time that occurs twice (the autumn change) is its first
/// instant; a time the spring change skips is read as UTC.
fn in_zone<Z: TimeZone>(zone: Z, local: NaiveDateTime) -> chrono::DateTime<Utc> {
    zone.from_local_datetime(&local)
        .earliest()
        .map(|at| at.with_timezone(&Utc))
        .unwrap_or_else(|| Utc.from_utc_datetime(&local))
}
