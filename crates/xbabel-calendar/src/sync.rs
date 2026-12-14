//! Multi-source calendar sync engine (-30 to +90 days), read-only guards, and write/RSVP dispatch.

use crate::caldav::{
    CalDavEventWrite, answer_caldav_event, decline_caldav_event, fetch_caldav_events,
    put_caldav_event, rsvp_caldav_event,
};
use crate::google::{
    GoogleEventWrite, GoogleOAuthSecret, GoogleWriteResult, answer_google_event,
    decline_google_event, fetch_google_events, find_google_event_by_ical_uid, google_secret_key,
    refresh_access_token, rsvp_google_event, split_google_calendar_source_url, upsert_google_event,
};
use crate::ics::parse_stored_invitation;
use crate::ics_feed::fetch_ics_feed;
use crate::outlook::{
    OutlookEventWrite, OutlookWriteResult, fetch_outlook_calendar_view, outlook_secret_key,
    rsvp_outlook_event, split_outlook_calendar_source_url, upsert_outlook_event,
};
use crate::{SourceEventRecord, merge_calendar_events};
use xbabel_core::{
    AccountId, CalendarProvider, CalendarSourceConfig, CalendarSourceKind, EventCache, Invitation,
    ProviderError, RsvpStatus, SecretStore, UnifiedEvent,
};

pub const SYNC_PAST_DAYS: i64 = 30;
pub const SYNC_FUTURE_DAYS: i64 = 90;
pub const SYNC_INTERVAL_SECS: u64 = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSyncError {
    pub source_id: String,
    pub source_name: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncReport {
    pub synced_sources: usize,
    pub upserted_events: usize,
    pub errors: Vec<SourceSyncError>,
}

struct CalDavCalendarProvider<'a> {
    source: &'a CalendarSourceConfig,
    secrets: &'a dyn SecretStore,
}

struct IcsCalendarProvider<'a> {
    source: &'a CalendarSourceConfig,
}

struct GoogleCalendarProvider<'a> {
    source: &'a CalendarSourceConfig,
    secrets: &'a dyn SecretStore,
}

struct OutlookCalendarProvider<'a> {
    source: &'a CalendarSourceConfig,
    secrets: &'a dyn SecretStore,
}

fn listed(
    records: Result<Vec<SourceEventRecord>, String>,
) -> Result<Vec<UnifiedEvent>, ProviderError> {
    records
        .map(merge_calendar_events)
        .map_err(ProviderError::new)
}

impl CalendarProvider for CalDavCalendarProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_events(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, ProviderError> {
        let username = self.source.username.as_deref().unwrap_or("");
        let secret_key = caldav_secret_key(&self.source.account_id);
        let records = match self.secrets.get_secret(&secret_key) {
            Ok(Some(password)) => fetch_caldav_events(
                &self.source.url,
                username,
                &password,
                &self.source.account_id,
                &self.source.id,
                CalendarSourceKind::CalDav,
                from_epoch_secs,
                to_epoch_secs,
            ),
            Ok(None) => Err(format!(
                "missing CalDAV credential in keyring for {}",
                self.source.account_id.0
            )),
            Err(err) => Err(err.to_string()),
        };
        listed(records)
    }
}

impl CalendarProvider for IcsCalendarProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_events(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, ProviderError> {
        listed(fetch_ics_feed(
            &self.source.url,
            &self.source.account_id,
            &self.source.id,
            from_epoch_secs,
            to_epoch_secs,
        ))
    }
}

impl CalendarProvider for GoogleCalendarProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_events(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, ProviderError> {
        listed(sync_fetch_google(
            self.source,
            self.secrets,
            from_epoch_secs,
            to_epoch_secs,
        ))
    }
}

impl CalendarProvider for OutlookCalendarProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_events(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, ProviderError> {
        listed(
            sync_fetch_outlook(self.source, self.secrets, from_epoch_secs, to_epoch_secs)
                .map(Option::unwrap_or_default),
        )
    }
}

