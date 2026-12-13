//! Microsoft Graph contacts and mail (Work).

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde_json::Value;
use url::Url;
use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, AddressBookWrite,
    ContextKind, MAIL_HISTORY_WINDOW_SECS, MailMessage, MailProvider, MailSourceConfig,
    ProviderError,
};
use xbabel_store::{AvatarCache, AvatarLookup};

pub const GRAPH_API_BASE: &str = "https://graph.microsoft.com/v1.0/me";
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);

/// Target entity for fetching a Microsoft Graph profile photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphPhotoTarget<'a> {
    /// Outlook personal contact photo (`contacts/{id}/photo/$value`).
    Contact(&'a str),
    /// Entra / Microsoft 365 directory user photo (`users/{id}/photos/240x240/$value`).
    User(&'a str),
    /// Microsoft 365 Group / Teams logo (`groups/{id}/photo/$value`).
    Group(&'a str),
}

/// Raw image bytes and MIME type returned by Microsoft Graph photo endpoints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphPhotoBytes {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

/// Fetch raw profile photo bytes from Microsoft Graph.
///
/// Returns `Ok(None)` when Graph responds with HTTP `404` (contact/user has no photo)
/// or an empty body, and `Err(...)` for transport or non-404 HTTP failures.
pub fn fetch_graph_person_photo_bytes(
    api_base: &str,
    access_token: &str,
    target: GraphPhotoTarget<'_>,
) -> Result<Option<GraphPhotoBytes>, String> {
    let base = api_base.trim_end_matches('/');
    let url = match target {
        GraphPhotoTarget::Contact(id) => {
            format!("{base}/contacts/{}/photo/$value", urlencoding_path(id))
        }
        GraphPhotoTarget::User(id) => {
            format!(
                "{base}/users/{}/photos/240x240/$value",
                urlencoding_path(id)
            )
        }
        GraphPhotoTarget::Group(id) => {
            format!("{base}/groups/{}/photo/$value", urlencoding_path(id))
        }
    };
    let resp = http_client()?
        .get(&url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Graph photo HTTP failed: {err}"))?;
    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !status.is_success() {
        let body = resp.text().unwrap_or_default();
        return Err(format!("Graph photo HTTP {}: {body}", status.as_u16()));
    }
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("image/jpeg")
        .to_string();
    let bytes = resp
        .bytes()
        .map_err(|err| format!("Graph photo read failed: {err}"))?
        .to_vec();
    if bytes.is_empty() {
        return Ok(None);
    }
    Ok(Some(GraphPhotoBytes {
        bytes,
        content_type,
    }))
}

/// Why `fetch_remote_photo_bytes` refused a URL: fixed, it never repeats the URL.
pub const REMOTE_PHOTO_NEEDS_HTTPS: &str = "remote avatars load only over https";

/// Fetch raw photo bytes from a direct HTTPS avatar URL (e.g. Google People `photos[].url`).
///
/// Returns `Ok(None)` on HTTP `404` or empty body, and `Err(...)` for transient/HTTP failures.
pub fn fetch_remote_photo_bytes(url: &str) -> Result<Option<GraphPhotoBytes>, String> {
    if !reqwest::Url::parse(url).is_ok_and(|parsed| parsed.scheme() == "https") {
        return Err(REMOTE_PHOTO_NEEDS_HTTPS.to_string());
    }
    let resp = http_client()?
        .get(url)
        .send()
        .map_err(|err| format!("Remote photo HTTP failed: {err}"))?;
    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(format!("Remote photo HTTP {}", status.as_u16()));
    }
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("image/jpeg")
        .to_string();
    let bytes = resp
        .bytes()
        .map_err(|err| format!("Remote photo read failed: {err}"))?
        .to_vec();
    if bytes.is_empty() {
        return Ok(None);
    }
    Ok(Some(GraphPhotoBytes {
        bytes,
        content_type,
    }))
}

/// Resolve a Microsoft Graph contact/user photo through [`AvatarCache`].
///
/// Returns cached hits immediately, skips HTTP on active 24h negative hits,
/// stores `200` image bytes into `cache`, and records `404` as a negative marker.
pub fn load_graph_person_photo_into_cache(
    api_base: &str,
    access_token: &str,
    target: GraphPhotoTarget<'_>,
    cache: &AvatarCache,
    cache_key: &str,
    now: SystemTime,
) -> Result<Option<PathBuf>, String> {
    match cache.lookup(cache_key, now) {
        AvatarLookup::Hit(path) => return Ok(Some(path)),
        AvatarLookup::NegativeHit => return Ok(None),
        AvatarLookup::Miss => {}
    }
    match fetch_graph_person_photo_bytes(api_base, access_token, target)? {
        Some(photo) => cache
            .store(cache_key, &photo.bytes, &photo.content_type, now)
            .map(Some)
            .map_err(|err| format!("AvatarCache store failed: {err}")),
        None => {
            cache
                .mark_missing(cache_key, now)
                .map_err(|err| format!("AvatarCache mark_missing failed: {err}"))?;
            Ok(None)
        }
    }
}

pub fn graph_mail_secret_key(account_id: &AccountId) -> String {
    xbabel_core::outlook_graph_secret_key(account_id)
}

fn http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("xbabel/0.1 (GraphMail)")
        .timeout(HTTP_TIMEOUT)
        .build()
        .map_err(|err| format!("HTTP client failed: {err}"))
}

fn parse_graph_email_address(value: &Value) -> Option<String> {
    value["emailAddress"]["address"]
        .as_str()
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            value["address"]
                .as_str()
                .map(str::to_string)
                .filter(|s| !s.is_empty())
        })
}

