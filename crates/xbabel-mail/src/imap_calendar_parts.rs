//! The **Invitation** scan of an IMAP INBOX: which mails carry a calendar part (from
//! `BODYSTRUCTURE`), and only that part's bytes. The INBOX is opened read-only (`EXAMINE`) and
//! read with `BODY.PEEK`, so the mail stays untouched.

use std::io::{Read, Write};

use chrono::{TimeZone, Utc};
use imap_proto::types::{BodyStructure, ContentEncoding, SectionPath};
use xbabel_core::InvitationScanMark;

use crate::invitation_mime::{decode_transfer_encoding, is_calendar_part};

/// Where a scan starts: after `mark` when it still matches the INBOX's `UIDVALIDITY`,
/// otherwise every mail since `since_epoch_secs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvitationScanStart {
    pub since_epoch_secs: i64,
    pub mark: Option<InvitationScanMark>,
}

/// The decoded calendar part of one mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarPart {
    pub message_uid: u32,
    pub calendar_text: String,
}

/// What one scan read, and the mark the next scan starts after.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScannedCalendarParts {
    pub parts: Vec<CalendarPart>,
    pub mark: Option<InvitationScanMark>,
}

/// Scans the INBOX of a logged-in IMAP session.
pub fn scan_calendar_parts<T: Read + Write>(
    session: &mut imap::Session<T>,
    start: &InvitationScanStart,
) -> Result<ScannedCalendarParts, String> {
    let inbox = session
        .examine("INBOX")
        .map_err(|err| format!("IMAP EXAMINE failed: {err}"))?;
    // A mark from another UIDVALIDITY names other mail: search by date again.
    let after = start
        .mark
        .filter(|mark| Some(mark.uid_validity) == inbox.uid_validity)
        .map(|mark| mark.last_uid);
    let query = match after {
        Some(last_uid) => format!("UID {}:*", last_uid.saturating_add(1)),
        None => search_since(start.since_epoch_secs),
    };
    // `n:*` always names the newest mail, even below `n`.
    let mut uids: Vec<u32> = session
        .uid_search(&query)
        .map_err(|err| format!("IMAP SEARCH failed: {err}"))?
        .into_iter()
        .filter(|uid| after.is_none_or(|last_uid| *uid > last_uid))
        .collect();
    uids.sort_unstable();

    let mut parts = Vec::new();
    if !uids.is_empty() {
        let uid_set = uids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let structures = session
            .uid_fetch(&uid_set, "(UID BODYSTRUCTURE)")
            .map_err(|err| format!("IMAP FETCH BODYSTRUCTURE failed: {err}"))?;
        let wanted: Vec<(u32, Vec<u32>, String)> = structures
            .iter()
            .filter_map(|fetch| {
                let (path, encoding) = calendar_part_path(fetch.bodystructure()?)?;
                Some((fetch.uid?, path, encoding))
            })
            .collect();
        for (uid, path, encoding) in wanted {
            let section = path
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(".");
            let fetched = session
                .uid_fetch(uid.to_string(), format!("BODY.PEEK[{section}]"))
                .map_err(|err| format!("IMAP FETCH calendar part failed: {err}"))?;
            let bytes = fetched
                .iter()
                .find_map(|fetch| fetch.section(&SectionPath::Part(path.clone(), None)));
            if let Some(bytes) = bytes {
                parts.push(CalendarPart {
                    message_uid: uid,
                    calendar_text: decode_transfer_encoding(bytes, &encoding),
                });
            }
        }
    }
    Ok(ScannedCalendarParts {
        parts,
        mark: next_mark(inbox.uid_validity, inbox.uid_next, &uids),
    })
}

fn search_since(since_epoch_secs: i64) -> String {
    let since = Utc
        .timestamp_opt(since_epoch_secs, 0)
        .single()
        .map(|day| day.format("%d-%b-%Y").to_string())
        .unwrap_or_default();
    format!("SINCE {since}")
}

/// The highest UID read: one below `UIDNEXT`, or the highest UID found. `None` when the server
/// names no `UIDVALIDITY`: the next scan then searches by date again.
fn next_mark(
    uid_validity: Option<u32>,
    uid_next: Option<u32>,
    uids: &[u32],
) -> Option<InvitationScanMark> {
    let below_next = uid_next.map(|next| next.saturating_sub(1)).unwrap_or(0);
    let highest_found = uids.iter().copied().max().unwrap_or(0);
    Some(InvitationScanMark {
        uid_validity: uid_validity?,
        last_uid: below_next.max(highest_found),
    })
}

/// Part number path and transfer encoding of the first calendar part. A message that is not
/// multipart is its own part 1.
fn calendar_part_path(structure: &BodyStructure<'_>) -> Option<(Vec<u32>, String)> {
    match structure {
        BodyStructure::Multipart { bodies, .. } => {
            bodies.iter().zip(1u32..).find_map(|(body, number)| {
                let (mut path, encoding) = nested_calendar_part(body)?;
                path.insert(0, number);
                Some((path, encoding))
            })
        }
        single => leaf_calendar_encoding(single).map(|encoding| (vec![1], encoding)),
    }
}

fn nested_calendar_part(structure: &BodyStructure<'_>) -> Option<(Vec<u32>, String)> {
    match structure {
        BodyStructure::Multipart { .. } => calendar_part_path(structure),
        leaf => leaf_calendar_encoding(leaf).map(|encoding| (Vec::new(), encoding)),
    }
}

/// The transfer encoding of a leaf part that is a calendar part.
fn leaf_calendar_encoding(structure: &BodyStructure<'_>) -> Option<String> {
    let (common, other) = match structure {
        BodyStructure::Basic { common, other, .. } | BodyStructure::Text { common, other, .. } => {
            (common, other)
        }
        _ => return None,
    };
    let mime_type = format!("{}/{}", common.ty.ty, common.ty.subtype);
    let named = |params: &imap_proto::types::BodyParams<'_>, key: &str| {
        params.as_ref().and_then(|list| {
            list.iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(key))
                .map(|(_, value)| value.to_string())
        })
    };
    let file_name = common
        .disposition
        .as_ref()
        .and_then(|disposition| named(&disposition.params, "FILENAME"))
        .or_else(|| named(&common.ty.params, "NAME"));
    if !is_calendar_part(&mime_type, file_name.as_deref()) {
        return None;
    }
    Some(
        match other.transfer_encoding {
            ContentEncoding::Base64 => "base64",
            ContentEncoding::QuotedPrintable => "quoted-printable",
            ContentEncoding::SevenBit => "7bit",
            ContentEncoding::EightBit => "8bit",
            ContentEncoding::Binary => "binary",
            ContentEncoding::Other(other) => other,
        }
        .to_string(),
    )
}
