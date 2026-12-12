//! An **Invitation** written into its **InvitationCalendar**: as a CalDAV object or through
//! the Google Calendar API. A new event starts with the owner's answer open; a later
//! **Invitation** with the same UID replaces it by `SEQUENCE`, and a `CANCEL` removes it.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use crate::caldav::{
    CalDavCreate, create_caldav_object, delete_caldav_object, fetch_caldav_object,
    replace_caldav_object,
};
use crate::google::{
    GoogleStoredEvent, delete_google_event, find_google_event_by_ical_uid,
    google_calendar_source_url, import_google_event, split_google_calendar_source_url,
    update_google_event,
};
use crate::ics::{parse_stored_invitation, set_owner_partstat, strip_itip_method};
use crate::sync::{caldav_secret_key, load_google_access_token};
use xbabel_core::{CalendarSourceConfig, CalendarSourceKind, Invitation, RsvpStatus, SecretStore};

/// Where an **Invitation** event was written, for its later update, cancel or answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationWrite {
    pub calendar_source_id: String,
    pub uid: String,
    /// The CalDAV object URL, or the Google event URL.
    pub href: String,
    /// `false` when the event already lived in the **InvitationCalendar**: it was updated, or
    /// left alone when the **Invitation** was older.
    pub created: bool,
}

/// The iCalendar object a CalDAV **InvitationCalendar** stores: the **Invitation** as it
/// arrived, without `METHOD`, the owner's `PARTSTAT` set to `NEEDS-ACTION`. When no
/// `ATTENDEE` names the owner (an alias), the text stays as it arrived.
pub fn invitation_calendar_object(invitation: &Invitation, owner_address: &str) -> String {
    let object = strip_itip_method(&invitation.raw_ics);
    set_owner_partstat(&object, owner_address, RsvpStatus::NeedsAction).unwrap_or(object)
}

/// What the **InvitationCalendar** already holds under an **Invitation**'s UID.
struct StoredInvitationEvent {
    sequence: u32,
    start_epoch_secs: i64,
    end_epoch_secs: i64,
    owner_status: Option<RsvpStatus>,
}

/// The owner's answer once a later **Invitation** replaces the stored event, or `None` when it
/// leaves the event alone: its `SEQUENCE` is lower than the stored one (it is older). The stored
/// answer stays while start and end stay; a new date or time opens it again (`NEEDS-ACTION`).
fn answer_after_update(
    invitation: &Invitation,
    stored: &StoredInvitationEvent,
) -> Option<RsvpStatus> {
    if invitation.sequence < stored.sequence {
        return None;
    }
    let same_times = stored.start_epoch_secs == invitation.start_epoch_secs
        && stored.end_epoch_secs == invitation.end_epoch_secs;
    Some(
        stored
            .owner_status
            .filter(|_| same_times)
            .unwrap_or(RsvpStatus::NeedsAction),
    )
}

/// A stored CalDAV object read with the **Invitation** parser.
fn stored_caldav_event(stored_ics: &str, owner_address: &str) -> Option<StoredInvitationEvent> {
    let stored = parse_stored_invitation(stored_ics)?;
    Some(StoredInvitationEvent {
        sequence: stored.sequence,
        start_epoch_secs: stored.start_epoch_secs,
        end_epoch_secs: stored.end_epoch_secs,
        owner_status: stored
            .attendees
            .iter()
            .find(|attendee| attendee.address.eq_ignore_ascii_case(owner_address))
            .and_then(|attendee| attendee.partstat),
    })
}

fn stored_google_event(stored: &GoogleStoredEvent, owner_address: &str) -> StoredInvitationEvent {
    StoredInvitationEvent {
        sequence: stored.sequence,
        start_epoch_secs: stored.start_epoch_secs,
        end_epoch_secs: stored.end_epoch_secs,
        owner_status: stored
            .attendees
            .iter()
            .find(|(address, _)| address.eq_ignore_ascii_case(owner_address))
            .and_then(|(_, status)| *status),
    }
}

/// The CalDAV object URL of an **Invitation** in a calendar collection: the UID with every
/// character outside `A-Z a-z 0-9 - _` replaced by `-`.
pub fn invitation_object_url(calendar_url: &str, uid: &str) -> String {
    let name: String = uid
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    format!("{}/{name}.ics", calendar_url.trim_end_matches('/'))
}

