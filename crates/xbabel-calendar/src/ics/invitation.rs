//! iTIP (RFC 5546) iCalendar text read as an **Invitation**: `METHOD` on the calendar, the
//! master `VEVENT` with its identity, people, text and time.

use super::zone::{VTimezone, iana_zone_name, parse_zoned_datetime, vtimezones};
use super::{
    IcsDateTime, IcsParam, IcsProp, content_lines, extract_urls_from_text, find_prop,
    occurrence_start, parse_ics_datetime, parse_property_line, parse_rrule, unescape_ics_text,
    unfold_lines,
};
use chrono::DateTime;
use xbabel_core::{
    Invitation, InvitationAttendee, InvitationMethod, MeetingLink, RsvpStatus,
    detect_meeting_platform,
};

/// Reads an iTIP iCalendar text. `None` without `METHOD:REQUEST` or `METHOD:CANCEL`, or
/// without a `VEVENT` that has a `UID`.
pub fn parse_invitation(raw_ics: &str) -> Option<Invitation> {
    read_invitation(raw_ics, None)
}

/// Reads an **Invitation** as its **InvitationCalendar** stores it: without `METHOD`, so it
/// reads as the `REQUEST` it came from. Its `SEQUENCE`, times and the owner's `PARTSTAT` decide
/// what a later **Invitation** with the same UID does.
pub fn parse_stored_invitation(raw_object: &str) -> Option<Invitation> {
    read_invitation(raw_object, Some(InvitationMethod::Request))
}

fn read_invitation(
    raw_ics: &str,
    method_when_absent: Option<InvitationMethod>,
) -> Option<Invitation> {
    let mut method = None;
    let mut depth = 0usize;
    let mut event: Option<Vec<IcsProp>> = None;
    let mut current: Vec<IcsProp> = Vec::new();
    for line in unfold_lines(raw_ics) {
        let Some((name, params, value)) = parse_property_line(&line) else {
            continue;
        };
        match name.as_str() {
            "BEGIN" => {
                depth += 1;
                if value.trim().eq_ignore_ascii_case("VEVENT") {
                    current.clear();
                }
            }
            "END" => {
                if value.trim().eq_ignore_ascii_case("VEVENT") && event.is_none() {
                    event = Some(std::mem::take(&mut current));
                }
                depth = depth.saturating_sub(1);
            }
            "METHOD" if depth == 1 => {
                method = match value.trim().to_ascii_uppercase().as_str() {
                    "REQUEST" => Some(InvitationMethod::Request),
                    "CANCEL" => Some(InvitationMethod::Cancel),
                    _ => None,
                };
            }
            _ if depth == 2 => current.push((name, params, value)),
            _ => {}
        }
    }
    let props = event?;
    let uid = find_prop(&props, "UID")?.1.trim().to_string();
    let sequence = find_prop(&props, "SEQUENCE")
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0);
    let (start_epoch_secs, end_epoch_secs) = event_span(&props, &vtimezones(raw_ics))?;
    let (all_day_date, all_day_end_date) = all_day_dates(&props).unzip();
    let organizer = find_prop(&props, "ORGANIZER");
    Some(Invitation {
        method: method.or(method_when_absent)?,
        uid,
        sequence,
        organizer: organizer.map(|(_, value)| bare_address(value)),
        organizer_name: organizer.and_then(|(params, _)| common_name(params)),
        attendees: props
            .iter()
            .filter(|(name, _, _)| name == "ATTENDEE")
            .map(|(_, params, value)| InvitationAttendee {
                address: bare_address(value),
                name: common_name(params),
                partstat: params
                    .iter()
                    .find(|(key, _)| key == "PARTSTAT")
                    .and_then(|(_, token)| partstat(token)),
            })
            .collect(),
        summary: text(&props, "SUMMARY").unwrap_or_default(),
        description: text(&props, "DESCRIPTION"),
        location: text(&props, "LOCATION"),
        start_epoch_secs,
        end_epoch_secs,
        last_end_epoch_secs: last_end(&props, start_epoch_secs, end_epoch_secs),
        all_day_date,
        all_day_end_date,
        time_zone: find_prop(&props, "DTSTART").and_then(|(params, _)| iana_zone_name(params)),
        meeting_link: meeting_link(&props),
        raw_ics: raw_ics.to_string(),
    })
}

/// A `CAL-ADDRESS` value without its `mailto:` scheme (any case).
fn bare_address(cal_address: &str) -> String {
    let trimmed = cal_address.trim();
    match trimmed.get(..7) {
        Some(scheme) if scheme.eq_ignore_ascii_case("mailto:") => trimmed[7..].to_string(),
        _ => trimmed.to_string(),
    }
}

/// The `CN` parameter, unquoted.
fn common_name(params: &[IcsParam]) -> Option<String> {
    params
        .iter()
        .find(|(key, _)| key == "CN")
        .map(|(_, value)| value.trim_matches('"').to_string())
        .filter(|name| !name.is_empty())
}

fn partstat(token: &str) -> Option<RsvpStatus> {
    match token.trim().to_ascii_uppercase().as_str() {
        "NEEDS-ACTION" => Some(RsvpStatus::NeedsAction),
        "ACCEPTED" => Some(RsvpStatus::Accepted),
        "TENTATIVE" => Some(RsvpStatus::Tentative),
        "DECLINED" => Some(RsvpStatus::Declined),
        _ => None,
    }
}

