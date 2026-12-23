//! Google Calendar OAuth 2.0 Desktop PKCE, CalendarList discovery, Read/Write/RSVP sync,
//! and Google Meet (`conferenceData`) link generation.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeZone, Utc};
use rand::RngCore;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::Url;
use xbabel_core::{
    AccountId, CalendarSourceKind, Invitation, InvitationAttendee, InvitationMethod, RsvpStatus,
};

use crate::SourceEventRecord;
use crate::ics::extract_urls_from_text;

pub const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const GOOGLE_CALENDAR_API_BASE: &str = "https://www.googleapis.com/calendar/v3";
pub const GOOGLE_CALENDAR_SCOPE: &str = "https://www.googleapis.com/auth/calendar";
/// Read-write contacts: a Google People **AddressBookSource** reads and writes (ADR-0028).
pub const GOOGLE_CONTACTS_SCOPE: &str = "https://www.googleapis.com/auth/contacts";
/// Read-only Gmail: a Gmail **MailSource** never sends or deletes (ADR-0007).
pub const GOOGLE_GMAIL_READONLY_SCOPE: &str = "https://www.googleapis.com/auth/gmail.readonly";

const HTTP_TIMEOUT: Duration = Duration::from_secs(15);
/// The most `events.list` pages one fetch reads. A Google that keeps sending
/// `nextPageToken` past this fails the fetch rather than looping.
const MAX_PAGES: usize = 50;

pub fn google_secret_key(account_id: &AccountId) -> String {
    format!("google:oauth:{}", account_id.0)
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleOAuthSecret {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
    pub refresh_token: String,
    #[serde(default)]
    pub token_endpoint: Option<String>,
    /// When Google granted this refresh token, in epoch seconds. A grant stored before
    /// xbabel recorded it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_at_epoch_secs: Option<i64>,
    /// The permissions Google reported at the code exchange. A grant stored before xbabel
    /// recorded them has none and counts as calendar-only; read it through
    /// [`GoogleOAuthSecret::granted_scopes`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scopes: Vec<String>,
}

/// Leaves the secret out (audit B10).
impl std::fmt::Debug for GoogleOAuthSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GoogleOAuthSecret")
            .field("client_id", &self.client_id)
            .field("token_endpoint", &self.token_endpoint)
            .field("granted_at_epoch_secs", &self.granted_at_epoch_secs)
            .field("scopes", &self.scopes)
            .finish_non_exhaustive()
    }
}

impl GoogleOAuthSecret {
    /// The permissions this grant covers. A grant without a record is calendar-only.
    pub fn granted_scopes(&self) -> Vec<String> {
        if self.scopes.is_empty() {
            vec![GOOGLE_CALENDAR_SCOPE.to_string()]
        } else {
            self.scopes.clone()
        }
    }

    /// True when this grant covers `scope`.
    pub fn covers(&self, scope: &str) -> bool {
        self.granted_scopes().iter().any(|granted| granted == scope)
    }
}

/// Resolves OAuth Client ID and optional Client Secret from Settings inputs or environment.
pub fn resolve_google_client_credentials(
    explicit_id: Option<&str>,
    explicit_secret: Option<&str>,
) -> Result<(String, Option<String>), String> {
    let env_id = std::env::var("XBABEL_GOOGLE_CLIENT_ID").ok();
    let env_secret = std::env::var("XBABEL_GOOGLE_CLIENT_SECRET").ok();

    let client_id = explicit_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            env_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
        })
        .ok_or_else(|| {
            String::from(
                "Google OAuth Client-ID fehlt (im Feld eingeben oder XBABEL_GOOGLE_CLIENT_ID setzen)",
            )
        })?;

    let client_secret = explicit_secret
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            env_secret
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
        });

    Ok((client_id, client_secret))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkceSession {
    pub verifier: String,
    pub code_challenge: String,
    pub state: String,
}

impl PkceSession {
    pub fn generate() -> Self {
        let mut verifier_bytes = [0u8; 32];
        let mut state_bytes = [0u8; 18];
        let mut rng = rand::rng();
        rng.fill_bytes(&mut verifier_bytes);
        rng.fill_bytes(&mut state_bytes);

        let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
        let code_challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let state = URL_SAFE_NO_PAD.encode(state_bytes);
        Self {
            verifier,
            code_challenge,
            state,
        }
    }

