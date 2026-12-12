//! An **Invitation** written into its **InvitationCalendar**: as a CalDAV object or through
//! the Google Calendar import, with the owner's answer still open.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use crate::caldav::{CalDavCreate, create_caldav_object};
use crate::google::{import_google_event, split_google_calendar_source_url};
use crate::ics::{set_owner_partstat, strip_itip_method};
use crate::sync::{caldav_secret_key, load_google_access_token};
use xbabel_core::{CalendarSourceConfig, CalendarSourceKind, Invitation, RsvpStatus, SecretStore};

/// Where an **Invitation** event was written, for its later update, cancel or answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationWrite {
    pub calendar_source_id: String,
    pub uid: String,
    /// The CalDAV object URL, or the Google event URL.
    pub href: String,
    /// `false` when the event already lived in the **InvitationCalendar** and was left alone.
    pub created: bool,
}

/// The iCalendar object a CalDAV **InvitationCalendar** stores: the **Invitation** as it
/// arrived, without `METHOD`, the owner's `PARTSTAT` set to `NEEDS-ACTION`. When no
/// `ATTENDEE` names the owner (an alias), the text stays as it arrived.
pub fn invitation_calendar_object(invitation: &Invitation, owner_address: &str) -> String {
    let object = strip_itip_method(&invitation.raw_ics);
    set_owner_partstat(&object, owner_address, RsvpStatus::NeedsAction).unwrap_or(object)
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

/// Writes a new **Invitation** into its **InvitationCalendar**. An event with the same UID that
/// already lives there stays as it is (`created: false`); updates are a later step.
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
    match source.kind {
        CalendarSourceKind::CalDav => {
            let password = secrets
                .get_secret(&caldav_secret_key(&source.account_id))
                .map_err(|err| err.to_string())?
                .ok_or_else(|| {
                    format!(
                        "missing CalDAV credential in keyring for {}",
                        source.account_id.0
                    )
                })?;
            let href = invitation_object_url(&source.url, &invitation.uid);
            let created = create_caldav_object(
                &href,
                source.username.as_deref().unwrap_or(""),
                &password,
                &invitation_calendar_object(invitation, owner_address),
            )?;
            Ok(InvitationWrite {
                calendar_source_id: source.id.clone(),
                uid: invitation.uid.clone(),
                href,
                created: matches!(created, CalDavCreate::Created { .. }),
            })
        }
        CalendarSourceKind::GoogleCalendar => {
            let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
                .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
            let access_token = load_google_access_token(source, secrets)?;
            let written = import_google_event(
                &api_base,
                &calendar_id,
                &access_token,
                &google_import_body(invitation, owner_address)?,
            )?;
            Ok(InvitationWrite {
                calendar_source_id: source.id.clone(),
                uid: invitation.uid.clone(),
                href: written.remote_href,
                created: true,
            })
        }
        other => Err(format!(
            "write_event_to_source not yet implemented for {other:?}"
        )),
    }
}

/// The `events.import` body: the **Invitation** with every attendee, the owner's answer open.
/// A join URL that neither description nor location names is appended to the description.
fn google_import_body(invitation: &Invitation, owner_address: &str) -> Result<Value, String> {
    let moment = |epoch_secs: i64| {
        DateTime::<Utc>::from_timestamp(epoch_secs, 0)
            .map(|at| json!({ "dateTime": at.to_rfc3339() }))
            .ok_or_else(|| format!("Ungültiger Zeitpunkt {epoch_secs}"))
    };
    let attendees: Vec<Value> = invitation
        .attendees
        .iter()
        .map(|attendee| {
            let status = if attendee.address.eq_ignore_ascii_case(owner_address) {
                RsvpStatus::NeedsAction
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
