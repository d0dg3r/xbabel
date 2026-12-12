//! RFC 5545 iCalendar parsing, `RRULE` expansion, and VEVENT serialization.

use crate::SourceEventRecord;
use chrono::{DateTime, Duration, Months, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use xbabel_core::{AccountId, CalendarSourceKind, RsvpStatus};

mod invitation;
mod zone;
pub use invitation::{
    invitation_has_ended, parse_invitation, parse_stored_invitation, strip_itip_method,
};

type IcsParam = (String, String);
type IcsProp = (String, Vec<IcsParam>, String);

#[allow(clippy::too_many_arguments)]
pub fn parse_ics_events(
    raw_ics: &str,
    account_id: &AccountId,
    source_calendar_id: &str,
    source_kind: CalendarSourceKind,
    read_only: bool,
    remote_href: Option<&str>,
    etag: Option<&str>,
    owner_address: Option<&str>,
    window_start_secs: i64,
    window_end_secs: i64,
) -> Vec<SourceEventRecord> {
    let unfolded = unfold_lines(raw_ics);
    let zones = zone::vtimezones(raw_ics);
    let mut records = Vec::new();
    let mut in_vevent = false;
    let mut props: Vec<IcsProp> = Vec::new();

    for line in unfolded {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("BEGIN:VEVENT") {
            in_vevent = true;
            props.clear();
            continue;
        }
        if trimmed.eq_ignore_ascii_case("END:VEVENT") {
            if in_vevent {
                expand_vevent(
                    &props,
                    &zones,
                    account_id,
                    source_calendar_id,
                    source_kind,
                    read_only,
                    remote_href,
                    etag,
                    owner_address,
                    window_start_secs,
                    window_end_secs,
                    &mut records,
                );
            }
            in_vevent = false;
            props.clear();
            continue;
        }
        if in_vevent && let Some(parsed) = parse_property_line(&line) {
            props.push(parsed);
        }
    }

    records
}

/// Splits an expanded occurrence id `uid#epoch` into the master UID and its `RECURRENCE-ID`.
pub fn split_series_occurrence(ical_uid: &str) -> (String, Option<i64>) {
    match ical_uid.rsplit_once('#') {
        Some((uid, stamp)) => match stamp.parse::<i64>() {
            Ok(epoch) => (uid.to_string(), Some(epoch)),
            Err(_) => (ical_uid.to_string(), None),
        },
        None => (ical_uid.to_string(), None),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_vevent_ics(
    uid: &str,
    title: &str,
    start_epoch_secs: i64,
    end_epoch_secs: i64,
    description: Option<&str>,
    location: Option<&str>,
    attendee_email: Option<&str>,
    partstat: Option<RsvpStatus>,
    rrule: Option<&str>,
    recurrence_id_epoch_secs: Option<i64>,
) -> String {
    let start_dt = Utc
        .timestamp_opt(start_epoch_secs, 0)
        .single()
        .unwrap_or_else(Utc::now);
    let end_dt = Utc
        .timestamp_opt(end_epoch_secs, 0)
        .single()
        .unwrap_or(start_dt + Duration::hours(1));

    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//xbabel//CalDAV//EN".to_string(),
        "BEGIN:VEVENT".to_string(),
        format!("UID:{uid}"),
        format!("DTSTAMP:{}", Utc::now().format("%Y%m%dT%H%M%SZ")),
        format!("DTSTART:{}", start_dt.format("%Y%m%dT%H%M%SZ")),
        format!("DTEND:{}", end_dt.format("%Y%m%dT%H%M%SZ")),
        format!("SUMMARY:{}", escape_ics_text(title)),
    ];
    if let Some(desc) = description.filter(|d| !d.is_empty()) {
        lines.push(format!("DESCRIPTION:{}", escape_ics_text(desc)));
    }
    if let Some(loc) = location.filter(|l| !l.is_empty()) {
        lines.push(format!("LOCATION:{}", escape_ics_text(loc)));
    }
    if recurrence_id_epoch_secs.is_none()
        && let Some(rule) = rrule.filter(|r| !r.is_empty())
    {
        lines.push(format!("RRULE:{rule}"));
    }
    if let Some(stamp) = recurrence_id_epoch_secs {
        let when = Utc
            .timestamp_opt(stamp, 0)
            .single()
            .unwrap_or_else(Utc::now);
        lines.push(format!("RECURRENCE-ID:{}", when.format("%Y%m%dT%H%M%SZ")));
    }
    if let Some(email) = attendee_email {
        let status = partstat_token(partstat.unwrap_or(RsvpStatus::NeedsAction));
        lines.push(format!("ATTENDEE;PARTSTAT={status}:mailto:{email}"));
    }
    lines.push("END:VEVENT".to_string());
    lines.push("END:VCALENDAR".to_string());
    lines.join("\r\n") + "\r\n"
}

/// Sets the `PARTSTAT` of the owner's own `ATTENDEE` in stored iCalendar text and keeps every
/// other line as it was. `None` when no `ATTENDEE` names `owner_address`.
pub fn set_owner_partstat(
    raw_ics: &str,
    owner_address: &str,
    status: RsvpStatus,
) -> Option<String> {
    let mut out = String::with_capacity(raw_ics.len() + 16);
    let mut matched = false;
    // Components open around this line; an `ATTENDEE` of a `VALARM` is an alarm recipient.
    let mut components: Vec<String> = Vec::new();
    for content_line in content_lines(raw_ics) {
        let property = parse_property_line(&content_line.unfolded);
        let in_vevent = components.last().is_some_and(|c| c == "VEVENT");
        match property {
            Some((name, _, value)) if name == "BEGIN" => {
                components.push(value.trim().to_ascii_uppercase());
                out.push_str(&raw_ics[content_line.raw]);
            }
            Some((name, _, _)) if name == "END" => {
                components.pop();
                out.push_str(&raw_ics[content_line.raw]);
            }
            Some((name, _, value))
                if in_vevent && name == "ATTENDEE" && names_owner(&value, owner_address) =>
            {
                matched = true;
                let edited = with_partstat(&content_line.unfolded, status);
                out.push_str(&fold_line(&edited, content_line.fold_break));
                out.push_str(content_line.ending);
            }
            _ => out.push_str(&raw_ics[content_line.raw]),
        }
    }
    matched.then_some(out)
}

/// One RFC 5545 content line: its physical lines as stored, and the unfolded text.
struct ContentLine<'a> {
    raw: std::ops::Range<usize>,
    unfolded: String,
    fold_break: &'a str,
    ending: &'a str,
}

fn content_lines(raw_ics: &str) -> Vec<ContentLine<'_>> {
    let mut lines: Vec<ContentLine<'_>> = Vec::new();
    let mut start = 0;
    for physical in raw_ics.split_inclusive('\n') {
        let body = physical.trim_end_matches(['\r', '\n']);
        let ending = &physical[body.len()..];
        let end = start + physical.len();
        let continued = body.strip_prefix(' ').or_else(|| body.strip_prefix('\t'));
        match (continued, lines.last_mut()) {
            (Some(rest), Some(last)) => {
                last.raw.end = end;
                last.unfolded.push_str(rest);
                last.ending = ending;
            }
            _ => lines.push(ContentLine {
                raw: start..end,
                unfolded: body.to_string(),
                fold_break: if ending.is_empty() { "\r\n" } else { ending },
                ending,
            }),
        }
        start = end;
    }
    lines
}