    /// The calendar-only consent of onboarding and «Erneut anmelden».
    pub fn authorize_url(&self, client_id: &str, redirect_uri: &str) -> String {
        self.consent_url(client_id, redirect_uri, &[GOOGLE_CALENDAR_SCOPE])
    }

    /// Consent for exactly `scopes`. Google keeps the permissions this client already
    /// holds (`include_granted_scopes`), so the new grant covers them too.
    pub fn consent_url(&self, client_id: &str, redirect_uri: &str, scopes: &[&str]) -> String {
        let mut url = Url::parse(GOOGLE_AUTH_URL).expect("static google auth url valid");
        url.query_pairs_mut()
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", &scopes.join(" "))
            .append_pair("code_challenge", &self.code_challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &self.state)
            .append_pair("access_type", "offline")
            .append_pair("include_granted_scopes", "true")
            .append_pair("prompt", "consent");
        url.into()
    }
}

/// Validates an HTTP GET OAuth redirect request and extracts the authorization `code`.
pub fn parse_oauth_callback_request(request: &str, expected_state: &str) -> Result<String, String> {
    let first_line = request.lines().next().unwrap_or("");
    let target = first_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| String::from("Ungültiger OAuth-Callback-HTTP-Request"))?;
    let parsed = Url::parse(&format!("http://127.0.0.1{target}"))
        .map_err(|err| format!("OAuth-Callback-URL ungültig: {err}"))?;
    let params: HashMap<String, String> = parsed.query_pairs().into_owned().collect();

    if let Some(err) = params.get("error") {
        return Err(format!(
            "Google OAuth abgebrochen oder fehlgeschlagen: {err}"
        ));
    }
    let state = params.get("state").map(String::as_str).unwrap_or("");
    if state != expected_state {
        return Err(String::from(
            "OAuth State-Parameter stimmt nicht überein (CSRF-Schutz)",
        ));
    }
    params
        .get("code")
        .cloned()
        .filter(|c| !c.is_empty())
        .ok_or_else(|| String::from("OAuth-Callback enthält keinen Authorization Code"))
}

/// What the loopback does with one accepted connection.
#[derive(Debug, PartialEq, Eq)]
enum CallbackAnswer {
    /// No request at all (a browser preconnect): close and keep waiting.
    Ignore,
    /// A request for anything but `/callback` (`/favicon.ico`): 404 and keep waiting.
    NotFound,
    /// A `/callback` without the expected `state`: failure page and keep waiting, so another
    /// local process cannot end the sign-in.
    Foreign,
    /// The `/callback` with the expected `state`: it ends the wait, with the code or the error.
    Ours,
}

fn callback_answer(request: &str, expected_state: &str) -> CallbackAnswer {
    let Some(target) = request
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("GET "))
        .and_then(|rest| rest.split_whitespace().next())
    else {
        return if request.trim().is_empty() {
            CallbackAnswer::Ignore
        } else {
            CallbackAnswer::NotFound
        };
    };
    let Ok(url) = Url::parse(&format!("http://127.0.0.1{target}")) else {
        return CallbackAnswer::NotFound;
    };
    if url.path() != "/callback" {
        return CallbackAnswer::NotFound;
    }
    let ours = url
        .query_pairs()
        .any(|(key, value)| key == "state" && value == expected_state);
    if ours {
        CallbackAnswer::Ours
    } else {
        CallbackAnswer::Foreign
    }
}

pub struct OAuthLoopbackListener {
    listener: TcpListener,
    port: u16,
    connected_page: String,
    failed_page: String,
}

impl OAuthLoopbackListener {
    pub fn bind() -> Result<Self, String> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|err| format!("Loopback-Callback-Port binden fehlgeschlagen: {err}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|err| format!("Loopback-Socket nonblocking fehlgeschlagen: {err}"))?;
        let port = listener
            .local_addr()
            .map_err(|err| format!("Loopback-Port lesen fehlgeschlagen: {err}"))?
            .port();
        Ok(Self {
            listener,
            port,
            connected_page: String::new(),
            failed_page: String::new(),
        })
    }

    /// Paragraph the browser shows after a successful callback.
    pub fn set_connected_page(&mut self, page: &str) {
        self.connected_page = page.to_string();
    }

