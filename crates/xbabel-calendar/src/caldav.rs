//! CalDAV presets, `.well-known/caldav` discovery, `REPORT` fetch, and `PUT` write/RSVP.

use crate::SourceEventRecord;
use crate::ics::{parse_ics_events, render_vevent_ics, set_owner_partstat};
use chrono::{TimeZone, Utc};
use reqwest::Method;
use reqwest::blocking::Client;
use reqwest::header::LOCATION;
use reqwest::redirect::Policy;
use roxmltree::{Document, Node};
use std::time::Duration;
use xbabel_core::{AccountId, CalendarSourceKind, RsvpStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalDavPreset {
    AppleIcloud,
    Nextcloud,
    Custom,
}

impl CalDavPreset {
    pub fn default_url(self) -> &'static str {
        match self {
            Self::AppleIcloud => "https://caldav.icloud.com",
            Self::Nextcloud => "https://cloud.example.com",
            Self::Custom => "https://caldav.example.com",
        }
    }

    pub fn guidance_hint(self) -> &'static str {
        match self {
            Self::AppleIcloud => {
                "Apple iCloud benötigt ein App-spezifisches Passwort (account.apple.com) + deine Apple-ID."
            }
            Self::Nextcloud => {
                "Gib deine Nextcloud-Basis-URL ein; `/remote.php/dav` wird automatisch ergänzt."
            }
            Self::Custom => {
                "Basis-URL oder CalDAV-Endpunkt; `.well-known/caldav` wird automatisch aufgelöst."
            }
        }
    }

    pub fn normalize_url(self, raw: &str) -> String {
        let trimmed = raw.trim().trim_end_matches('/');
        match self {
            Self::AppleIcloud => {
                if trimmed.is_empty() {
                    Self::AppleIcloud.default_url().to_string()
                } else {
                    trimmed.to_string()
                }
            }
            Self::Nextcloud => {
                if trimmed.contains("/remote.php/dav") {
                    trimmed.to_string()
                } else {
                    format!("{trimmed}/remote.php/dav")
                }
            }
            Self::Custom => trimmed.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredCalendar {
    pub name: String,
    pub url: String,
    pub color_hex: String,
    pub writable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CalDavEventWrite {
    pub uid: String,
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub description: Option<String>,
    pub location: Option<String>,
    pub attendee_email: Option<String>,
    pub rsvp_status: Option<RsvpStatus>,
    pub remote_href: Option<String>,
    pub rrule: Option<String>,
    pub recurrence_id_epoch_secs: Option<i64>,
}

fn build_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("xbabel/0.1 (CalDAV)")
        .redirect(Policy::none())
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|err| format!("build http client failed: {err}"))
}

#[allow(clippy::too_many_arguments)]
fn send_webdav_with_redirects(
    client: &Client,
    method: Method,
    start_url: &str,
    username: &str,
    password: &str,
    depth: Option<&str>,
    precondition: Option<(&str, &str)>,
    content_type: &str,
    body: &str,
) -> Result<(String, reqwest::blocking::Response), String> {
    let mut current_url = start_url.to_string();
    let user = username.trim();
    let pass = password.trim();

    for _ in 0..5 {
        // Basic auth goes only over https or to this machine (audit B4).
        if !xbabel_core::web_credentials::may_carry_credentials(&current_url) {
            return Err(xbabel_core::web_credentials::PLAIN_HTTP_REFUSED.to_string());
        }
        let mut req = client
            .request(method.clone(), &current_url)
            .basic_auth(user, Some(pass))
            .header("Content-Type", content_type);
        if let Some(d) = depth {
            req = req.header("Depth", d);
        }
        if let Some((name, value)) = precondition {
            req = req.header(name, value);
        }
        if !body.is_empty() {
            req = req.body(body.to_string());
        }

        let resp = req
            .send()
            .map_err(|err| format!("CalDAV request {method} {current_url} failed: {err}"))?;

        if matches!(resp.status().as_u16(), 301 | 302 | 303 | 307 | 308)
            && let Some(loc) = resp.headers().get(LOCATION).and_then(|v| v.to_str().ok())
        {
            current_url = resolve_href(&current_url, loc)?;
            continue;
        }
        return Ok((current_url, resp));
    }

    Err(format!("too many redirects for {start_url}"))
}

pub fn discover_caldav_sources(
    base_url: &str,
    username: &str,
    password: &str,
) -> Result<Vec<DiscoveredCalendar>, String> {
    let client = build_client()?;
    let trimmed = base_url.trim().trim_end_matches('/');
    let direct_url = format!("{trimmed}/");

    let principal_req = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:">
  <d:prop><d:current-user-principal/></d:prop>
</d:propfind>"#;

    let well_known_url = if trimmed.contains("/remote.php/dav") || trimmed.ends_with("/dav") {
        None
    } else {
        Some(join_well_known(trimmed)?)
    };

    let (resolved_entry, principal_href) = match well_known_url {
        Some(wk) => {
            match fetch_current_user_principal(&client, &wk, username, password, principal_req) {
                Ok(found) => found,
                Err(_) => fetch_current_user_principal(
                    &client,
                    &direct_url,
                    username,
                    password,
                    principal_req,
                )?,
            }
        }
        None => {
            fetch_current_user_principal(&client, &direct_url, username, password, principal_req)?
        }
    };
    let principal_url = resolve_href(&resolved_entry, &principal_href)?;

    let home_req = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:prop><c:calendar-home-set/></d:prop>
</d:propfind>"#;

    let (resolved_principal, resp) = send_webdav_with_redirects(
        &client,
        Method::from_bytes(b"PROPFIND").expect("valid PROPFIND"),
        &principal_url,
        username,
        password,
        Some("0"),
        None,
        "application/xml; charset=utf-8",
        home_req,
    )?;
    if !resp.status().is_success() && resp.status().as_u16() != 207 {
        return Err(format!(
            "CalDAV calendar-home-set HTTP {}",
            resp.status().as_u16()
        ));
    }
    let home_xml = resp
        .text()
        .map_err(|err| format!("read home-set response failed: {err}"))?;
    let home_href = extract_nested_href(&home_xml, "calendar-home-set")
        .ok_or_else(|| "CalDAV server did not return calendar-home-set".to_string())?;
    let home_url = resolve_href(&resolved_principal, &home_href)?;

    let list_req = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:a="http://apple.com/ns/ical/">
  <d:prop>
    <d:resourcetype/>
    <d:displayname/>
    <a:calendar-color/>
  </d:prop>
</d:propfind>"#;

    let (resolved_home, resp) = send_webdav_with_redirects(
        &client,
        Method::from_bytes(b"PROPFIND").expect("valid PROPFIND"),
        &home_url,
        username,
        password,
        Some("1"),
        None,
        "application/xml; charset=utf-8",
        list_req,
    )?;
    if !resp.status().is_success() && resp.status().as_u16() != 207 {
        return Err(format!("CalDAV list HTTP {}", resp.status().as_u16()));
    }
    let list_xml = resp
        .text()
        .map_err(|err| format!("read calendar list failed: {err}"))?;

    parse_calendar_collections(&resolved_home, &list_xml)
}

#[allow(clippy::too_many_arguments)]
pub fn fetch_caldav_events(
    calendar_url: &str,
    username: &str,
    password: &str,
    account_id: &AccountId,
    source_calendar_id: &str,
    source_kind: CalendarSourceKind,
    window_start_secs: i64,
    window_end_secs: i64,
) -> Result<Vec<SourceEventRecord>, String> {
    let client = build_client()?;
    let start_str = Utc
        .timestamp_opt(window_start_secs, 0)
        .single()
        .unwrap_or_else(Utc::now)
        .format("%Y%m%dT%H%M%SZ");
    let end_str = Utc
        .timestamp_opt(window_end_secs, 0)
        .single()
        .unwrap_or_else(Utc::now)
        .format("%Y%m%dT%H%M%SZ");

    let report_body = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:prop>
    <d:getetag/>
    <c:calendar-data/>
  </d:prop>
  <c:filter>
    <c:comp-filter name="VCALENDAR">
      <c:comp-filter name="VEVENT">
        <c:time-range start="{start_str}" end="{end_str}"/>
      </c:comp-filter>
    </c:comp-filter>
  </c:filter>
</c:calendar-query>"#
    );

    let (resolved_cal, resp) = send_webdav_with_redirects(
        &client,
        Method::from_bytes(b"REPORT").expect("valid REPORT"),
        calendar_url,
        username,
        password,
        Some("1"),
        None,
        "application/xml; charset=utf-8",
        &report_body,
    )?;

    if !resp.status().is_success() && resp.status().as_u16() != 207 {
        return Err(format!("CalDAV REPORT HTTP {}", resp.status().as_u16()));
    }

    let xml = resp
        .text()
        .map_err(|err| format!("read REPORT response failed: {err}"))?;

    parse_report_multistatus(
        &resolved_cal,
        &xml,
        username,
        account_id,
        source_calendar_id,
        source_kind,
        window_start_secs,
        window_end_secs,
    )
}

