//! Microsoft Graph Outlook/Teams `calendarView` sync, online-meeting creation, and RSVP.

use std::time::Duration;

use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use reqwest::blocking::Client;
use serde_json::{Value, json};
use url::Url;
use xbabel_core::{AccountId, CalendarSourceKind, RsvpStatus};

use crate::SourceEventRecord;
use crate::ics::extract_urls_from_text;

pub const OUTLOOK_GRAPH_API_BASE: &str = "https://graph.microsoft.com/v1.0/me";
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);
/// The most `calendarView` pages one fetch reads. A Graph that keeps sending
/// `@odata.nextLink` past this fails the fetch rather than looping.
const MAX_PAGES: usize = 50;

pub fn outlook_secret_key(account_id: &AccountId) -> String {
    xbabel_core::outlook_graph_secret_key(account_id)
}

/// Graph rejected the keyring Bearer as expired or otherwise unusable for calendar sync.
pub fn outlook_token_lifetime_invalid(message: &str) -> bool {
    message.contains("InvalidAuthenticationToken")
        || message.contains("Invalid token lifetime")
        || (message.contains("ErrorAccessDenied")
            && message.contains("Calendars.Read")
            && message.contains("Files.ReadWrite"))
}

pub fn outlook_calendar_source_url(api_base: &str, calendar_id: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(calendar_id.as_bytes()).collect();
    format!("{}/calendars/{}", api_base.trim_end_matches('/'), encoded)
}

pub fn split_outlook_calendar_source_url(source_url: &str) -> Option<(String, String)> {
    let (base, encoded_id) = source_url.rsplit_once("/calendars/")?;
    let decoded = url::form_urlencoded::parse(format!("id={encoded_id}").as_bytes())
        .next()
        .map(|(_, val)| val.into_owned())
        .unwrap_or_else(|| encoded_id.to_string());
    Some((base.to_string(), decoded))
}

fn http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("xbabel/0.1 (OutlookTeams)")
        .timeout(HTTP_TIMEOUT)
        .build()
        .map_err(|err| format!("HTTP-Client initialisieren fehlgeschlagen: {err}"))
}

#[allow(clippy::too_many_arguments)]
pub fn fetch_outlook_calendar_view(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    account_id: &AccountId,
    source_id: &str,
    window_start_epoch: i64,
    window_end_epoch: i64,
) -> Result<Vec<SourceEventRecord>, String> {
    let base = if calendar_id == "primary" {
        api_base.trim_end_matches('/').to_string()
    } else {
        outlook_calendar_source_url(api_base, calendar_id)
    };
    let mut url = Url::parse(&format!("{base}/calendarView"))
        .map_err(|err| format!("Outlook calendarView URL ungültig: {err}"))?;
    let start_iso = DateTime::<Utc>::from_timestamp(window_start_epoch, 0)
        .unwrap_or_else(Utc::now)
        .to_rfc3339();
    let end_iso = DateTime::<Utc>::from_timestamp(window_end_epoch, 0)
        .unwrap_or_else(Utc::now)
        .to_rfc3339();
    url.query_pairs_mut()
        .append_pair("startDateTime", &start_iso)
        .append_pair("endDateTime", &end_iso)
        .append_pair("$top", "250");

    let mut items = Vec::new();
    let mut page_url = url.to_string();
    for _ in 0..MAX_PAGES {
        let page = get_calendar_view_page(&page_url, access_token)?;
        items.extend(page["value"].as_array().cloned().unwrap_or_default());
        match page["@odata.nextLink"].as_str() {
            Some(next_link) => page_url = next_link.to_string(),
            None => {
                return Ok(outlook_records(
                    items,
                    api_base,
                    calendar_id,
                    account_id,
                    source_id,
                ));
            }
        }
    }
    Err(format!(
        "Outlook calendarView: nach {MAX_PAGES} Seiten noch ein @odata.nextLink"
    ))
}