/// Writes a `METHOD:REQUEST` **Invitation** into its **InvitationCalendar**. A new UID is
/// created (`created: true`). An event with that UID that already lives there is replaced,
/// unless the **Invitation**'s `SEQUENCE` is lower than the stored one
/// (`answer_after_update`).
pub fn write_invitation_to_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    invitation: &Invitation,
    owner_address: &str,
) -> Result<InvitationWrite, String> {
    if !source.writable {
        return Err(format!(
            "Calendar source '{}' is read-only and cannot be modified",
            source.name
        ));
    }
    let (href, created) = match source.kind {
        CalendarSourceKind::CalDav => {
            write_caldav_invitation(source, secrets, invitation, owner_address)?
        }
        CalendarSourceKind::GoogleCalendar => {
            write_google_invitation(source, secrets, invitation, owner_address)?
        }
        other => {
            return Err(format!(
                "write_event_to_source not yet implemented for {other:?}"
            ));
        }
    };
    Ok(InvitationWrite {
        calendar_source_id: source.id.clone(),
        uid: invitation.uid.clone(),
        href,
        created,
    })
}

/// Create-only PUT first; when the UID is already there (412), GET it with its ETag and
/// replace it with `If-Match`.
fn write_caldav_invitation(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    invitation: &Invitation,
    owner_address: &str,
) -> Result<(String, bool), String> {
    let password = caldav_password(source, secrets)?;
    let href = invitation_object_url(&source.url, &invitation.uid);
    let username = source.username.as_deref().unwrap_or("");
    let object = invitation_calendar_object(invitation, owner_address);
    if let CalDavCreate::Created { .. } = create_caldav_object(&href, username, &password, &object)?
    {
        return Ok((href, true));
    }
    let Some(stored) = fetch_caldav_object(&href, username, &password)? else {
        return Ok((href, false));
    };
    // A stored object the parser cannot read is replaced, its answer opened again.
    let answer = match stored_caldav_event(&stored.ics, owner_address) {
        Some(stored_event) => answer_after_update(invitation, &stored_event),
        None => Some(RsvpStatus::NeedsAction),
    };
    if let Some(answer) = answer {
        let object = strip_itip_method(&invitation.raw_ics);
        let object = set_owner_partstat(&object, owner_address, answer).unwrap_or(object);
        replace_caldav_object(&href, username, &password, stored.etag.as_deref(), &object)?;
    }
    Ok((href, false))
}

/// Google keeps one event per `iCalUID`: look it up, then import a new one or update the
/// stored one.
fn write_google_invitation(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    invitation: &Invitation,
    owner_address: &str,
) -> Result<(String, bool), String> {
    let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
        .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
    let access_token = load_google_access_token(source, secrets)?;
    let Some(stored) =
        find_google_event_by_ical_uid(&api_base, &calendar_id, &access_token, &invitation.uid)?
    else {
        let body = google_import_body(invitation, owner_address, RsvpStatus::NeedsAction)?;
        let written = import_google_event(&api_base, &calendar_id, &access_token, &body)?;
        return Ok((written.remote_href, true));
    };
    let href = format!(
        "{}/events/{}",
        google_calendar_source_url(&api_base, &calendar_id),
        stored.event_id
    );
    if let Some(answer) =
        answer_after_update(invitation, &stored_google_event(&stored, owner_address))
    {
        let body = google_import_body(invitation, owner_address, answer)?;
        update_google_event(
            &api_base,
            &calendar_id,
            &access_token,
            &stored.event_id,
            &body,
        )?;
    }
    Ok((href, false))
}