/// Folds a content line at 75 octets (RFC 5545 3.1), never inside a UTF-8 character.
fn fold_line(line: &str, line_break: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    let mut budget = 75;
    let mut used = 0;
    for ch in line.chars() {
        if used + ch.len_utf8() > budget {
            out.push_str(line_break);
            out.push(' ');
            budget = 74;
            used = 0;
        }
        out.push(ch);
        used += ch.len_utf8();
    }
    out
}

/// True when a `CAL-ADDRESS` value (`mailto:` in any case) is `owner_address`, case ignored.
fn names_owner(cal_address: &str, owner_address: &str) -> bool {
    bare_address(cal_address).eq_ignore_ascii_case(bare_address(owner_address))
}

/// The `ATTENDEE` addresses of a `VEVENT`, without `mailto:`. An `ATTENDEE` inside a `VALARM`
/// is the recipient of an email alarm, not a person at the event.
fn vevent_attendee_addresses(props: &[IcsProp]) -> Vec<String> {
    let mut in_alarm = false;
    let mut addresses = Vec::new();
    for (name, _, value) in props {
        match name.as_str() {
            "BEGIN" if value.trim().eq_ignore_ascii_case("VALARM") => in_alarm = true,
            "END" if value.trim().eq_ignore_ascii_case("VALARM") => in_alarm = false,
            "ATTENDEE" if !in_alarm => addresses.push(bare_address(value).to_string()),
            _ => {}
        }
    }
    addresses
}