/// Href for a CalDAV PUT. A single occurrence gets its own resource so the master stays intact.
pub fn caldav_write_target(calendar_url: &str, event: &CalDavEventWrite) -> Result<String, String> {
    if let Some(stamp) = event.recurrence_id_epoch_secs {
        let safe_uid: String = event
            .uid
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                    ch
                } else {
                    '-'
                }
            })
            .collect();
        return Ok(format!(
            "{}/{}-{stamp}.ics",
            calendar_url.trim_end_matches('/'),
            safe_uid
        ));
    }
    match &event.remote_href {
        Some(href) => resolve_href(calendar_url, href),
        None => Ok(format!(
            "{}/{}.ics",
            calendar_url.trim_end_matches('/'),
            event.uid
        )),
    }
}

pub fn put_caldav_event(
    calendar_url: &str,
    username: &str,
    password: &str,
    event: &CalDavEventWrite,
) -> Result<Option<String>, String> {
    let client = build_client()?;
    let target_url = caldav_write_target(calendar_url, event)?;

    let ics = render_vevent_ics(
        &event.uid,
        &event.title,
        event.start_epoch_secs,
        event.end_epoch_secs,
        event.description.as_deref(),
        event.location.as_deref(),
        event.attendee_email.as_deref(),
        event.rsvp_status,
        event.rrule.as_deref(),
        event.recurrence_id_epoch_secs,
    );

    let (_, resp) = send_webdav_with_redirects(
        &client,
        Method::PUT,
        &target_url,
        username,
        password,
        None,
        None,
        "text/calendar; charset=utf-8",
        &ics,
    )?;

    if !resp.status().is_success() {
        return Err(format!("CalDAV PUT HTTP {}", resp.status().as_u16()));
    }

    let etag = resp
        .headers()
        .get("etag")
        .and_then(|v| v.to_str().ok())
        .map(ToString::to_string);
    Ok(etag)
}