fn parse_address_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(parse_graph_email_address)
        .collect()
}

pub fn fetch_graph_contacts(
    api_base: &str,
    access_token: &str,
    source_id: &str,
    context: ContextKind,
) -> Result<Vec<AddressBookEntry>, String> {
    let mut url = Url::parse(&format!("{}/contacts", api_base.trim_end_matches('/')))
        .map_err(|err| format!("contacts URL invalid: {err}"))?;
    url.query_pairs_mut().append_pair("$top", "200");

    let resp = http_client()?
        .get(url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Graph contacts HTTP failed: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Graph contacts read failed: {err}"))?;
    if !status.is_success() {
        return Err(format!("Graph contacts HTTP {}: {body}", status.as_u16()));
    }
    let parsed: Value =
        serde_json::from_str(&body).map_err(|err| format!("Graph contacts JSON invalid: {err}"))?;
    let mut entries = Vec::new();
    for item in parsed["value"].as_array().cloned().unwrap_or_default() {
        let display_name = item["displayName"].as_str().unwrap_or("").to_string();
        let mut emails = Vec::new();
        if let Some(addrs) = item["emailAddresses"].as_array() {
            for addr in addrs {
                if let Some(address) = addr["address"].as_str()
                    && !address.is_empty()
                {
                    emails.push(address.to_string());
                }
            }
        }
        if emails.is_empty() && display_name.is_empty() {
            continue;
        }
        let mut phones = Vec::new();
        if let Some(values) = item["businessPhones"].as_array() {
            for value in values {
                if let Some(phone) = value.as_str().filter(|phone| !phone.is_empty()) {
                    phones.push(phone.to_string());
                }
            }
        }
        entries.push(AddressBookEntry {
            source_id: source_id.to_string(),
            display_name,
            emails,
            phones,
            image: None,
            context,
        });
    }
    Ok(entries)
}

pub fn fetch_graph_mail_messages(
    api_base: &str,
    access_token: &str,
    source_id: &str,
    context: ContextKind,
    from_epoch_secs: i64,
    to_epoch_secs: i64,
) -> Result<Vec<MailMessage>, String> {
    let start = DateTime::<Utc>::from_timestamp(from_epoch_secs, 0)
        .unwrap_or_else(Utc::now)
        .to_rfc3339();
    let end = DateTime::<Utc>::from_timestamp(to_epoch_secs, 0)
        .unwrap_or_else(Utc::now)
        .to_rfc3339();
    let mut url = Url::parse(&format!("{}/messages", api_base.trim_end_matches('/')))
        .map_err(|err| format!("messages URL invalid: {err}"))?;
    url.query_pairs_mut()
        .append_pair(
            "$filter",
            &format!("receivedDateTime ge {start} and receivedDateTime le {end}"),
        )
        .append_pair("$top", "100")
        .append_pair(
            "$select",
            "id,subject,bodyPreview,receivedDateTime,from,toRecipients,ccRecipients,hasAttachments",
        );

    let resp = http_client()?
        .get(url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Graph mail HTTP failed: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Graph mail read failed: {err}"))?;
    if !status.is_success() {
        return Err(format!("Graph mail HTTP {}: {body}", status.as_u16()));
    }
    let parsed: Value =
        serde_json::from_str(&body).map_err(|err| format!("Graph mail JSON invalid: {err}"))?;
    let mut messages = Vec::new();
    for item in parsed["value"].as_array().cloned().unwrap_or_default() {
        let Some(id) = item["id"].as_str() else {
            continue;
        };
        let sent_at = item["receivedDateTime"]
            .as_str()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.timestamp())
            .unwrap_or(0);
        let from = parse_graph_email_address(&item["from"])
            .into_iter()
            .collect::<Vec<_>>();
        messages.push(MailMessage {
            id: id.to_string(),
            source_id: source_id.to_string(),
            context,
            subject: item["subject"].as_str().unwrap_or("").to_string(),
            snippet: item["bodyPreview"].as_str().unwrap_or("").to_string(),
            sent_at_epoch_secs: sent_at,
            from,
            to: parse_address_list(&item["toRecipients"]),
            cc: parse_address_list(&item["ccRecipients"]),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        });
    }
    Ok(messages)
}

pub struct GraphContactsProvider<'a> {
    pub source: &'a AddressBookSourceConfig,
    pub access_token: &'a str,
    pub api_base: &'a str,
}