/// Builds the `CalendarProvider` for a configured `CalendarSource`.
pub fn calendar_provider<'a>(
    source: &'a CalendarSourceConfig,
    secrets: &'a dyn SecretStore,
) -> Box<dyn CalendarProvider + 'a> {
    match source.kind {
        CalendarSourceKind::CalDav => Box::new(CalDavCalendarProvider { source, secrets }),
        CalendarSourceKind::IcsFeed => Box::new(IcsCalendarProvider { source }),
        CalendarSourceKind::GoogleCalendar => Box::new(GoogleCalendarProvider { source, secrets }),
        CalendarSourceKind::OutlookTeams => Box::new(OutlookCalendarProvider { source, secrets }),
    }
}

fn records_from_unified(
    source_kind: CalendarSourceKind,
    events: Vec<UnifiedEvent>,
) -> Vec<SourceEventRecord> {
    events
        .into_iter()
        .map(|event| SourceEventRecord {
            source_id: event.id,
            source_calendar_id: event.source_ids.first().cloned().unwrap_or_default(),
            account_id: event
                .source_accounts
                .first()
                .cloned()
                .unwrap_or_else(|| AccountId(String::new())),
            source_kind,
            ical_uid: event.ical_uid,
            title: event.title,
            start_epoch_secs: event.start_epoch_secs,
            end_epoch_secs: event.end_epoch_secs,
            all_day_date: event.all_day_date,
            all_day_end_date: event.all_day_end_date,
            description: event.description,
            location: event.location,
            read_only: event.read_only,
            rsvp_status: event.rsvp_status,
            remote_href: event.remote_href,
            etag: event.etag,
            raw_urls: event
                .meeting_links
                .iter()
                .map(|link| link.url.clone())
                .collect(),
            organizer_address: event.organizer_address,
            attendee_addresses: event.attendee_addresses,
        })
        .collect()
}

pub fn caldav_secret_key(account_id: &AccountId) -> String {
    format!("caldav:{}", account_id.0)
}

pub fn sync_window(now_epoch_secs: i64) -> (i64, i64) {
    let past = SYNC_PAST_DAYS * 86_400;
    let future = SYNC_FUTURE_DAYS * 86_400;
    (now_epoch_secs - past, now_epoch_secs + future)
}

/// The fetch half of a calendar sync. It never touches an `EventCache`, so it runs in the
/// background; the Hub writes it into the store on the UI side.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FetchedCalendar {
    pub events: Vec<UnifiedEvent>,
    /// The **CalendarSource**s fetched without error, in config order.
    pub synced_source_ids: Vec<String>,
    /// The `(start, end)` epoch seconds every source was asked for (`sync_window`).
    pub window: (i64, i64),
    pub errors: Vec<SourceSyncError>,
}

/// Fetches events from enabled `CalendarSource`s without writing them to an `EventCache`
/// (useful for non-blocking background threads).
pub fn fetch_all_enabled_sources(
    sources: &[CalendarSourceConfig],
    secrets: &dyn SecretStore,
    now_epoch_secs: i64,
) -> FetchedCalendar {
    let (window_start, window_end) = sync_window(now_epoch_secs);
    let mut records: Vec<SourceEventRecord> = Vec::new();
    let mut synced_source_ids = Vec::new();
    let mut errors = Vec::new();

    for source in sources.iter().filter(|s| s.enabled) {
        match fetch_source(source, secrets, window_start, window_end) {
            Ok(None) => {}
            Ok(Some(events)) => {
                synced_source_ids.push(source.id.clone());
                records.extend(records_from_unified(source.kind, events));
            }
            Err(err) => errors.push(SourceSyncError {
                source_id: source.id.clone(),
                source_name: source.name.clone(),
                message: err.to_string(),
            }),
        }
    }

    FetchedCalendar {
        events: merge_calendar_events(records),
        synced_source_ids,
        window: (window_start, window_end),
        errors,
    }
}

/// One source's events over the window. `None`: the source was not asked (an Outlook
/// source whose **Account** has no Graph token yet), so nothing it holds may be dropped.
fn fetch_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    window_start: i64,
    window_end: i64,
) -> Result<Option<Vec<UnifiedEvent>>, ProviderError> {
    if source.kind == CalendarSourceKind::OutlookTeams {
        return match sync_fetch_outlook(source, secrets, window_start, window_end) {
            Ok(Some(records)) => Ok(Some(merge_calendar_events(records))),
            Ok(None) => Ok(None),
            Err(err) => Err(ProviderError::new(err)),
        };
    }
    calendar_provider(source, secrets)
        .list_events(window_start, window_end)
        .map(Some)
}