/// Answers an event on a CalDAV **CalendarSource**: GETs the stored event, sets only the owner's
/// own `ATTENDEE` `PARTSTAT` (`set_owner_partstat`) and PUTs that copy back.
pub fn rsvp_caldav_event(
    event_href_url: &str,
    username: &str,
    password: &str,
    owner_address: &str,
    status: RsvpStatus,
) -> Result<Option<String>, String> {
    answer_caldav_event(event_href_url, username, password, owner_address, status)
        .map(|answered| answered.etag)
}

/// A CalDAV answer that went through: the stored text it edited and the new ETag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalDavAnswered {
    pub stored_ics: String,
    pub etag: Option<String>,
}

/// `rsvp_caldav_event` that also hands back the stored text (an **Invitation**'s reply is built
/// from it).
pub fn answer_caldav_event(
    event_href_url: &str,
    username: &str,
    password: &str,
    owner_address: &str,
    status: RsvpStatus,
) -> Result<CalDavAnswered, String> {
    let client = build_client()?;
    let (resolved_url, resp) = send_webdav_with_redirects(
        &client,
        Method::GET,
        event_href_url,
        username,
        password,
        None,
        None,
        "text/calendar; charset=utf-8",
        "",
    )?;
    if !resp.status().is_success() {
        return Err(format!("CalDAV GET HTTP {}", resp.status().as_u16()));
    }
    let stored_etag = response_etag(&resp);
    let stored = resp
        .text()
        .map_err(|err| format!("read CalDAV event failed: {err}"))?;
    let edited = set_owner_partstat(&stored, owner_address, status)
        .ok_or_else(|| format!("CalDAV event {resolved_url} names no ATTENDEE {owner_address}"))?;

    let (_, resp) = send_webdav_with_redirects(
        &client,
        Method::PUT,
        &resolved_url,
        username,
        password,
        None,
        stored_etag.as_deref().map(|etag| ("If-Match", etag)),
        "text/calendar; charset=utf-8",
        &edited,
    )?;
    if !resp.status().is_success() {
        return Err(format!("CalDAV PUT HTTP {}", resp.status().as_u16()));
    }
    Ok(CalDavAnswered {
        stored_ics: stored,
        etag: response_etag(&resp),
    })
}