    /// Paragraph the browser shows when the callback fails.
    pub fn set_failed_page(&mut self, page: &str) {
        self.failed_page = page.to_string();
    }

    pub fn redirect_uri(&self) -> String {
        format!("http://127.0.0.1:{}/callback", self.port)
    }

    pub fn wait_for_code(&self, expected_state: &str, timeout: Duration) -> Result<String, String> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            match self.listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 1024];
                    while buf.len() < 4096 {
                        match stream.read(&mut chunk) {
                            Ok(0) => break,
                            Ok(n) => {
                                buf.extend_from_slice(&chunk[..n]);
                                if buf.windows(4).any(|window| window == b"\r\n\r\n") {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    let request = String::from_utf8_lossy(&buf);
                    match callback_answer(&request, expected_state) {
                        CallbackAnswer::Ignore => continue,
                        CallbackAnswer::NotFound => {
                            let _ = stream.write_all(
                                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                            );
                            continue;
                        }
                        CallbackAnswer::Foreign | CallbackAnswer::Ours => {}
                    }
                    let parsed = parse_oauth_callback_request(&request, expected_state);
                    let html = match &parsed {
                        Ok(_) => format!(
                            "<html><body><h3>xbabel</h3><p>{}</p></body></html>",
                            self.connected_page
                        ),
                        Err(_) => format!(
                            "<html><body><h3>xbabel</h3><p>{}</p></body></html>",
                            self.failed_page
                        ),
                    };
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        html.len(),
                        html
                    );
                    let _ = stream.write_all(response.as_bytes());
                    let _ = stream.flush();
                    if callback_answer(&request, expected_state) == CallbackAnswer::Foreign {
                        continue;
                    }
                    return parsed;
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(err) => return Err(format!("OAuth-Callback-Accept fehlgeschlagen: {err}")),
            }
        }
        Err(String::from(
            "Zeitüberschreitung beim Warten auf Google OAuth-Callback",
        ))
    }
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
pub struct GoogleTokenResponse {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub token_type: String,
    /// The permissions this grant covers, space-separated, as Google reported them.
    #[serde(default)]
    pub scope: Option<String>,
}

/// Leaves the secret out (audit B10).
impl std::fmt::Debug for GoogleTokenResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GoogleTokenResponse")
            .field("expires_in", &self.expires_in)
            .field("token_type", &self.token_type)
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}

impl GoogleTokenResponse {
    /// The permissions Google reported for this grant.
    pub fn granted_scopes(&self) -> Vec<String> {
        self.scope
            .as_deref()
            .unwrap_or("")
            .split_whitespace()
            .map(ToOwned::to_owned)
            .collect()
    }
}

fn http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("xbabel/0.1 (GoogleCalendar)")
        .timeout(HTTP_TIMEOUT)
        .build()
        .map_err(|err| format!("HTTP-Client initialisieren fehlgeschlagen: {err}"))
}

pub fn exchange_pkce_code(
    token_url: &str,
    client_id: &str,
    client_secret: Option<&str>,
    code: &str,
    redirect_uri: &str,
    code_verifier: &str,
) -> Result<GoogleTokenResponse, String> {
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", code),
        ("client_id", client_id),
        ("redirect_uri", redirect_uri),
        ("code_verifier", code_verifier),
    ];
    if let Some(secret) = client_secret.filter(|s| !s.is_empty()) {
        form.push(("client_secret", secret));
    }

    let resp = http_client()?
        .post(token_url)
        .form(&form)
        .send()
        .map_err(|err| format!("Google Token-Exchange HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let text = resp
        .text()
        .map_err(|err| format!("Google Token-Antwort lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Google Token-Exchange HTTP {}: {text}",
            status.as_u16()
        ));
    }
    serde_json::from_str(&text).map_err(|err| format!("Google Token-JSON ungültig: {err}"))
}

