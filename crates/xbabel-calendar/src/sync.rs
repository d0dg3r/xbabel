//! Multi-source calendar sync engine (-30 to +90 days), read-only guards, and write/RSVP dispatch.

use crate::caldav::{CalDavEventWrite, fetch_caldav_events, put_caldav_event, rsvp_caldav_event};
use crate::ics_feed::fetch_ics_feed;
use crate::{SourceEventRecord, merge_calendar_events};
use xbabel_core::{AccountId, CalendarSourceKind, RsvpStatus, UnifiedEvent};
use xbabel_store::{CalendarSourceConfig, HubConfig, HubStore, SecretStore, StoreError};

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

pub fn caldav_secret_key(account_id: &AccountId) -> String {
    format!("caldav:{}", account_id.0)
}

pub fn sync_window(now_epoch_secs: i64) -> (i64, i64) {
    let past = SYNC_PAST_DAYS * 86_400;
    let future = SYNC_FUTURE_DAYS * 86_400;
    (now_epoch_secs - past, now_epoch_secs + future)
}

/// Fetches events from enabled `CalendarSource`s without requiring a mutable `HubStore`
/// (useful for non-blocking background threads).
pub fn fetch_all_enabled_sources(
    config: &HubConfig,
    secrets: &dyn SecretStore,
    now_epoch_secs: i64,
) -> (Vec<UnifiedEvent>, usize, Vec<SourceSyncError>) {
    let (window_start, window_end) = sync_window(now_epoch_secs);
    let mut records: Vec<SourceEventRecord> = Vec::new();
    let mut synced_sources = 0usize;
    let mut errors = Vec::new();

    for source in config.calendar_sources.iter().filter(|s| s.enabled) {
        let fetch_res = match source.kind {
            CalendarSourceKind::CalDav => {
                let username = source.username.as_deref().unwrap_or("");
                let secret_key = caldav_secret_key(&source.account_id);
                match secrets.get_secret(&secret_key) {
                    Ok(Some(password)) => fetch_caldav_events(
                        &source.url,
                        username,
                        &password,
                        &source.account_id,
                        &source.id,
                        CalendarSourceKind::CalDav,
                        window_start,
                        window_end,
                    ),
                    Ok(None) => Err(format!(
                        "missing CalDAV credential in keyring for {}",
                        source.account_id.0
                    )),
                    Err(err) => Err(err.to_string()),
                }
            }
            CalendarSourceKind::IcsFeed => fetch_ics_feed(
                &source.url,
                &source.account_id,
                &source.id,
                window_start,
                window_end,
            ),
            CalendarSourceKind::GoogleCalendar | CalendarSourceKind::OutlookTeams => continue,
        };

        match fetch_res {
            Ok(mut recs) => {
                synced_sources += 1;
                records.append(&mut recs);
            }
            Err(message) => errors.push(SourceSyncError {
                source_id: source.id.clone(),
                source_name: source.name.clone(),
                message,
            }),
        }
    }

    let unified = merge_calendar_events(records);
    (unified, synced_sources, errors)
}

pub fn sync_calendar_sources(
    config: &HubConfig,
    secrets: &dyn SecretStore,
    store: &mut dyn HubStore,
    now_epoch_secs: i64,
) -> Result<SyncReport, StoreError> {
    let (unified, synced_sources, errors) =
        fetch_all_enabled_sources(config, secrets, now_epoch_secs);

    let mut upserted_events = 0usize;
    for event in &unified {
        store.upsert_unified_event(event)?;
        upserted_events += 1;
    }

    Ok(SyncReport {
        synced_sources,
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
            "CalendarSource '{}' is read-only and cannot be modified",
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
        _ => Err(format!(
            "write_event_to_source not yet implemented for {:?}",
            source.kind
        )),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn rsvp_on_source(
    source: &CalendarSourceConfig,
    secrets: &dyn SecretStore,
    uid: &str,
    title: &str,
    start_epoch_secs: i64,
    end_epoch_secs: i64,
    attendee_email: &str,
    status: RsvpStatus,
    remote_href: Option<&str>,
) -> Result<Option<String>, String> {
    if !source.writable || source.kind == CalendarSourceKind::IcsFeed {
        return Err(format!(
            "CalendarSource '{}' is read-only and does not support RSVP",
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
            rsvp_caldav_event(
                href,
                username,
                &password,
                uid,
                title,
                start_epoch_secs,
                end_epoch_secs,
                attendee_email,
                status,
            )
        }
        _ => Err(format!(
            "rsvp_on_source not yet implemented for {:?}",
            source.kind
        )),
    }
}