/// A `CAL-ADDRESS` value without its `mailto:` (in any case).
fn bare_address(cal_address: &str) -> &str {
    let trimmed = cal_address.trim();
    match trimmed.get(..7) {
        Some(scheme) if scheme.eq_ignore_ascii_case("mailto:") => &trimmed[7..],
        _ => trimmed,
    }
}

fn partstat_token(status: RsvpStatus) -> &'static str {
    match status {
        RsvpStatus::NeedsAction => "NEEDS-ACTION",
        RsvpStatus::Accepted => "ACCEPTED",
        RsvpStatus::Tentative => "TENTATIVE",
        RsvpStatus::Declined => "DECLINED",
    }
}

fn with_partstat(line: &str, status: RsvpStatus) -> String {
    let (left, value) = split_name_and_value(line).unwrap_or((line, ""));
    let partstat = format!("PARTSTAT={}", partstat_token(status));
    let mut replaced = false;
    let mut params: Vec<String> = left
        .split(';')
        .map(|param| match param.split_once('=') {
            Some((key, _)) if key.eq_ignore_ascii_case("PARTSTAT") => {
                replaced = true;
                partstat.clone()
            }
            _ => param.to_string(),
        })
        .collect();
    if !replaced {
        params.push(partstat);
    }
    format!("{}:{value}", params.join(";"))
}

fn escape_ics_text(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

fn unescape_ics_text(raw: &str) -> String {
    raw.replace("\\n", "\n")
        .replace("\\N", "\n")
        .replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\\\", "\\")
}

fn unfold_lines(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw_line in raw.replace("\r\n", "\n").split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if let Some(rest) = line.strip_prefix(' ').or_else(|| line.strip_prefix('\t')) {
            if let Some(last) = out.last_mut() {
                last.push_str(rest);
            }
        } else if !line.is_empty() {
            out.push(line.to_string());
        }
    }
    out
}

/// Splits a content line at the first `:` outside a quoted parameter value.
fn split_name_and_value(line: &str) -> Option<(&str, &str)> {
    let mut quoted = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            ':' if !quoted => return Some((&line[..idx], &line[idx + 1..])),
            _ => {}
        }
    }
    None
}

fn parse_property_line(line: &str) -> Option<IcsProp> {
    let (left, value) = split_name_and_value(line)?;
    let mut parts = left.split(';');
    let name = parts.next()?.trim().to_ascii_uppercase();
    let mut params = Vec::new();
    for param in parts {
        if let Some((k, v)) = param.split_once('=') {
            params.push((k.trim().to_ascii_uppercase(), v.trim().to_string()));
        }
    }
    Some((name, params, value.to_string()))
}