pub fn refresh_access_token(secret: &GoogleOAuthSecret) -> Result<GoogleTokenResponse, String> {
    let token_url = secret
        .token_endpoint
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(GOOGLE_TOKEN_URL);
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", secret.refresh_token.as_str()),
        ("client_id", secret.client_id.as_str()),
    ];
    if let Some(cs) = secret.client_secret.as_deref().filter(|s| !s.is_empty()) {
        form.push(("client_secret", cs));
    }

    let resp = http_client()?
        .post(token_url)
        .form(&form)
        .send()
        .map_err(|err| format!("Google Access-Token Refresh HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let text = resp
        .text()
        .map_err(|err| format!("Google Refresh-Antwort lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Google Token-Refresh HTTP {}: {text}",
            status.as_u16()
        ));
    }
    serde_json::from_str(&text).map_err(|err| format!("Google Refresh-JSON ungültig: {err}"))
}

/// True when a Google sync error is a refused grant: the token refresh answered HTTP 400
/// with OAuth error `invalid_grant` (the refresh token expired or was revoked).
pub fn is_refused_google_grant(message: &str) -> bool {
    let Some(body) = message.strip_prefix("Google Token-Refresh HTTP 400: ") else {
        return false;
    };
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|json| {
            json.get("error")?
                .as_str()
                .map(|error| error == "invalid_grant")
        })
        .unwrap_or(false)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleCalendarInfo {
    pub id: String,
    pub summary: String,
    pub primary: bool,
    pub writable: bool,
    pub background_color: Option<String>,
}

pub fn google_calendar_source_url(api_base: &str, calendar_id: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(calendar_id.as_bytes()).collect();
    format!("{}/calendars/{}", api_base.trim_end_matches('/'), encoded)
}

pub fn split_google_calendar_source_url(source_url: &str) -> Option<(String, String)> {
    let (base, encoded_id) = source_url.rsplit_once("/calendars/")?;
    let decoded = url::form_urlencoded::parse(format!("id={encoded_id}").as_bytes())
        .next()
        .map(|(_, val)| val.into_owned())
        .unwrap_or_else(|| encoded_id.to_string());
    Some((base.to_string(), decoded))
}

pub fn discover_google_calendars(
    api_base: &str,
    access_token: &str,
) -> Result<Vec<GoogleCalendarInfo>, String> {
    let url = format!("{}/users/me/calendarList", api_base.trim_end_matches('/'));
    let resp = http_client()?
        .get(&url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Google CalendarList HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Google CalendarList lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Google CalendarList HTTP {}: {body}",
            status.as_u16()
        ));
    }

    let parsed: Value = serde_json::from_str(&body)
        .map_err(|err| format!("Google CalendarList JSON ungültig: {err}"))?;
    let items = parsed["items"].as_array().cloned().unwrap_or_default();
    let mut calendars = Vec::with_capacity(items.len());
    for item in items {
        let Some(id) = item["id"].as_str() else {
            continue;
        };
        let summary = item["summary"].as_str().unwrap_or(id).to_string();
        let primary = item["primary"].as_bool().unwrap_or(false);
        let role = item["accessRole"].as_str().unwrap_or("");
        let writable = matches!(role, "owner" | "writer");
        let background_color = item["backgroundColor"].as_str().map(ToOwned::to_owned);
        calendars.push(GoogleCalendarInfo {
            id: id.to_string(),
            summary,
            primary,
            writable,
            background_color,
        });
    }
    Ok(calendars)
}

