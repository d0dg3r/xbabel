//! Read-only ICS HTTP feed fetcher.

use crate::SourceEventRecord;
use crate::ics::parse_ics_events;
use reqwest::blocking::Client;
use std::time::Duration;
use xbabel_core::{AccountId, CalendarSourceKind};

pub fn fetch_ics_feed(
    feed_url: &str,
    account_id: &AccountId,
    source_calendar_id: &str,
    window_start_secs: i64,
    window_end_secs: i64,
) -> Result<Vec<SourceEventRecord>, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|err| format!("build http client failed: {err}"))?;

    let resp = client
        .get(feed_url)
        .send()
        .map_err(|err| format!("ICS feed GET {feed_url} failed: {err}"))?;

    if !resp.status().is_success() {
        return Err(format!("ICS feed HTTP {}", resp.status().as_u16()));
    }

    let body = resp
        .text()
        .map_err(|err| format!("read ICS feed body failed: {err}"))?;

    Ok(parse_ics_events(
        &body,
        account_id,
        source_calendar_id,
        CalendarSourceKind::IcsFeed,
        true,
        None,
        None,
        None,
        window_start_secs,
        window_end_secs,
    ))
}