#[allow(clippy::too_many_arguments)]
fn expand_vevent(
    props: &[IcsProp],
    zones: &[zone::VTimezone],
    account_id: &AccountId,
    source_calendar_id: &str,
    source_kind: CalendarSourceKind,
    read_only: bool,
    remote_href: Option<&str>,
    etag: Option<&str>,
    owner_address: Option<&str>,
    window_start_secs: i64,
    window_end_secs: i64,
    out: &mut Vec<SourceEventRecord>,
) {
    let uid = find_prop(props, "UID").map(|(_, v)| v.trim().to_string());
    let title = find_prop(props, "SUMMARY")
        .map(|(_, v)| unescape_ics_text(v))
        .unwrap_or_else(|| "(Untitled)".into());
    let description = find_prop(props, "DESCRIPTION").map(|(_, v)| unescape_ics_text(v));
    let location = find_prop(props, "LOCATION").map(|(_, v)| unescape_ics_text(v));
    let organizer_address =
        find_prop(props, "ORGANIZER").map(|(_, value)| bare_address(value).to_string());
    let attendee_addresses = vevent_attendee_addresses(props);
    let owner_attendee = props.iter().find(|(name, _, value)| {
        name == "ATTENDEE" && owner_address.is_some_and(|owner| names_owner(value, owner))
    });
    let rsvp_status = owner_attendee.and_then(|(_, params, _)| {
        params
            .iter()
            .find(|(k, _)| k == "PARTSTAT")
            .and_then(|(_, v)| match v.to_ascii_uppercase().as_str() {
                "ACCEPTED" => Some(RsvpStatus::Accepted),
                "TENTATIVE" => Some(RsvpStatus::Tentative),
                "DECLINED" => Some(RsvpStatus::Declined),
                "NEEDS-ACTION" => Some(RsvpStatus::NeedsAction),
                _ => None,
            })
    });

    let Some((dtstart_params, dtstart_val)) = find_prop(props, "DTSTART") else {
        return;
    };
    let Some(read_start) = parse_ics_datetime(dtstart_params, dtstart_val) else {
        return;
    };
    // The wall-clock time the start is written in and how it becomes an instant. A series
    // steps in that wall-clock time, so it keeps its hour across a daylight-saving change.
    let (base_local, start_clock) = match &read_start {
        IcsDateTime::DateTime(read_as_utc) => (
            read_as_utc.naive_utc(),
            zone::WallClock::of(dtstart_params, dtstart_val, zones),
        ),
        IcsDateTime::Date(day) => (day.and_time(NaiveTime::MIN), zone::WallClock::Utc),
    };
    let parsed_start = match read_start {
        IcsDateTime::DateTime(_) => IcsDateTime::DateTime(start_clock.instant(base_local)),
        date => date,
    };

    let parsed_end =
        find_prop(props, "DTEND").and_then(|(p, v)| parse_fetched_datetime(p, v, zones));

    let mut raw_urls = Vec::new();
    if let Some((_, url_val)) = find_prop(props, "URL") {
        raw_urls.push(url_val.trim().to_string());
    }
    if let Some(loc) = &location {
        extract_urls_from_text(loc, &mut raw_urls);
    }
    if let Some(desc) = &description {
        extract_urls_from_text(desc, &mut raw_urls);
    }

    let (base_start_secs, duration_secs, is_all_day, base_date, end_date) = match parsed_start {
        IcsDateTime::Date(start_d) => {
            let end_d = match parsed_end {
                Some(IcsDateTime::Date(d)) => d,
                _ => start_d + Duration::days(1),
            };
            let start_ts = start_d
                .and_hms_opt(0, 0, 0)
                .map(|ndt| Utc.from_utc_datetime(&ndt).timestamp())
                .unwrap_or(0);
            let end_ts = end_d
                .and_hms_opt(0, 0, 0)
                .map(|ndt| Utc.from_utc_datetime(&ndt).timestamp())
                .unwrap_or(start_ts + 86_400);
            (
                start_ts,
                (end_ts - start_ts).max(86_400),
                true,
                Some(start_d),
                Some(end_d),
            )
        }
        IcsDateTime::DateTime(start_dt) => {
            let end_ts = match parsed_end {
                Some(IcsDateTime::DateTime(dt)) => dt.timestamp(),
                _ => start_dt.timestamp() + 3600,
            };
            (
                start_dt.timestamp(),
                (end_ts - start_dt.timestamp()).max(0),
                false,
                None,
                None,
            )
        }
    };

    let rrule_val = find_prop(props, "RRULE").map(|(_, v)| v);
    let occurrences = match rrule_val.and_then(parse_rrule) {
        Some(rule) => expand_occurrences(
            base_local,
            &start_clock,
            base_date,
            &rule,
            window_start_secs,
            window_end_secs,
        ),
        None => {
            let end_secs = base_start_secs + duration_secs;
            if end_secs >= window_start_secs && base_start_secs <= window_end_secs {
                vec![(base_start_secs, base_date)]
            } else {
                Vec::new()
            }
        }
    };

    let uid_base = uid
        .clone()
        .unwrap_or_else(|| format!("{source_calendar_id}:{base_start_secs}:{title}"));

    for (idx, (occ_start_secs, occ_date)) in occurrences.into_iter().enumerate() {
        let occ_end_secs = occ_start_secs + duration_secs;
        let (all_day_date, all_day_end_date) = if is_all_day {
            let span_days = match (base_date, end_date) {
                (Some(s), Some(e)) => (e - s).num_days().max(1),
                _ => 1,
            };
            let start_str = occ_date.map(|d| d.format("%Y-%m-%d").to_string());
            let end_str = occ_date.map(|d| {
                (d + Duration::days(span_days))
                    .format("%Y-%m-%d")
                    .to_string()
            });
            (start_str, end_str)
        } else {
            (None, None)
        };

        let instance_uid = if rrule_val.is_some() {
            Some(format!("{uid_base}#{occ_start_secs}"))
        } else {
            uid.clone()
        };

        out.push(SourceEventRecord {
            source_id: format!("{source_calendar_id}:{uid_base}:{idx}:{occ_start_secs}"),
            source_calendar_id: source_calendar_id.to_string(),
            account_id: account_id.clone(),
            source_kind,
            ical_uid: instance_uid,
            title: title.clone(),
            start_epoch_secs: occ_start_secs,
            end_epoch_secs: occ_end_secs,
            all_day_date,
            all_day_end_date,
            description: description.clone(),
            location: location.clone(),
            read_only,
            rsvp_status,
            remote_href: remote_href.map(ToString::to_string),
            etag: etag.map(ToString::to_string),
            raw_urls: raw_urls.clone(),
            organizer_address: organizer_address.clone(),
            attendee_addresses: attendee_addresses.clone(),
        });
    }
}