/// The text without its calendar-level `METHOD` line: a stored CalDAV object must not carry
/// one (RFC 4791 4.1). Every other line stays as it was.
pub fn strip_itip_method(raw_ics: &str) -> String {
    let mut out = String::with_capacity(raw_ics.len());
    let mut depth = 0usize;
    for content_line in content_lines(raw_ics) {
        match parse_property_line(&content_line.unfolded) {
            Some((name, _, _)) if name == "BEGIN" => depth += 1,
            Some((name, _, _)) if name == "END" => depth = depth.saturating_sub(1),
            Some((name, _, _)) if name == "METHOD" && depth == 1 => continue,
            _ => {}
        }
        out.push_str(&raw_ics[content_line.raw]);
    }
    out
}

/// An unescaped `TEXT` property.
fn text(props: &[IcsProp], name: &str) -> Option<String> {
    find_prop(props, name).map(|(_, value)| unescape_ics_text(value))
}

/// `DTSTART` and `DTEND` as epoch seconds. Without `DTEND` a timed event lasts an hour and
/// an all-day event one day.
fn event_span(props: &[IcsProp], zones: &[VTimezone]) -> Option<(i64, i64)> {
    let (params, value) = find_prop(props, "DTSTART")?;
    let parsed_start = parse_zoned_datetime(params, value, zones)?;
    let start = epoch_secs(&parsed_start);
    let end = find_prop(props, "DTEND")
        .and_then(|(params, value)| parse_zoned_datetime(params, value, zones))
        .map(|end| epoch_secs(&end));
    let fallback = match parsed_start {
        IcsDateTime::Date(_) => start + 86_400,
        IcsDateTime::DateTime(_) => start + 3_600,
    };
    Some((start, end.unwrap_or(fallback)))
}

/// The first day and the day after the last of an all-day event (`DTSTART;VALUE=DATE`), as
/// `YYYY-MM-DD`. Without a `DTEND` date it lasts one day.
fn all_day_dates(props: &[IcsProp]) -> Option<(String, String)> {
    let (params, value) = find_prop(props, "DTSTART")?;
    let IcsDateTime::Date(first) = parse_ics_datetime(params, value)? else {
        return None;
    };
    let after_last = match find_prop(props, "DTEND")
        .and_then(|(params, value)| parse_ics_datetime(params, value))
    {
        Some(IcsDateTime::Date(end)) => end,
        _ => first + chrono::Duration::days(1),
    };
    let day = |date: chrono::NaiveDate| date.format("%Y-%m-%d").to_string();
    Some((day(first), day(after_last)))
}

/// True once the last occurrence of the **Invitation**'s event has ended. A series without
/// `UNTIL` or `COUNT` never ends.
pub fn invitation_has_ended(invitation: &Invitation, now_epoch_secs: i64) -> bool {
    invitation
        .last_end_epoch_secs
        .is_some_and(|end| end <= now_epoch_secs)
}

/// When the last occurrence ends: the event's own end; for an `RRULE` with `UNTIL` no later
/// than `UNTIL` plus the event's length, with `COUNT` the end of occurrence `COUNT` counted in
/// whole `FREQ` steps (a `BYDAY` with several days ends sooner, so the series is never counted
/// as ended too early). `None` for a series without an end.
fn last_end(props: &[IcsProp], start: i64, end: i64) -> Option<i64> {
    let Some((_, rrule)) = find_prop(props, "RRULE") else {
        return Some(end);
    };
    // A rule the reader does not expand (`FREQ=YEARLY`, …) is not counted as ended.
    let rule = parse_rrule(rrule)?;
    if let Some(until) = rule.until_secs {
        // The last occurrence starts at or before `UNTIL`.
        return Some(until + (end - start));
    }
    let count = rule.count?.max(1);
    let base = DateTime::from_timestamp(start, 0)?;
    let last_start = occurrence_start(base.naive_utc(), &rule, u32::try_from(count - 1).ok()?);
    Some(last_start.and_utc().timestamp() + (end - start))
}

fn epoch_secs(when: &IcsDateTime) -> i64 {
    match when {
        IcsDateTime::Date(date) => date
            .and_hms_opt(0, 0, 0)
            .map(|midnight| midnight.and_utc().timestamp())
            .unwrap_or(0),
        IcsDateTime::DateTime(moment) => moment.timestamp(),
    }
}

/// Meeting-link carriers in the order they are trusted.
const LINK_PROPERTIES: [&str; 5] = [
    "URL",
    "X-MICROSOFT-SKYPETEAMSMEETINGURL",
    "X-GOOGLE-CONFERENCE",
    "LOCATION",
    "DESCRIPTION",
];

fn meeting_link(props: &[IcsProp]) -> Option<MeetingLink> {
    let mut urls = Vec::new();
    for name in LINK_PROPERTIES {
        if let Some(value) = text(props, name) {
            extract_urls_from_text(&value, &mut urls);
        }
    }
    urls.into_iter()
        .find_map(|url| detect_meeting_platform(&url).map(|platform| MeetingLink { platform, url }))
}