impl AddressBookProvider for GraphContactsProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
        fetch_graph_contacts(
            self.api_base,
            self.access_token,
            &self.source.id,
            self.source.context,
        )
        .map_err(ProviderError::new)
    }

    fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
        self.ensure_source(&write.source_id)?;
        let url = format!("{}/contacts", self.api_base.trim_end_matches('/'));
        graph_contact_request(
            reqwest::Method::POST,
            &url,
            self.access_token,
            Some(&graph_contact_body(&write)),
        )
        .map(|_| ())
        .map_err(ProviderError::new)
    }

    fn replace_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
        self.ensure_source(&write.source_id)?;
        let id = find_graph_contact_id(self.api_base, self.access_token, &write.emails)
            .map_err(ProviderError::new)?;
        let url = format!(
            "{}/contacts/{}",
            self.api_base.trim_end_matches('/'),
            urlencoding_path(&id)
        );
        graph_contact_request(
            reqwest::Method::PATCH,
            &url,
            self.access_token,
            Some(&graph_contact_body(&write)),
        )
        .map(|_| ())
        .map_err(ProviderError::new)
    }

    fn remove_entry(&mut self, source_id: &str, email: &str) -> Result<(), ProviderError> {
        self.ensure_source(source_id)?;
        let id = find_graph_contact_id(self.api_base, self.access_token, &[email.to_string()])
            .map_err(ProviderError::new)?;
        let url = format!(
            "{}/contacts/{}",
            self.api_base.trim_end_matches('/'),
            urlencoding_path(&id)
        );
        graph_contact_request(reqwest::Method::DELETE, &url, self.access_token, None)
            .map(|_| ())
            .map_err(ProviderError::new)
    }
}