fn find_prop<'a>(props: &'a [IcsProp], name: &str) -> Option<(&'a [IcsParam], &'a str)> {
    props
        .iter()
        .find(|(n, _, _)| n == name)
        .map(|(_, params, val)| (params.as_slice(), val.as_str()))
}

enum IcsDateTime {
    Date(NaiveDate),
    DateTime(DateTime<Utc>),
}

fn parse_ics_datetime(params: &[(String, String)], raw: &str) -> Option<IcsDateTime> {
    let val = raw.trim();
    let is_date_param = params
        .iter()
        .any(|(k, v)| k == "VALUE" && v.eq_ignore_ascii_case("DATE"));

    if is_date_param || (val.len() == 8 && val.chars().all(|c| c.is_ascii_digit())) {
        let d = NaiveDate::parse_from_str(val, "%Y%m%d").ok()?;
        return Some(IcsDateTime::Date(d));
    }

    if let Some(stripped) = val.strip_suffix('Z')
        && let Ok(ndt) = NaiveDateTime::parse_from_str(stripped, "%Y%m%dT%H%M%S")
    {
        return Some(IcsDateTime::DateTime(Utc.from_utc_datetime(&ndt)));
    }

    if let Ok(ndt) = NaiveDateTime::parse_from_str(val, "%Y%m%dT%H%M%S") {
        return Some(IcsDateTime::DateTime(Utc.from_utc_datetime(&ndt)));
    }

    None
}