fn outlook_records(
    items: Vec<Value>,
    api_base: &str,
    calendar_id: &str,
    account_id: &AccountId,
    source_id: &str,
) -> Vec<SourceEventRecord> {
    let mut records = Vec::new();
    let cal_root = outlook_calendar_source_url(api_base, calendar_id);

    for item in items {
        if item["isCancelled"].as_bool() == Some(true) {
            continue;
        }
        let Some(event_id) = item["id"].as_str() else {
            continue;
        };
        let is_all_day = item["isAllDay"].as_bool().unwrap_or(false);
        let (start_epoch_secs, end_epoch_secs, all_day_date, all_day_end_date) =
            parse_outlook_times(&item["start"], &item["end"], is_all_day);
        if start_epoch_secs == 0 && all_day_date.is_none() {
            continue;
        }

        let description = item["bodyPreview"]
            .as_str()
            .or_else(|| item["body"]["content"].as_str())
            .map(ToOwned::to_owned);
        let location = item["location"]["displayName"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);

        let mut raw_urls = Vec::new();
        if let Some(join_url) = item["onlineMeeting"]["joinUrl"].as_str() {
            raw_urls.push(join_url.to_string());
        }
        if let Some(join_url) = item["onlineMeetingUrl"].as_str() {
            raw_urls.push(join_url.to_string());
        }
        if let Some(desc) = &description {
            extract_urls_from_text(desc, &mut raw_urls);
        }
        if let Some(loc) = &location {
            extract_urls_from_text(loc, &mut raw_urls);
        }

        let rsvp_status = item["responseStatus"]["response"]
            .as_str()
            .and_then(map_outlook_rsvp);

        records.push(SourceEventRecord {
            source_id: event_id.to_string(),
            source_calendar_id: source_id.to_string(),
            account_id: account_id.clone(),
            source_kind: CalendarSourceKind::OutlookTeams,
            ical_uid: item["iCalUId"]
                .as_str()
                .map(ToOwned::to_owned)
                .or_else(|| Some(event_id.to_string())),
            title: item["subject"]
                .as_str()
                .unwrap_or("(Ohne Titel)")
                .to_string(),
            start_epoch_secs,
            end_epoch_secs,
            all_day_date,
            all_day_end_date,
            description,
            location,
            read_only: false,
            rsvp_status,
            remote_href: Some(format!("{cal_root}/events/{event_id}")),
            etag: item["changeKey"].as_str().map(ToOwned::to_owned),
            raw_urls,
            organizer_address: None,
            attendee_addresses: Vec::new(),
        });
    }
    records
}

/// One `calendarView` page: the window's first URL or a `@odata.nextLink`, read as-is.
fn get_calendar_view_page(url: &str, access_token: &str) -> Result<Value, String> {
    let resp = http_client()?
        .get(url)
        .bearer_auth(access_token)
        .header("Prefer", "outlook.timezone=\"UTC\"")
        .send()
        .map_err(|err| format!("Outlook calendarView HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Outlook calendarView Antwort lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Outlook calendarView HTTP {}: {body}",
            status.as_u16()
        ));
    }
    serde_json::from_str(&body).map_err(|err| format!("Outlook calendarView JSON ungültig: {err}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlookEventWrite {
    pub event_id: Option<String>,
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub description: Option<String>,
    pub location: Option<String>,
    pub create_teams_meeting: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlookWriteResult {
    pub event_id: String,
    pub remote_href: String,
    pub teams_join_url: Option<String>,
}

pub fn upsert_outlook_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event: &OutlookEventWrite,
) -> Result<OutlookWriteResult, String> {
    let base = outlook_calendar_source_url(api_base, calendar_id);
    let url = match &event.event_id {
        Some(id) => format!("{base}/events/{id}"),
        None => format!("{base}/events"),
    };

    let start_iso = DateTime::<Utc>::from_timestamp(event.start_epoch_secs, 0)
        .ok_or_else(|| String::from("Ungültiger Start-Timestamp"))?
        .format("%Y-%m-%dT%H:%M:%S")
        .to_string();
    let end_iso = DateTime::<Utc>::from_timestamp(event.end_epoch_secs, 0)
        .ok_or_else(|| String::from("Ungültiger End-Timestamp"))?
        .format("%Y-%m-%dT%H:%M:%S")
        .to_string();

    let mut payload = json!({
        "subject": event.title,
        "start": { "dateTime": start_iso, "timeZone": "UTC" },
        "end": { "dateTime": end_iso, "timeZone": "UTC" },
    });
    if let Some(desc) = &event.description {
        payload["body"] = json!({ "contentType": "text", "content": desc });
    }
    if let Some(loc) = &event.location {
        payload["location"] = json!({ "displayName": loc });
    }
    if event.create_teams_meeting {
        payload["isOnlineMeeting"] = json!(true);
        payload["onlineMeetingProvider"] = json!("teamsForBusiness");
    }

    let client = http_client()?;
    let req = if event.event_id.is_some() {
        client.patch(&url)
    } else {
        client.post(&url)
    };
    let resp = req
        .bearer_auth(access_token)
        .header("Content-Type", "application/json")
        .body(payload.to_string())
        .send()
        .map_err(|err| format!("Outlook Event-Write HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Outlook Event-Write lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Outlook Event-Write HTTP {}: {body}",
            status.as_u16()
        ));
    }

    let parsed: Value = serde_json::from_str(&body)
        .map_err(|err| format!("Outlook Event-Write JSON ungültig: {err}"))?;
    let event_id = parsed["id"]
        .as_str()
        .or(event.event_id.as_deref())
        .unwrap_or("")
        .to_string();
    let teams_join_url = parsed["onlineMeeting"]["joinUrl"]
        .as_str()
        .or_else(|| parsed["onlineMeetingUrl"].as_str())
        .map(ToOwned::to_owned);

    Ok(OutlookWriteResult {
        remote_href: format!("{base}/events/{event_id}"),
        event_id,
        teams_join_url,
    })
}