impl GraphContactsProvider<'_> {
    fn ensure_source(&self, source_id: &str) -> Result<(), ProviderError> {
        if self.source.id != source_id {
            return Err(ProviderError::new(
                "write names a different AddressBookSource",
            ));
        }
        Ok(())
    }
}

fn graph_contact_body(write: &AddressBookWrite) -> Value {
    let email_addresses: Vec<Value> = write
        .emails
        .iter()
        .map(|address| {
            serde_json::json!({
                "address": address,
                "name": write.display_name,
            })
        })
        .collect();
    serde_json::json!({
        "displayName": write.display_name,
        "emailAddresses": email_addresses,
        "businessPhones": write.phones,
    })
}

fn graph_contact_request(
    method: reqwest::Method,
    url: &str,
    access_token: &str,
    body: Option<&Value>,
) -> Result<String, String> {
    let client = http_client()?;
    let mut request = client.request(method, url).bearer_auth(access_token);
    if let Some(body) = body {
        let encoded = serde_json::to_string(body)
            .map_err(|err| format!("Graph contacts JSON invalid: {err}"))?;
        request = request
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(encoded);
    }
    let response = request
        .send()
        .map_err(|err| format!("Graph contacts HTTP failed: {err}"))?;
    let status = response.status();
    let text = response
        .text()
        .map_err(|err| format!("Graph contacts read failed: {err}"))?;
    if !status.is_success() {
        return Err(format!("Graph contacts HTTP {}: {text}", status.as_u16()));
    }
    Ok(text)
}

fn find_graph_contact_id(
    api_base: &str,
    access_token: &str,
    emails: &[String],
) -> Result<String, String> {
    let mut url = Url::parse(&format!("{}/contacts", api_base.trim_end_matches('/')))
        .map_err(|err| format!("contacts URL invalid: {err}"))?;
    url.query_pairs_mut().append_pair("$top", "200");
    let body = graph_contact_request(reqwest::Method::GET, url.as_str(), access_token, None)?;
    let parsed: Value =
        serde_json::from_str(&body).map_err(|err| format!("Graph contacts JSON invalid: {err}"))?;
    for item in parsed["value"].as_array().into_iter().flatten() {
        let Some(id) = item["id"].as_str().filter(|id| !id.is_empty()) else {
            continue;
        };
        let matches = item["emailAddresses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|address| address["address"].as_str())
            .any(|address| {
                emails
                    .iter()
                    .any(|email| address.trim().eq_ignore_ascii_case(email.trim()))
            });
        if matches {
            return Ok(id.to_string());
        }
    }
    Err("Graph contact not found for that email".into())
}

pub struct GraphMailProvider<'a> {
    pub source: &'a MailSourceConfig,
    pub access_token: &'a str,
    pub api_base: &'a str,
}

impl MailProvider for GraphMailProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, ProviderError> {
        let from = from_epoch_secs.max(to_epoch_secs.saturating_sub(MAIL_HISTORY_WINDOW_SECS));
        fetch_graph_mail_messages(
            self.api_base,
            self.access_token,
            &self.source.id,
            self.source.context,
            from,
            to_epoch_secs,
        )
        .map_err(ProviderError::new)
    }

    fn fetch_body(&self, message_id: &str) -> Result<Option<String>, ProviderError> {
        let url = format!(
            "{}/messages/{}",
            self.api_base.trim_end_matches('/'),
            urlencoding_path(message_id)
        );
        let resp = http_client()
            .map_err(ProviderError::new)?
            .get(&url)
            .bearer_auth(self.access_token)
            .query(&[("$select", "body")])
            .send()
            .map_err(|err| ProviderError::new(format!("Graph body HTTP failed: {err}")))?;
        let status = resp.status();
        let body = resp
            .text()
            .map_err(|err| ProviderError::new(format!("Graph body read failed: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(format!(
                "Graph body HTTP {}: {body}",
                status.as_u16()
            )));
        }
        let parsed: Value = serde_json::from_str(&body)
            .map_err(|err| ProviderError::new(format!("Graph body JSON invalid: {err}")))?;
        Ok(parsed["body"]["content"].as_str().map(str::to_string))
    }
}

