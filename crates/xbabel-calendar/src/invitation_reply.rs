//! The iTIP `METHOD:REPLY` (RFC 5546 3.2.3) to an **Invitation**: what the organizer's calendar
//! needs to match the answer (`UID`, `SEQUENCE`, times, `ORGANIZER`) and only the owner's own
//! `ATTENDEE` with the chosen `PARTSTAT`. Other attendees, description and alarms stay out.

use chrono::{DateTime, Utc};
use xbabel_core::{Invitation, RsvpStatus};

/// The REPLY of `owner_address` to `invitation`, stamped `DTSTAMP` at `answered_at_epoch_secs`.
/// `None` when the **Invitation** names no organizer or no `ATTENDEE` that is the owner.
pub fn invitation_reply(
    invitation: &Invitation,
    owner_address: &str,
    status: RsvpStatus,
    answered_at_epoch_secs: i64,
) -> Option<String> {
    let organizer = invitation.organizer.as_deref()?;
    let owner = invitation
        .attendees
        .iter()
        .find(|attendee| attendee.address.eq_ignore_ascii_case(owner_address))?;
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//xbabel//Invitation reply//EN".to_string(),
        "METHOD:REPLY".to_string(),
        "BEGIN:VEVENT".to_string(),
        format!("UID:{}", invitation.uid),
        format!("SEQUENCE:{}", invitation.sequence),
        format!("DTSTAMP:{}", utc_stamp(answered_at_epoch_secs)),
        time_line(
            "DTSTART",
            invitation.all_day_date.as_deref(),
            invitation.start_epoch_secs,
        ),
        time_line(
            "DTEND",
            invitation.all_day_end_date.as_deref(),
            invitation.end_epoch_secs,
        ),
        format!("SUMMARY:{}", escape_text(&invitation.summary)),
        format!(
            "ORGANIZER{}:mailto:{organizer}",
            common_name(invitation.organizer_name.as_deref())
        ),
        format!(
            "ATTENDEE{};PARTSTAT={}:mailto:{}",
            common_name(owner.name.as_deref()),
            partstat(status),
            owner.address
        ),
        "END:VEVENT".to_string(),
        "END:VCALENDAR".to_string(),
    ];
    lines.iter_mut().for_each(|line| *line = fold(line));
    Some(lines.join("\r\n") + "\r\n")
}

/// An all-day day (`YYYY-MM-DD`) as `VALUE=DATE`, any other time as UTC.
fn time_line(name: &str, all_day: Option<&str>, epoch_secs: i64) -> String {
    match all_day {
        Some(day) => format!("{name};VALUE=DATE:{}", day.replace('-', "")),
        None => format!("{name}:{}", utc_stamp(epoch_secs)),
    }
}

fn utc_stamp(epoch_secs: i64) -> String {
    DateTime::<Utc>::from_timestamp(epoch_secs, 0)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

/// `;CN=…`, quoted when the name holds a character that ends a parameter (RFC 5545 3.2).
fn common_name(name: Option<&str>) -> String {
    match name.map(|name| name.replace('"', "")) {
        Some(name) if name.contains([':', ';', ',']) => format!(";CN=\"{name}\""),
        Some(name) => format!(";CN={name}"),
        None => String::new(),
    }
}

fn partstat(status: RsvpStatus) -> &'static str {
    match status {
        RsvpStatus::NeedsAction => "NEEDS-ACTION",
        RsvpStatus::Accepted => "ACCEPTED",
        RsvpStatus::Tentative => "TENTATIVE",
        RsvpStatus::Declined => "DECLINED",
    }
}

/// TEXT value escaping (RFC 5545 3.3.11).
fn escape_text(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

/// Folds a content line at 75 octets (RFC 5545 3.1), never inside a UTF-8 character.
fn fold(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    let mut budget = 75;
    let mut used = 0;
    for ch in line.chars() {
        if used + ch.len_utf8() > budget {
            out.push_str("\r\n ");
            budget = 74;
            used = 0;
        }
        out.push(ch);
        used += ch.len_utf8();
    }
    out
}