#[allow(clippy::too_many_arguments)]
pub fn fetch_google_events(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    account_id: &AccountId,
    source_id: &str,
    window_start_epoch: i64,
    window_end_epoch: i64,
) -> Result<Vec<SourceEventRecord>, String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let mut url = Url::parse(&format!("{base}/events"))
        .map_err(|err| format!("Google Events-URL ungültig: {err}"))?;
    let time_min = DateTime::<Utc>::from_timestamp(window_start_epoch, 0)
        .unwrap_or_else(Utc::now)
        .to_rfc3339();
    let time_max = DateTime::<Utc>::from_timestamp(window_end_epoch, 0)
        .unwrap_or_else(Utc::now)
        .to_rfc3339();
    url.query_pairs_mut()
        .append_pair("singleEvents", "true")
        .append_pair("maxResults", "250")
        .append_pair("timeMin", &time_min)
        .append_pair("timeMax", &time_max);

    let mut items = Vec::new();
    let mut page_url = url.clone();
    let mut read_every_page = false;
    for _ in 0..MAX_PAGES {
        let page = get_events_page(page_url, access_token)?;
        items.extend(page["items"].as_array().cloned().unwrap_or_default());
        let Some(page_token) = page["nextPageToken"].as_str() else {
            read_every_page = true;
            break;
        };
        page_url = url.clone();
        page_url
            .query_pairs_mut()
            .append_pair("pageToken", page_token);
    }
    if !read_every_page {
        return Err(format!(
            "Google Events: nach {MAX_PAGES} Seiten noch ein nextPageToken"
        ));
    }
    let mut records = Vec::new();
    for item in items {
        if item["status"].as_str() == Some("cancelled") {
            continue;
        }
        let Some(event_id) = item["id"].as_str() else {
            continue;
        };
        let (start_epoch_secs, end_epoch_secs, all_day_date, all_day_end_date) =
            parse_google_times(&item["start"], &item["end"]);
        if start_epoch_secs == 0 && all_day_date.is_none() {
            continue;
        }

        let description = item["description"].as_str().map(ToOwned::to_owned);
        let location = item["location"].as_str().map(ToOwned::to_owned);
        let mut raw_urls = Vec::new();
        if let Some(hl) = item["hangoutLink"].as_str() {
            raw_urls.push(hl.to_string());
        }
        if let Some(entry_points) = item["conferenceData"]["entryPoints"].as_array() {
            for ep in entry_points {
                if let Some(uri) = ep["uri"].as_str() {
                    raw_urls.push(uri.to_string());
                }
            }
        }
        if let Some(desc) = &description {
            extract_urls_from_text(desc, &mut raw_urls);
        }
        if let Some(loc) = &location {
            extract_urls_from_text(loc, &mut raw_urls);
        }

        let rsvp_status = item["attendees"].as_array().and_then(|attendees| {
            attendees
                .iter()
                .find(|a| a["self"].as_bool() == Some(true))
                .and_then(|a| a["responseStatus"].as_str())
                .and_then(map_google_response_status)
        });

        records.push(SourceEventRecord {
            source_id: event_id.to_string(),
            source_calendar_id: source_id.to_string(),
            account_id: account_id.clone(),
            source_kind: CalendarSourceKind::GoogleCalendar,
            ical_uid: item["iCalUID"]
                .as_str()
                .map(ToOwned::to_owned)
                .or_else(|| Some(event_id.to_string())),
            title: item["summary"]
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
            remote_href: Some(format!("{}/events/{}", base, event_id)),
            etag: item["etag"].as_str().map(ToOwned::to_owned),
            raw_urls,
            organizer_address: item["organizer"]["email"].as_str().map(ToOwned::to_owned),
            attendee_addresses: item["attendees"]
                .as_array()
                .map(|attendees| {
                    attendees
                        .iter()
                        .filter_map(|attendee| attendee["email"].as_str())
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
        });
    }
    Ok(records)
}

/// One `events.list` page: the window's query, plus `pageToken` after the first page.
fn get_events_page(url: Url, access_token: &str) -> Result<Value, String> {
    let resp = http_client()?
        .get(url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Google Events HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Google Events lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!("Google Events HTTP {}: {body}", status.as_u16()));
    }
    serde_json::from_str(&body).map_err(|err| format!("Google Events JSON ungültig: {err}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleEventWrite {
    pub event_id: Option<String>,
    pub ical_uid: String,
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub description: Option<String>,
    pub location: Option<String>,
    pub create_meet_link: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleWriteResult {
    pub event_id: String,
    pub remote_href: String,
    pub meet_url: Option<String>,
}

pub fn upsert_google_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event: &GoogleEventWrite,
) -> Result<GoogleWriteResult, String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let mut target = match &event.event_id {
        Some(id) => format!("{base}/events/{id}"),
        None => format!("{base}/events"),
    };
    if event.create_meet_link {
        target.push_str("?conferenceDataVersion=1");
    }

    let start_iso = DateTime::<Utc>::from_timestamp(event.start_epoch_secs, 0)
        .ok_or_else(|| String::from("Ungültiger Start-Timestamp"))?
        .to_rfc3339();
    let end_iso = DateTime::<Utc>::from_timestamp(event.end_epoch_secs, 0)
        .ok_or_else(|| String::from("Ungültiger End-Timestamp"))?
        .to_rfc3339();

    let mut payload = json!({
        "summary": event.title,
        "start": { "dateTime": start_iso },
        "end": { "dateTime": end_iso },
        "iCalUID": event.ical_uid,
    });
    if let Some(desc) = &event.description {
        payload["description"] = json!(desc);
    }
    if let Some(loc) = &event.location {
        payload["location"] = json!(loc);
    }
    if event.create_meet_link {
        payload["conferenceData"] = json!({
            "createRequest": {
                "requestId": format!("xbabel-meet-{}", event.ical_uid),
                "conferenceSolutionKey": { "type": "hangoutsMeet" }
            }
        });
    }

    let client = http_client()?;
    let req = if event.event_id.is_some() {
        client.patch(&target)
    } else {
        client.post(&target)
    };
    let resp = req
        .bearer_auth(access_token)
        .header("Content-Type", "application/json")
        .body(payload.to_string())
        .send()
        .map_err(|err| format!("Google Event-Write HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Google Event-Write lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Google Event-Write HTTP {}: {body}",
            status.as_u16()
        ));
    }

    let parsed: Value = serde_json::from_str(&body)
        .map_err(|err| format!("Google Event-Write JSON ungültig: {err}"))?;
    let event_id = parsed["id"]
        .as_str()
        .or(event.event_id.as_deref())
        .unwrap_or("")
        .to_string();
    let meet_url = parsed["hangoutLink"]
        .as_str()
        .map(ToOwned::to_owned)
        .or_else(|| {
            parsed["conferenceData"]["entryPoints"]
                .as_array()
                .and_then(|eps| {
                    eps.iter()
                        .find(|ep| ep["entryPointType"].as_str() == Some("video"))
                        .and_then(|ep| ep["uri"].as_str())
                        .map(ToOwned::to_owned)
                })
        });

    Ok(GoogleWriteResult {
        remote_href: format!("{base}/events/{event_id}"),
        event_id,
        meet_url,
    })
}