pub fn sync_calendar_sources(
    sources: &[CalendarSourceConfig],
    secrets: &dyn SecretStore,
    cache: &mut dyn EventCache,
    now_epoch_secs: i64,
) -> Result<SyncReport, ProviderError> {
    let FetchedCalendar {
        events,
        synced_source_ids,
        errors,
        ..
    } = fetch_all_enabled_sources(sources, secrets, now_epoch_secs);

    let mut upserted_events = 0usize;
    for event in &events {
        cache.upsert_unified_event(event)?;
        upserted_events += 1;
    }

    Ok(SyncReport {
        synced_sources: synced_source_ids.len(),
        upserted_events,
        errors,
    })
}

pub fn write_event_to_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    event: &CalDavEventWrite,
) -> Result<Option<String>, String> {
    if !source.writable || source.kind == CalendarSourceKind::IcsFeed {
        return Err(format!(
            "Calendar source '{}' is read-only and cannot be modified",
            source.name
        ));
    }

    match source.kind {
        CalendarSourceKind::CalDav => {
            let username = source.username.as_deref().unwrap_or("");
            let password = secrets
                .get_secret(&caldav_secret_key(&source.account_id))
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!(
                        "missing CalDAV credential in keyring for {}",
                        source.account_id.0
                    )
                })?;
            put_caldav_event(&source.url, username, &password, event)
        }
        CalendarSourceKind::GoogleCalendar => {
            let event_id = event
                .remote_href
                .as_deref()
                .and_then(|href| href.rsplit_once("/events/").map(|(_, id)| id.to_string()));
            let res = write_google_event_to_source(
                source,
                secrets,
                &GoogleEventWrite {
                    event_id,
                    ical_uid: event.uid.clone(),
                    title: event.title.clone(),
                    start_epoch_secs: event.start_epoch_secs,
                    end_epoch_secs: event.end_epoch_secs,
                    description: event.description.clone(),
                    location: event.location.clone(),
                    create_meet_link: false,
                },
            )?;
            Ok(Some(res.remote_href))
        }
        CalendarSourceKind::OutlookTeams => {
            let event_id = event
                .remote_href
                .as_deref()
                .and_then(|href| href.rsplit_once("/events/").map(|(_, id)| id.to_string()));
            let res = write_outlook_event_to_source(
                source,
                secrets,
                &OutlookEventWrite {
                    event_id,
                    title: event.title.clone(),
                    start_epoch_secs: event.start_epoch_secs,
                    end_epoch_secs: event.end_epoch_secs,
                    description: event.description.clone(),
                    location: event.location.clone(),
                    create_teams_meeting: false,
                },
            )?;
            Ok(Some(res.remote_href))
        }
        CalendarSourceKind::IcsFeed => Err(format!(
            "write_event_to_source not yet implemented for {:?}",
            source.kind
        )),
    }
}

pub fn write_outlook_event_to_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    event: &OutlookEventWrite,
) -> Result<OutlookWriteResult, String> {
    if !source.writable || source.kind != CalendarSourceKind::OutlookTeams {
        return Err(format!(
            "Calendar source '{}' unterstützt keinen Outlook/Teams-Kalender-Write",
            source.name
        ));
    }
    let (api_base, calendar_id) = split_outlook_calendar_source_url(&source.url)
        .ok_or_else(|| format!("Ungültige Outlook/Teams Source-URL '{}'", source.url))?;
    let access_token = secrets
        .get_secret(&outlook_secret_key(&source.account_id))
        .map_err(|e| e.to_string())?
        .ok_or_else(|| {
            format!(
                "Kein Laufzeit-Graph-Token für Teams-Konto {} aktiv (bitte Teams-Session verbinden)",
                source.account_id.0
            )
        })?;
    upsert_outlook_event(&api_base, &calendar_id, &access_token, event)
}