/// Declines an **Invitation** event on a CalDAV **CalendarSource** by removing it: GETs the stored
/// event for its ETag, then DELETEs the URL the GET resolved to with `If-Match` on that ETag
/// (none sent when the server gave none). Kept apart from the **Invitation** cancel path.
/// Hands back the stored text it removed (the reply to the organizer is built from it).
pub fn decline_caldav_event(
    event_href_url: &str,
    username: &str,
    password: &str,
) -> Result<String, String> {
    let client = build_client()?;
    let (resolved_url, resp) = send_webdav_with_redirects(
        &client,
        Method::GET,
        event_href_url,
        username,
        password,
        None,
        None,
        "text/calendar; charset=utf-8",
        "",
    )?;
    if !resp.status().is_success() {
        return Err(format!("CalDAV GET HTTP {}", resp.status().as_u16()));
    }
    let stored_etag = response_etag(&resp);
    let stored = resp
        .text()
        .map_err(|err| format!("read CalDAV event failed: {err}"))?;
    let (_, resp) = send_webdav_with_redirects(
        &client,
        Method::DELETE,
        &resolved_url,
        username,
        password,
        None,
        stored_etag.as_deref().map(|etag| ("If-Match", etag)),
        "text/calendar; charset=utf-8",
        "",
    )?;
    if !resp.status().is_success() {
        return Err(format!("CalDAV DELETE HTTP {}", resp.status().as_u16()));
    }
    Ok(stored)
}

/// What a create-only PUT of a CalDAV object did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalDavCreate {
    /// The server stored the object (with its new ETag, when it named one).
    Created { etag: Option<String> },
    /// An object already lives at that href (HTTP 412): it was left as it was.
    AlreadyThere,
}

/// Stores `ics` at `object_url` only when nothing lives there yet (`If-None-Match: *`).
pub fn create_caldav_object(
    object_url: &str,
    username: &str,
    password: &str,
    ics: &str,
) -> Result<CalDavCreate, String> {
    let client = build_client()?;
    let (_, resp) = send_webdav_with_redirects(
        &client,
        Method::PUT,
        object_url,
        username,
        password,
        None,
        Some(("If-None-Match", "*")),
        "text/calendar; charset=utf-8",
        ics,
    )?;
    if resp.status().as_u16() == 412 {
        return Ok(CalDavCreate::AlreadyThere);
    }
    if !resp.status().is_success() {
        return Err(format!("CalDAV PUT HTTP {}", resp.status().as_u16()));
    }
    Ok(CalDavCreate::Created {
        etag: response_etag(&resp),
    })
}

/// A stored CalDAV object: its ETag (when the server names one) and its iCalendar text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalDavObject {
    pub etag: Option<String>,
    pub ics: String,
}