/// Imports an event with its own `iCalUID`, organizer and attendees (Calendar API
/// `events.import`). Google keeps one event per `iCalUID` in a calendar.
pub fn import_google_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event: &Value,
) -> Result<GoogleWriteResult, String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let resp = http_client()?
        .post(format!("{base}/events/import"))
        .bearer_auth(access_token)
        .header("Content-Type", "application/json")
        .body(event.to_string())
        .send()
        .map_err(|err| format!("Google Event-Import HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Google Event-Import lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Google Event-Import HTTP {}: {body}",
            status.as_u16()
        ));
    }
    let parsed: Value = serde_json::from_str(&body)
        .map_err(|err| format!("Google Event-Import JSON ungültig: {err}"))?;
    let event_id = parsed["id"].as_str().unwrap_or("").to_string();
    Ok(GoogleWriteResult {
        remote_href: format!("{base}/events/{event_id}"),
        event_id,
        meet_url: parsed["hangoutLink"].as_str().map(ToOwned::to_owned),
    })
}

/// A Google event found by its `iCalUID`: what decides whether a later **Invitation** with that
/// UID replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleStoredEvent {
    pub event_id: String,
    pub sequence: u32,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    /// Each attendee's address with its answer.
    pub attendees: Vec<(String, Option<RsvpStatus>)>,
}