fn sync_fetch_outlook(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    window_start: i64,
    window_end: i64,
) -> Result<Option<Vec<SourceEventRecord>>, String> {
    let Some(token) = secrets
        .get_secret(&outlook_secret_key(&source.account_id))
        .map_err(|e| e.to_string())?
    else {
        return Ok(None);
    };
    let (api_base, calendar_id) = split_outlook_calendar_source_url(&source.url)
        .ok_or_else(|| format!("Ungültige Outlook/Teams Source-URL '{}'", source.url))?;
    fetch_outlook_calendar_view(
        &api_base,
        &calendar_id,
        &token,
        &source.account_id,
        &source.id,
        window_start,
        window_end,
    )
    .map(Some)
}

pub fn write_google_event_to_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    event: &GoogleEventWrite,
) -> Result<GoogleWriteResult, String> {
    if !source.writable || source.kind != CalendarSourceKind::GoogleCalendar {
        return Err(format!(
            "Calendar source '{}' unterstützt keine beschreibbare Google Calendar API",
            source.name
        ));
    }
    let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
        .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
    let access_token = load_google_access_token(source, secrets)?;
    upsert_google_event(&api_base, &calendar_id, &access_token, event)
}

pub(crate) fn load_google_access_token(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
) -> Result<String, String> {
    let raw = secrets
        .get_secret(&google_secret_key(&source.account_id))
        .map_err(|e| e.to_string())?
        .ok_or_else(|| {
            format!(
                "missing Google OAuth credential in keyring for {}",
                source.account_id.0
            )
        })?;
    let oauth_secret: GoogleOAuthSecret =
        serde_json::from_str(&raw).map_err(|e| format!("Google OAuth-Secret ungültig: {e}"))?;
    let token_resp = refresh_access_token(&oauth_secret)?;
    Ok(token_resp.access_token)
}

fn sync_fetch_google(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    window_start: i64,
    window_end: i64,
) -> Result<Vec<SourceEventRecord>, String> {
    let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
        .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
    let access_token = load_google_access_token(source, secrets)?;
    fetch_google_events(
        &api_base,
        &calendar_id,
        &access_token,
        &source.account_id,
        &source.id,
        window_start,
        window_end,
    )
}

/// Declines an **Invitation** event by removing its copy at `remote_href` from `source`. Hands
/// back the stored iCalendar text it removed (CalDAV); `None` for Google and Outlook.
pub fn decline_on_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    remote_href: &str,
) -> Result<Option<String>, String> {
    match source.kind {
        CalendarSourceKind::CalDav => {
            let password = secrets
                .get_secret(&caldav_secret_key(&source.account_id))
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!(
                        "missing CalDAV credential in keyring for {}",
                        source.account_id.0
                    )
                })?;
            decline_caldav_event(
                remote_href,
                source.username.as_deref().unwrap_or(""),
                &password,
            )
            .map(Some)
        }
        CalendarSourceKind::GoogleCalendar => {
            let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
                .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
            let access_token = load_google_access_token(source, secrets)?;
            let event_id = remote_href
                .rsplit_once("/events/")
                .map(|(_, id)| id)
                .ok_or_else(|| format!("no Google event id in {remote_href}"))?;
            decline_google_event(&api_base, &calendar_id, &access_token, event_id).map(|()| None)
        }
        CalendarSourceKind::OutlookTeams => {
            let (api_base, calendar_id) = split_outlook_calendar_source_url(&source.url)
                .ok_or_else(|| format!("Ungültige Outlook/Teams Source-URL '{}'", source.url))?;
            let access_token = secrets
                .get_secret(&outlook_secret_key(&source.account_id))
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!(
                        "Kein Laufzeit-Graph-Token für Teams-Konto {} aktiv",
                        source.account_id.0
                    )
                })?;
            let event_id = remote_href
                .rsplit_once("/events/")
                .map(|(_, id)| id)
                .ok_or_else(|| format!("no Outlook event id in {remote_href}"))?;
            rsvp_outlook_event(
                &api_base,
                &calendar_id,
                &access_token,
                event_id,
                RsvpStatus::Declined,
            )
            .map(|_| None)
        }
        other => Err(format!("decline_on_source not implemented for {other:?}")),
    }
}