/// GETs the object at `object_url`; `None` when nothing lives there (HTTP 404).
pub fn fetch_caldav_object(
    object_url: &str,
    username: &str,
    password: &str,
) -> Result<Option<CalDavObject>, String> {
    let client = build_client()?;
    let (_, resp) = send_webdav_with_redirects(
        &client,
        Method::GET,
        object_url,
        username,
        password,
        None,
        None,
        "text/calendar; charset=utf-8",
        "",
    )?;
    if resp.status().as_u16() == 404 {
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(format!("CalDAV GET HTTP {}", resp.status().as_u16()));
    }
    let etag = response_etag(&resp);
    let ics = resp
        .text()
        .map_err(|err| format!("read CalDAV object failed: {err}"))?;
    Ok(Some(CalDavObject { etag, ics }))
}

/// Replaces the object at `object_url` with `ics`, only while it still has `etag` (`If-Match`).
pub fn replace_caldav_object(
    object_url: &str,
    username: &str,
    password: &str,
    etag: Option<&str>,
    ics: &str,
) -> Result<Option<String>, String> {
    let client = build_client()?;
    let (_, resp) = send_webdav_with_redirects(
        &client,
        Method::PUT,
        object_url,
        username,
        password,
        None,
        etag.map(|etag| ("If-Match", etag)),
        "text/calendar; charset=utf-8",
        ics,
    )?;
    if !resp.status().is_success() {
        return Err(format!("CalDAV PUT HTTP {}", resp.status().as_u16()));
    }
    Ok(response_etag(&resp))
}

/// Deletes the object at `object_url`, only while it still has `etag` (`If-Match`).
pub fn delete_caldav_object(
    object_url: &str,
    username: &str,
    password: &str,
    etag: Option<&str>,
) -> Result<(), String> {
    let client = build_client()?;
    let (_, resp) = send_webdav_with_redirects(
        &client,
        Method::DELETE,
        object_url,
        username,
        password,
        None,
        etag.map(|etag| ("If-Match", etag)),
        "text/calendar; charset=utf-8",
        "",
    )?;
    if !resp.status().is_success() {
        return Err(format!("CalDAV DELETE HTTP {}", resp.status().as_u16()));
    }
    Ok(())
}

fn response_etag(resp: &reqwest::blocking::Response) -> Option<String> {
    resp.headers()
        .get("etag")
        .and_then(|v| v.to_str().ok())
        .map(ToString::to_string)
}

fn parse_calendar_collections(
    base_url: &str,
    xml: &str,
) -> Result<Vec<DiscoveredCalendar>, String> {
    let doc = Document::parse(xml).map_err(|err| format!("parse CalDAV XML failed: {err}"))?;
    let mut calendars = Vec::new();

    for response in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case("response"))
    {
        let has_calendar = response
            .descendants()
            .any(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case("calendar"));
        if !has_calendar {
            continue;
        }

        let Some(href) = first_child_text(response, "href") else {
            continue;
        };
        let url = resolve_href(base_url, href.trim())?;
        let name = find_descendant_text(response, "displayname")
            .unwrap_or("Calendar")
            .trim()
            .to_string();
        let color_hex = find_descendant_text(response, "calendar-color")
            .map(|c| normalize_color_hex(c.trim()))
            .unwrap_or_else(|| "#F5C542".to_string());

        calendars.push(DiscoveredCalendar {
            name,
            url,
            color_hex,
            writable: true,
        });
    }

    Ok(calendars)
}