/// A `DTSTART`/`DTEND` of a fetched event, a local time read in its `TZID` zone.
fn parse_fetched_datetime(
    params: &[IcsParam],
    raw: &str,
    zones: &[zone::VTimezone],
) -> Option<IcsDateTime> {
    match parse_ics_datetime(params, raw)? {
        IcsDateTime::DateTime(read_as_utc) => Some(IcsDateTime::DateTime(
            zone::WallClock::of(params, raw, zones).instant(read_as_utc.naive_utc()),
        )),
        date => Some(date),
    }
}

enum Freq {
    Daily,
    Weekly,
    Monthly,
}

struct RRule {
    freq: Freq,
    interval: u32,
    count: Option<usize>,
    until_secs: Option<i64>,
}

fn parse_rrule(raw: &str) -> Option<RRule> {
    let mut freq = None;
    let mut interval = 1u32;
    let mut count = None;
    let mut until_secs = None;

    for part in raw.trim().split(';') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        match k.trim().to_ascii_uppercase().as_str() {
            "FREQ" => {
                freq = match v.trim().to_ascii_uppercase().as_str() {
                    "DAILY" => Some(Freq::Daily),
                    "WEEKLY" => Some(Freq::Weekly),
                    "MONTHLY" => Some(Freq::Monthly),
                    _ => None,
                };
            }
            "INTERVAL" => {
                interval = v.trim().parse::<u32>().ok().unwrap_or(1).max(1);
            }
            "COUNT" => {
                count = v.trim().parse::<usize>().ok();
            }
            "UNTIL" => {
                until_secs = match parse_ics_datetime(&[], v) {
                    Some(IcsDateTime::DateTime(dt)) => Some(dt.timestamp()),
                    Some(IcsDateTime::Date(d)) => d
                        .and_hms_opt(23, 59, 59)
                        .map(|ndt| Utc.from_utc_datetime(&ndt).timestamp()),
                    None => None,
                };
            }
            _ => {}
        }
    }

    Some(RRule {
        freq: freq?,
        interval,
        count,
        until_secs,
    })
}

fn expand_occurrences(
    base_local: NaiveDateTime,
    clock: &zone::WallClock<'_>,
    base_date: Option<NaiveDate>,
    rule: &RRule,
    window_start_secs: i64,
    window_end_secs: i64,
) -> Vec<(i64, Option<NaiveDate>)> {
    let mut result = Vec::new();

    let max_iterations = rule.count.unwrap_or(400).min(400);
    for step in 0..max_iterations {
        let occ_ts = clock
            .instant(occurrence_start(base_local, rule, step as u32))
            .timestamp();

        if let Some(until) = rule.until_secs
            && occ_ts > until
        {
            break;
        }
        if occ_ts > window_end_secs {
            break;
        }
        if occ_ts >= window_start_secs {
            let occ_date = base_date.map(|d| match rule.freq {
                Freq::Daily => d + Duration::days(i64::from(step as u32 * rule.interval)),
                Freq::Weekly => d + Duration::weeks(i64::from(step as u32 * rule.interval)),
                Freq::Monthly => d + Months::new(step as u32 * rule.interval),
            });
            result.push((occ_ts, occ_date));
        }
    }
    result
}

/// The wall-clock start of occurrence `step` (0 is the first) of a series that starts at `base`.
fn occurrence_start(base: NaiveDateTime, rule: &RRule, step: u32) -> NaiveDateTime {
    match rule.freq {
        Freq::Daily => base + Duration::days(i64::from(step * rule.interval)),
        Freq::Weekly => base + Duration::weeks(i64::from(step * rule.interval)),
        Freq::Monthly => base + Months::new(step * rule.interval),
    }
}

pub(crate) fn extract_urls_from_text(text: &str, out: &mut Vec<String>) {
    for token in text.split_whitespace() {
        let cleaned = token
            .trim_matches(|c: char| matches!(c, '<' | '>' | '"' | '\'' | '(' | ')' | ',' | ';'));
        let lower = cleaned.to_ascii_lowercase();
        if lower.starts_with("https://")
            || lower.starts_with("http://")
            || lower.starts_with("sip:")
            || lower.starts_with("sips:")
        {
            out.push(cleaned.to_string());
        }
    }
}