pub fn rsvp_on_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    uid: &str,
    attendee_email: &str,
    status: RsvpStatus,
    remote_href: Option<&str>,
) -> Result<Option<String>, String> {
    if !source.writable || source.kind == CalendarSourceKind::IcsFeed {
        return Err(format!(
            "Calendar source '{}' is read-only and does not support RSVP",
            source.name
        ));
    }

    match source.kind {
        CalendarSourceKind::CalDav => {
            let username = source.username.as_deref().unwrap_or("");
            let password = secrets
                .get_secret(&caldav_secret_key(&source.account_id))
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!(
                        "missing CalDAV credential in keyring for {}",
                        source.account_id.0
                    )
                })?;
            let href = remote_href.unwrap_or(&source.url);
            rsvp_caldav_event(href, username, &password, attendee_email, status)
        }
        CalendarSourceKind::GoogleCalendar => {
            let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
                .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
            let access_token = load_google_access_token(source, secrets)?;
            let event_id = remote_href
                .and_then(|href| href.rsplit_once("/events/").map(|(_, id)| id))
                .unwrap_or(uid);
            let email = source.username.as_deref().unwrap_or(attendee_email);
            let updated_href = rsvp_google_event(
                &api_base,
                &calendar_id,
                &access_token,
                event_id,
                email,
                status,
            )?;
            Ok(Some(updated_href))
        }
        CalendarSourceKind::OutlookTeams => {
            let (api_base, calendar_id) = split_outlook_calendar_source_url(&source.url)
                .ok_or_else(|| format!("Ungültige Outlook/Teams Source-URL '{}'", source.url))?;
            let access_token = secrets
                .get_secret(&outlook_secret_key(&source.account_id))
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!(
                        "Kein Laufzeit-Graph-Token für Teams-Konto {} aktiv",
                        source.account_id.0
                    )
                })?;
            let event_id = remote_href
                .and_then(|href| href.rsplit_once("/events/").map(|(_, id)| id))
                .unwrap_or(uid);
            let updated_href =
                rsvp_outlook_event(&api_base, &calendar_id, &access_token, event_id, status)?;
            Ok(Some(updated_href))
        }
        CalendarSourceKind::IcsFeed => Err(format!(
            "rsvp_on_source not yet implemented for {:?}",
            source.kind
        )),
    }
}

/// Accept or Maybe on the **InvitationCalendar** copy of an **Invitation**: only the owner's own
/// attendee changes. Hands back the answered **Invitation** for the reply to its organizer: read
/// from the stored iCalendar text (CalDAV) or from the Google event; `None` for any other
/// **CalendarSource**, or a stored text that cannot be read.
pub fn answer_invitation_on_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    uid: &str,
    owner_address: &str,
    status: RsvpStatus,
    remote_href: Option<&str>,
) -> Result<Option<Invitation>, String> {
    if source.kind == CalendarSourceKind::GoogleCalendar && source.writable {
        let (api_base, calendar_id) = split_google_calendar_source_url(&source.url)
            .ok_or_else(|| format!("Ungültige Google Calendar Source-URL '{}'", source.url))?;
        let access_token = load_google_access_token(source, secrets)?;
        // A merged event keeps the href of another copy: find this one by its iCalUID.
        let event_id = match remote_href.and_then(|href| href.rsplit_once("/events/")) {
            Some((_, id)) => id.to_string(),
            None => {
                find_google_event_by_ical_uid(&api_base, &calendar_id, &access_token, uid)?
                    .ok_or_else(|| format!("no Google event with iCalUID {uid}"))?
                    .event_id
            }
        };
        return answer_google_event(
            &api_base,
            &calendar_id,
            &access_token,
            &event_id,
            owner_address,
            status,
        )
        .map(Some);
    }
    if source.kind != CalendarSourceKind::CalDav || !source.writable {
        return rsvp_on_source(source, secrets, uid, owner_address, status, remote_href)
            .map(|_| None);
    }
    let password = secrets
        .get_secret(&caldav_secret_key(&source.account_id))
        .map_err(|e| e.to_string())?
        .ok_or_else(|| {
            format!(
                "missing CalDAV credential in keyring for {}",
                source.account_id.0
            )
        })?;
    answer_caldav_event(
        remote_href.unwrap_or(&source.url),
        source.username.as_deref().unwrap_or(""),
        &password,
        owner_address,
        status,
    )
    .map(|answered| parse_stored_invitation(&answered.stored_ics))
}