pub fn rsvp_outlook_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event_id: &str,
    status: RsvpStatus,
) -> Result<String, String> {
    let base = outlook_calendar_source_url(api_base, calendar_id);
    let action = match status {
        RsvpStatus::Accepted | RsvpStatus::NeedsAction => "accept",
        RsvpStatus::Tentative => "tentativelyAccept",
        RsvpStatus::Declined => "decline",
    };
    let url = format!("{base}/events/{event_id}/{action}");
    let resp = http_client()?
        .post(&url)
        .bearer_auth(access_token)
        .header("Content-Type", "application/json")
        .body(json!({ "sendResponse": true }).to_string())
        .send()
        .map_err(|err| format!("Outlook RSVP HTTP fehlgeschlagen: {err}"))?;
    let code = resp.status();
    if !code.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!("Outlook RSVP HTTP {}: {body}", code.as_u16()));
    }
    Ok(format!("{base}/events/{event_id}"))
}

fn parse_outlook_times(
    start: &Value,
    end: &Value,
    is_all_day: bool,
) -> (i64, i64, Option<String>, Option<String>) {
    let s_raw = start["dateTime"].as_str().unwrap_or("");
    let e_raw = end["dateTime"].as_str().unwrap_or("");
    let s_ts = parse_graph_datetime(s_raw);
    let e_ts = parse_graph_datetime(e_raw);
    if is_all_day && s_raw.len() >= 10 {
        let s_day = s_raw[..10].to_string();
        let e_day = if e_raw.len() >= 10 {
            e_raw[..10].to_string()
        } else {
            s_day.clone()
        };
        return (s_ts, e_ts, Some(s_day), Some(e_day));
    }
    (s_ts, e_ts, None, None)
}

fn parse_graph_datetime(raw: &str) -> i64 {
    if raw.is_empty() {
        return 0;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.timestamp();
    }
    let trimmed = raw.split('.').next().unwrap_or(raw).trim_end_matches('Z');
    NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S")
        .map(|naive| Utc.from_utc_datetime(&naive).timestamp())
        .unwrap_or(0)
}

fn map_outlook_rsvp(raw: &str) -> Option<RsvpStatus> {
    match raw {
        "accepted" | "organizer" => Some(RsvpStatus::Accepted),
        "tentativelyAccepted" => Some(RsvpStatus::Tentative),
        "declined" => Some(RsvpStatus::Declined),
        "notResponded" | "none" => Some(RsvpStatus::NeedsAction),
        _ => None,
    }
}