fn urlencoding_path(raw: &str) -> String {
    url::form_urlencoded::byte_serialize(raw.as_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use serde_json::{Value, json};
    use xbabel_core::{
        AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceKind, AddressBookWrite,
        ContextKind,
    };

    #[test]
    fn a_remote_avatar_over_plain_http_is_refused_before_any_request() {
        let err = super::fetch_remote_photo_bytes("http://photos.example.org/alice.jpg")
            .expect_err("refused");
        assert_eq!(err, super::REMOTE_PHOTO_NEEDS_HTTPS);
    }

    use super::*;

    struct StoredContact {
        id: String,
        display_name: String,
        emails: Vec<String>,
        phones: Vec<String>,
    }

    #[derive(Clone)]
    struct RecordedRequest {
        method: String,
        path: String,
        body: String,
    }

    struct GraphContactsDouble {
        base: String,
        requests: Arc<Mutex<Vec<RecordedRequest>>>,
    }

    impl GraphContactsDouble {
        fn start() -> Self {
            Self::start_with(Vec::new())
        }

        fn start_with(seed: Vec<StoredContact>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let base = format!("http://{}", listener.local_addr().expect("addr"));
            let contacts = Arc::new(Mutex::new(seed));
            let requests = Arc::new(Mutex::new(Vec::new()));
            let live = Arc::clone(&contacts);
            let recorded = Arc::clone(&requests);
            thread::spawn(move || {
                for incoming in listener.incoming() {
                    let mut stream = match incoming {
                        Ok(stream) => stream,
                        Err(_) => continue,
                    };
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let (method, path, body) = read_http_request(&mut stream);
                    recorded.lock().expect("requests").push(RecordedRequest {
                        method: method.clone(),
                        path: path.clone(),
                        body: body.clone(),
                    });
                    let (status, reason, response) =
                        serve_graph_contact(&live, &method, &path, &body);
                    write_http_response(&mut stream, status, reason, &response);
                }
            });
            Self { base, requests }
        }
    }

    fn serve_graph_contact(
        contacts: &Mutex<Vec<StoredContact>>,
        method: &str,
        path: &str,
        body: &str,
    ) -> (u16, &'static str, String) {
        let path_only = path.split('?').next().unwrap_or(path).trim_end_matches('/');
        if method == "POST" && path_only == "/contacts" {
            let (display_name, emails, phones) = entry_from_json(body);
            let mut contacts = contacts.lock().expect("contacts");
            let id = format!("contact-{}", contacts.len() + 1);
            contacts.push(StoredContact {
                id: id.clone(),
                display_name,
                emails,
                phones,
            });
            return (201, "Created", json!({ "id": id }).to_string());
        }
        if method == "GET" && path_only == "/contacts" {
            let contacts = contacts.lock().expect("contacts");
            let value: Vec<Value> = contacts
                .iter()
                .map(|contact| {
                    json!({
                        "id": contact.id,
                        "displayName": contact.display_name,
                        "emailAddresses": contact.emails.iter().map(|address| json!({
                            "address": address,
                        })).collect::<Vec<_>>(),
                        "businessPhones": contact.phones,
                    })
                })
                .collect();
            return (200, "OK", json!({ "value": value }).to_string());
        }
        if let Some(id) = path_only.strip_prefix("/contacts/") {
            if method == "PATCH" {
                let (display_name, emails, phones) = entry_from_json(body);
                let mut contacts = contacts.lock().expect("contacts");
                if let Some(contact) = contacts.iter_mut().find(|contact| contact.id == id) {
                    contact.display_name = display_name;
                    contact.emails = emails;
                    contact.phones = phones;
                }
                return (200, "OK", "{}".to_string());
            }
            if method == "DELETE" {
                let mut contacts = contacts.lock().expect("contacts");
                contacts.retain(|contact| contact.id != id);
                return (204, "No Content", String::new());
            }
        }
        (404, "Not Found", json!({ "error": "missing" }).to_string())
    }

    fn entry_from_json(body: &str) -> (String, Vec<String>, Vec<String>) {
        let parsed: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        let display_name = parsed["displayName"].as_str().unwrap_or("").to_string();
        let emails = parsed["emailAddresses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item["address"].as_str().map(str::to_string))
            .collect();
        let mut phones = parsed["businessPhones"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|phone| phone.as_str().map(str::to_string))
            .collect::<Vec<_>>();
        if let Some(mobile) = parsed["mobilePhone"]
            .as_str()
            .filter(|phone| !phone.is_empty())
        {
            phones.push(mobile.to_string());
        }
        if let Some(home) = parsed["homePhones"].as_array() {
            for phone in home {
                if let Some(phone) = phone.as_str().filter(|phone| !phone.is_empty()) {
                    phones.push(phone.to_string());
                }
            }
        }
        (display_name, emails, phones)
    }

    fn read_http_request(stream: &mut TcpStream) -> (String, String, String) {
        let mut buf = Vec::new();
        let mut tmp = [0u8; 2048];
        let header_end = loop {
            let n = stream.read(&mut tmp).unwrap_or(0);
            if n == 0 {
                break None;
            }
            buf.extend_from_slice(&tmp[..n]);
            if let Some(end) = buf.windows(4).position(|window| window == b"\r\n\r\n") {
                break Some(end + 4);
            }
        };
        let Some(header_end) = header_end else {
            return (String::new(), String::new(), String::new());
        };
        let headers = String::from_utf8_lossy(&buf[..header_end]).to_string();
        let content_length = headers
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                if name.eq_ignore_ascii_case("content-length") {
                    value.trim().parse::<usize>().ok()
                } else {
                    None
                }
            })
            .unwrap_or(0);
        let mut body = buf[header_end..].to_vec();
        while body.len() < content_length {
            let n = stream.read(&mut tmp).unwrap_or(0);
            if n == 0 {
                break;
            }
            body.extend_from_slice(&tmp[..n]);
        }
        body.truncate(content_length);
        let request_line = headers.lines().next().unwrap_or("");
        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or("").to_string();
        let path = parts.next().unwrap_or("").to_string();
        (method, path, String::from_utf8_lossy(&body).into_owned())
    }

    fn write_http_response(stream: &mut TcpStream, status: u16, reason: &str, body: &str) {
        let response = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
    }

    fn provider_for<'a>(
        source: &'a AddressBookSourceConfig,
        base: &'a str,
    ) -> GraphContactsProvider<'a> {
        GraphContactsProvider {
            source,
            access_token: "memory-token",
            api_base: base,
        }
    }

    #[test]
    fn graph_address_book_provider_creates_replaces_and_deletes_one_entry() {
        let double = GraphContactsDouble::start();
        let source = AddressBookSourceConfig {
            id: "ab-graph".into(),
            account_id: AccountId("work".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Graph".into(),
            enabled: true,
            url: double.base.clone(),
            username: None,
        };
        let mut provider = provider_for(&source, &double.base);

        assert!(provider.list_entries().expect("list").is_empty());

        provider
            .create_entry(AddressBookWrite {
                source_id: "ab-graph".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@example.com".into(), "ada@work.example".into()],
                phones: vec!["+41791234567".into(), "+41442000000".into()],
            })
            .expect("create");

        assert_eq!(
            provider.list_entries().expect("list after create"),
            vec![AddressBookEntry {
                source_id: "ab-graph".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@example.com".into(), "ada@work.example".into()],
                phones: vec!["+41791234567".into(), "+41442000000".into()],
                image: None,
                context: ContextKind::Work,
            }]
        );

        provider
            .replace_entry(AddressBookWrite {
                source_id: "ab-graph".into(),
                display_name: "Augusta Ada King".into(),
                emails: vec!["ada@example.com".into(), "ada.king@example.com".into()],
                phones: vec!["+41790000001".into()],
            })
            .expect("replace");

        assert_eq!(
            provider.list_entries().expect("list after replace"),
            vec![AddressBookEntry {
                source_id: "ab-graph".into(),
                display_name: "Augusta Ada King".into(),
                emails: vec!["ada@example.com".into(), "ada.king@example.com".into()],
                phones: vec!["+41790000001".into()],
                image: None,
                context: ContextKind::Work,
            }]
        );

        provider
            .remove_entry("ab-graph", "ada@example.com")
            .expect("delete");

        assert!(
            provider
                .list_entries()
                .expect("list after delete")
                .is_empty(),
            "the AddressBookSource still lists the deleted entry"
        );
    }

    #[test]
    fn graph_replace_and_delete_send_only_that_entry() {
        let double = GraphContactsDouble::start_with(vec![
            StoredContact {
                id: "contact-ada".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@example.com".into()],
                phones: vec!["+41791234567".into()],
            },
            StoredContact {
                id: "contact-grace".into(),
                display_name: "Grace Hopper".into(),
                emails: vec!["grace@example.com".into()],
                phones: vec!["+41790000000".into()],
            },
        ]);
        let source = AddressBookSourceConfig {
            id: "ab-graph".into(),
            account_id: AccountId("work".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Graph".into(),
            enabled: true,
            url: double.base.clone(),
            username: None,
        };
        let mut provider = provider_for(&source, &double.base);

        provider
            .replace_entry(AddressBookWrite {
                source_id: "ab-graph".into(),
                display_name: "Augusta Ada King".into(),
                emails: vec!["ada@example.com".into(), "ada.king@example.com".into()],
                phones: vec!["+41790000001".into()],
            })
            .expect("replace");
        provider
            .remove_entry("ab-graph", "ada@example.com")
            .expect("delete");

        let requests = double.requests.lock().expect("requests").clone();
        let patches: Vec<_> = requests
            .iter()
            .filter(|request| request.method == "PATCH")
            .collect();
        let deletes: Vec<_> = requests
            .iter()
            .filter(|request| request.method == "DELETE")
            .collect();
        assert_eq!(patches.len(), 1);
        assert_eq!(
            patches[0]
                .path
                .split('?')
                .next()
                .unwrap_or("")
                .trim_end_matches('/'),
            "/contacts/contact-ada"
        );
        assert_eq!(
            serde_json::from_str::<Value>(&patches[0].body).expect("patch json"),
            json!({
                "businessPhones": ["+41790000001"],
                "displayName": "Augusta Ada King",
                "emailAddresses": [
                    {"address": "ada@example.com", "name": "Augusta Ada King"},
                    {"address": "ada.king@example.com", "name": "Augusta Ada King"}
                ]
            })
        );
        assert_eq!(deletes.len(), 1);
        assert!(deletes[0].body.is_empty());
        assert_eq!(
            deletes[0]
                .path
                .split('?')
                .next()
                .unwrap_or("")
                .trim_end_matches('/'),
            "/contacts/contact-ada"
        );
        assert!(requests.iter().all(|request| {
            request.method != "PATCH" && request.method != "DELETE"
                || !request.path.contains("contact-grace")
        }));
        for request in &requests {
            let recorded = format!("{} {} {}", request.method, request.path, request.body);
            let recorded = recorded.to_ascii_lowercase();
            for word in ["street", "photo", "birthday", "note", "distribution"] {
                assert!(
                    !recorded.contains(word),
                    "the double recorded {word} on {} {}",
                    request.method,
                    request.path
                );
            }
        }

        assert_eq!(
            provider.list_entries().expect("list"),
            vec![AddressBookEntry {
                source_id: "ab-graph".into(),
                display_name: "Grace Hopper".into(),
                emails: vec!["grace@example.com".into()],
                phones: vec!["+41790000000".into()],
                image: None,
                context: ContextKind::Work,
            }]
        );
    }
}