/// The event with `ical_uid` in a calendar (`events.list?iCalUID=`), `None` when there is none.
pub fn find_google_event_by_ical_uid(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    ical_uid: &str,
) -> Result<Option<GoogleStoredEvent>, String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let resp = http_client()?
        .get(format!("{base}/events"))
        .query(&[("iCalUID", ical_uid)])
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Google Event-Suche HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Google Event-Suche lesen fehlgeschlagen: {err}"))?;
    if !status.is_success() {
        return Err(format!(
            "Google Event-Suche HTTP {}: {body}",
            status.as_u16()
        ));
    }
    let parsed: Value = serde_json::from_str(&body)
        .map_err(|err| format!("Google Event-Suche JSON ungültig: {err}"))?;
    let Some(item) = parsed["items"].as_array().and_then(|items| items.first()) else {
        return Ok(None);
    };
    let (start_epoch_secs, end_epoch_secs, _, _) = parse_google_times(&item["start"], &item["end"]);
    Ok(Some(GoogleStoredEvent {
        event_id: item["id"].as_str().unwrap_or("").to_string(),
        sequence: item["sequence"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0),
        start_epoch_secs,
        end_epoch_secs,
        attendees: item["attendees"]
            .as_array()
            .map(|attendees| {
                attendees
                    .iter()
                    .map(|attendee| {
                        (
                            attendee["email"].as_str().unwrap_or("").to_string(),
                            attendee["responseStatus"]
                                .as_str()
                                .and_then(map_google_response_status),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }))
}

/// Replaces an event as a whole (`events.update`) with `event`.
pub fn update_google_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event_id: &str,
    event: &Value,
) -> Result<GoogleWriteResult, String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let url = format!("{base}/events/{event_id}");
    let resp = http_client()?
        .put(&url)
        .bearer_auth(access_token)
        .header("Content-Type", "application/json")
        .body(event.to_string())
        .send()
        .map_err(|err| format!("Google Event-Update HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!(
            "Google Event-Update HTTP {}: {body}",
            status.as_u16()
        ));
    }
    Ok(GoogleWriteResult {
        event_id: event_id.to_string(),
        remote_href: url,
        meet_url: None,
    })
}

/// Deletes an event (`events.delete`).
pub fn delete_google_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event_id: &str,
) -> Result<(), String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let resp = http_client()?
        .delete(format!("{base}/events/{event_id}"))
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Google Event-Löschen HTTP fehlgeschlagen: {err}"))?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!(
            "Google Event-Löschen HTTP {}: {body}",
            status.as_u16()
        ));
    }
    Ok(())
}

pub fn rsvp_google_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event_id: &str,
    attendee_email: &str,
    status: RsvpStatus,
) -> Result<String, String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let url = format!("{base}/events/{event_id}");
    let status_str = google_response_status(status);
    let payload = json!({
        "attendees": [{
            "email": attendee_email,
            "self": true,
            "responseStatus": status_str,
        }]
    });

    let resp = http_client()?
        .patch(&url)
        .bearer_auth(access_token)
        .header("Content-Type", "application/json")
        .body(payload.to_string())
        .send()
        .map_err(|err| format!("Google RSVP HTTP fehlgeschlagen: {err}"))?;
    let code = resp.status();
    if !code.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!("Google RSVP HTTP {}: {body}", code.as_u16()));
    }
    Ok(url)
}

/// Accept or Maybe on an **Invitation** event in a Google calendar: reads the event
/// (`events.get`) and PATCHes its whole `attendees` list back with only the entry of
/// `owner_address` (case ignored) answered. Google replaces the list as a whole, so every other
/// entry goes back as Google holds it. Fails without a write when no attendee is the owner.
/// Hands back the event read as the **Invitation** it holds (no iCalendar text), for the reply.
pub fn answer_google_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event_id: &str,
    owner_address: &str,
    status: RsvpStatus,
) -> Result<Invitation, String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let url = format!("{base}/events/{event_id}");
    let resp = http_client()?
        .get(&url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Google Event lesen HTTP fehlgeschlagen: {err}"))?;
    let code = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Google Event lesen fehlgeschlagen: {err}"))?;
    if !code.is_success() {
        return Err(format!("Google Event lesen HTTP {}: {body}", code.as_u16()));
    }
    let stored: Value =
        serde_json::from_str(&body).map_err(|err| format!("Google Event JSON ungültig: {err}"))?;
    let mut attendees = stored["attendees"].as_array().cloned().unwrap_or_default();
    let owner = attendees
        .iter_mut()
        .find(|attendee| {
            attendee["email"]
                .as_str()
                .is_some_and(|email| email.eq_ignore_ascii_case(owner_address))
        })
        .ok_or_else(|| format!("the Google event names no attendee {owner_address}"))?;
    owner["responseStatus"] = json!(google_response_status(status));
    let resp = http_client()?
        .patch(&url)
        .bearer_auth(access_token)
        .header("Content-Type", "application/json")
        .body(json!({ "attendees": attendees }).to_string())
        .send()
        .map_err(|err| format!("Google RSVP HTTP fehlgeschlagen: {err}"))?;
    let code = resp.status();
    if !code.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!("Google RSVP HTTP {}: {body}", code.as_u16()));
    }
    Ok(google_event_invitation(&stored))
}

