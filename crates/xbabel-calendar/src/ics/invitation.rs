//! iTIP (RFC 5546) iCalendar text read as an **Invitation**: `METHOD` on the calendar, the
//! master `VEVENT` with its identity, people, text and time.

use super::{
    IcsDateTime, IcsParam, IcsProp, content_lines, extract_urls_from_text, find_prop,
    parse_ics_datetime, parse_property_line, unescape_ics_text, unfold_lines,
};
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
    let (start_epoch_secs, end_epoch_secs) = event_span(&props)?;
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
fn event_span(props: &[IcsProp]) -> Option<(i64, i64)> {
    let (params, value) = find_prop(props, "DTSTART")?;
    let start = epoch_secs(&parse_ics_datetime(params, value)?);
    let end = find_prop(props, "DTEND")
        .and_then(|(params, value)| parse_ics_datetime(params, value))
        .map(|end| epoch_secs(&end));
    let fallback = match parse_ics_datetime(params, value)? {
        IcsDateTime::Date(_) => start + 86_400,
        IcsDateTime::DateTime(_) => start + 3_600,
    };
    Some((start, end.unwrap_or(fallback)))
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