/// Removes the event of a `METHOD:CANCEL` **Invitation** from its **InvitationCalendar**.
/// `false` when no event with that UID lives there: nothing to remove.
pub fn cancel_invitation_in_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    invitation: &Invitation,
) -> Result<bool, String> {
    match source.kind {
        CalendarSourceKind::CalDav => {
            let password = caldav_password(source, secrets)?;
            let href = invitation_object_url(&source.url, &invitation.uid);
            let username = source.username.as_deref().unwrap_or("");
            let Some(stored) = fetch_caldav_object(&href, username, &password)? else {
                return Ok(false);
            };
            delete_caldav_object(&href, username, &password, stored.etag.as_deref())?;
            Ok(true)
        }
        CalendarSourceKind::GoogleCalendar => {
            let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
                .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
            let access_token = load_google_access_token(source, secrets)?;
            let Some(stored) = find_google_event_by_ical_uid(
                &api_base,
                &calendar_id,
                &access_token,
                &invitation.uid,
            )?
            else {
                return Ok(false);
            };
            delete_google_event(&api_base, &calendar_id, &access_token, &stored.event_id)?;
            Ok(true)
        }
        other => Err(format!(
            "cancel_invitation_in_source not yet implemented for {other:?}"
        )),
    }
}

fn caldav_password(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
) -> Result<String, String> {
    secrets
        .get_secret(&caldav_secret_key(&source.account_id))
        .map_err(|err| err.to_string())?
        .ok_or_else(|| {
            format!(
                "missing CalDAV credential in keyring for {}",
                source.account_id.0
            )
        })
}

/// The `events.import` (and `events.update`) body: the **Invitation** with every attendee, the
/// owner's answer `owner_status`. A join URL that neither description nor location names is
/// appended to the description.
fn google_import_body(
    invitation: &Invitation,
    owner_address: &str,
    owner_status: RsvpStatus,
) -> Result<Value, String> {
    let moment = |epoch_secs: i64| {
        let at = DateTime::<Utc>::from_timestamp(epoch_secs, 0)
            .ok_or_else(|| format!("Ungültiger Zeitpunkt {epoch_secs}"))?;
        let mut moment = json!({ "dateTime": at.to_rfc3339() });
        if let Some(zone) = &invitation.time_zone {
            moment["timeZone"] = json!(zone);
        }
        Ok::<Value, String>(moment)
    };
    let attendees: Vec<Value> = invitation
        .attendees
        .iter()
        .map(|attendee| {
            let status = if attendee.address.eq_ignore_ascii_case(owner_address) {
                owner_status
            } else {
                attendee.partstat.unwrap_or(RsvpStatus::NeedsAction)
            };
            let mut entry = json!({
                "email": attendee.address,
                "responseStatus": google_response_status(status),
            });
            if let Some(name) = &attendee.name {
                entry["displayName"] = json!(name);
            }
            entry
        })
        .collect();
    let mut body = json!({
        "iCalUID": invitation.uid,
        "sequence": invitation.sequence,
        "summary": invitation.summary,
        "start": moment(invitation.start_epoch_secs)?,
        "end": moment(invitation.end_epoch_secs)?,
        "attendees": attendees,
    });
    // An all-day event is a `date` on Google, not a midnight `dateTime`.
    if let (Some(first), Some(after_last)) =
        (&invitation.all_day_date, &invitation.all_day_end_date)
    {
        body["start"] = json!({ "date": first });
        body["end"] = json!({ "date": after_last });
    }
    if let Some(organizer) = &invitation.organizer {
        body["organizer"] = json!({ "email": organizer });
        if let Some(name) = &invitation.organizer_name {
            body["organizer"]["displayName"] = json!(name);
        }
    }
    if let Some(description) = description_with_link(invitation) {
        body["description"] = json!(description);
    }
    if let Some(location) = &invitation.location {
        body["location"] = json!(location);
    }
    Ok(body)
}

fn description_with_link(invitation: &Invitation) -> Option<String> {
    let description = invitation.description.clone();
    let Some(link) = &invitation.meeting_link else {
        return description;
    };
    let named = |text: &Option<String>| text.as_deref().is_some_and(|t| t.contains(&link.url));
    if named(&invitation.description) || named(&invitation.location) {
        return description;
    }
    Some(match description {
        Some(text) => format!("{text}\n\n{}", link.url),
        None => link.url.clone(),
    })
}

fn google_response_status(status: RsvpStatus) -> &'static str {
    match status {
        RsvpStatus::NeedsAction => "needsAction",
        RsvpStatus::Accepted => "accepted",
        RsvpStatus::Tentative => "tentative",
        RsvpStatus::Declined => "declined",
    }
}