#[allow(clippy::too_many_arguments)]
fn parse_report_multistatus(
    base_url: &str,
    xml: &str,
    owner_address: &str,
    account_id: &AccountId,
    source_calendar_id: &str,
    source_kind: CalendarSourceKind,
    window_start_secs: i64,
    window_end_secs: i64,
) -> Result<Vec<SourceEventRecord>, String> {
    let doc = Document::parse(xml).map_err(|err| format!("parse REPORT XML failed: {err}"))?;
    let mut all_records = Vec::new();

    for response in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case("response"))
    {
        let href = first_child_text(response, "href")
            .map(str::trim)
            .and_then(|h| resolve_href(base_url, h).ok());
        let etag = find_descendant_text(response, "getetag").map(|s| s.trim().to_string());
        let Some(ics_data) = find_descendant_text(response, "calendar-data") else {
            continue;
        };

        let mut records = parse_ics_events(
            ics_data,
            account_id,
            source_calendar_id,
            source_kind,
            false,
            href.as_deref(),
            etag.as_deref(),
            Some(owner_address),
            window_start_secs,
            window_end_secs,
        );
        all_records.append(&mut records);
    }

    Ok(all_records)
}

fn extract_nested_href(xml: &str, container_local_name: &str) -> Option<String> {
    let doc = Document::parse(xml).ok()?;
    let container = doc.descendants().find(|n| {
        n.is_element()
            && n.tag_name()
                .name()
                .eq_ignore_ascii_case(container_local_name)
    })?;
    find_descendant_text(container, "href").map(|s| s.trim().to_string())
}

fn first_child_text<'a>(node: Node<'a, 'a>, local_name: &str) -> Option<&'a str> {
    node.children()
        .find(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case(local_name))
        .and_then(|n| n.text())
}

fn find_descendant_text<'a>(node: Node<'a, 'a>, local_name: &str) -> Option<&'a str> {
    node.descendants()
        .find(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case(local_name))
        .and_then(|n| n.text())
}

fn normalize_color_hex(raw: &str) -> String {
    if raw.starts_with('#') && raw.len() == 9 {
        raw[..7].to_string()
    } else if raw.starts_with('#') && raw.len() == 7 {
        raw.to_string()
    } else {
        "#F5C542".to_string()
    }
}

fn join_well_known(url: &str) -> Result<String, String> {
    let mut parsed =
        reqwest::Url::parse(url).map_err(|err| format!("invalid CalDAV URL {url}: {err}"))?;
    parsed.set_path("/.well-known/caldav");
    parsed.set_query(None);
    parsed.set_fragment(None);
    Ok(parsed.to_string())
}

fn fetch_current_user_principal(
    client: &Client,
    url: &str,
    username: &str,
    password: &str,
    body: &str,
) -> Result<(String, String), String> {
    let (resolved, resp) = send_webdav_with_redirects(
        client,
        Method::from_bytes(b"PROPFIND").expect("valid PROPFIND"),
        url,
        username,
        password,
        Some("0"),
        None,
        "application/xml; charset=utf-8",
        body,
    )?;

    let status = resp.status();
    if status.as_u16() == 401 {
        return Err(format!(
            "CalDAV discovery HTTP 401 auf {resolved} (bei iCloud: primäre Apple-ID + 19-stelliges App-Passwort xxxx-xxxx-xxxx-xxxx von account.apple.com nutzen)"
        ));
    }
    if !status.is_success() && status.as_u16() != 207 {
        return Err(format!("CalDAV discovery HTTP {}", status.as_u16()));
    }

    let xml = resp
        .text()
        .map_err(|err| format!("read principal response failed: {err}"))?;
    let href = extract_nested_href(&xml, "current-user-principal")
        .ok_or_else(|| "CalDAV server did not return current-user-principal".to_string())?;
    Ok((resolved, href))
}

fn resolve_href(base_url: &str, href: &str) -> Result<String, String> {
    let base = reqwest::Url::parse(base_url)
        .map_err(|err| format!("invalid base URL {base_url}: {err}"))?;
    let joined = base
        .join(href)
        .map(|u| u.to_string())
        .map_err(|err| format!("resolve href {href} against {base_url} failed: {err}"))?;
    // A redirect or an `href` the server names takes the credentials along: never to a
    // foreign host or down to plain http (audit B4).
    if !xbabel_core::web_credentials::may_follow(base_url, &joined) {
        return Err(xbabel_core::web_credentials::OTHER_ORIGIN_REFUSED.to_string());
    }
    Ok(joined)
}