/// A Google event read as the **Invitation** it holds: `iCalUID`, `sequence`, organizer,
/// attendees, text and times. `raw_ics` stays empty; Google keeps no iCalendar text.
fn google_event_invitation(event: &Value) -> Invitation {
    let (start_epoch_secs, end_epoch_secs, all_day_date, all_day_end_date) =
        parse_google_times(&event["start"], &event["end"]);
    let text = |field: &str| event[field].as_str().map(ToOwned::to_owned);
    Invitation {
        method: InvitationMethod::Request,
        uid: text("iCalUID").unwrap_or_default(),
        sequence: event["sequence"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0),
        organizer: event["organizer"]["email"].as_str().map(ToOwned::to_owned),
        organizer_name: event["organizer"]["displayName"]
            .as_str()
            .map(ToOwned::to_owned),
        attendees: event["attendees"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|attendee| InvitationAttendee {
                address: attendee["email"].as_str().unwrap_or("").to_string(),
                name: attendee["displayName"].as_str().map(ToOwned::to_owned),
                partstat: attendee["responseStatus"]
                    .as_str()
                    .and_then(map_google_response_status),
            })
            .collect(),
        summary: text("summary").unwrap_or_default(),
        description: text("description"),
        location: text("location"),
        start_epoch_secs,
        end_epoch_secs,
        last_end_epoch_secs: Some(end_epoch_secs),
        all_day_date,
        all_day_end_date,
        time_zone: event["start"]["timeZone"].as_str().map(ToOwned::to_owned),
        meeting_link: None,
        raw_ics: String::new(),
    }
}

fn google_response_status(status: RsvpStatus) -> &'static str {
    match status {
        RsvpStatus::Accepted => "accepted",
        RsvpStatus::Tentative => "tentative",
        RsvpStatus::Declined => "declined",
        RsvpStatus::NeedsAction => "needsAction",
    }
}

/// Declines an **Invitation** event by deleting it from its Google calendar (`events.delete`).
/// Kept apart from the **Invitation** cancel path.
pub fn decline_google_event(
    api_base: &str,
    calendar_id: &str,
    access_token: &str,
    event_id: &str,
) -> Result<(), String> {
    let base = google_calendar_source_url(api_base, calendar_id);
    let resp = http_client()?
        .delete(format!("{base}/events/{event_id}"))
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Google Event-Löschen HTTP fehlgeschlagen: {err}"))?;
    let code = resp.status();
    if !code.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!(
            "Google Event-Löschen HTTP {}: {body}",
            code.as_u16()
        ));
    }
    Ok(())
}

fn parse_google_times(start: &Value, end: &Value) -> (i64, i64, Option<String>, Option<String>) {
    if let (Some(s), Some(e)) = (start["dateTime"].as_str(), end["dateTime"].as_str())
        && let (Ok(s_dt), Ok(e_dt)) = (
            DateTime::parse_from_rfc3339(s),
            DateTime::parse_from_rfc3339(e),
        )
    {
        return (s_dt.timestamp(), e_dt.timestamp(), None, None);
    }
    if let Some(s_date) = start["date"].as_str() {
        let e_date = end["date"].as_str().unwrap_or(s_date);
        let s_ts = chrono::NaiveDate::parse_from_str(s_date, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.and_hms_opt(0, 0, 0))
            .map(|dt| Utc.from_utc_datetime(&dt).timestamp())
            .unwrap_or(0);
        let e_ts = chrono::NaiveDate::parse_from_str(e_date, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.and_hms_opt(0, 0, 0))
            .map(|dt| Utc.from_utc_datetime(&dt).timestamp())
            .unwrap_or(s_ts + 86_400);
        return (
            s_ts,
            e_ts,
            Some(s_date.to_string()),
            Some(e_date.to_string()),
        );
    }
    (0, 0, None, None)
}

fn map_google_response_status(raw: &str) -> Option<RsvpStatus> {
    match raw {
        "accepted" => Some(RsvpStatus::Accepted),
        "tentative" => Some(RsvpStatus::Tentative),
        "declined" => Some(RsvpStatus::Declined),
        "needsAction" => Some(RsvpStatus::NeedsAction),
        _ => None,
    }
}
