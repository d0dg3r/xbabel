//! Google People and Gmail (Personal).

use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde_json::{Value, json};
use url::Url;
use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, AddressBookWrite,
    ContextKind, MAIL_HISTORY_WINDOW_SECS, MailMessage, MailProvider, MailSourceConfig,
    ProviderError, normalize_email,
};

pub const PEOPLE_API_BASE: &str = "https://people.googleapis.com/v1";
pub const GMAIL_API_BASE: &str = "https://gmail.googleapis.com/gmail/v1/users/me";
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);

pub fn people_secret_key(account_id: &AccountId) -> String {
    format!("google:oauth:{}", account_id.0)
}

pub fn gmail_secret_key(account_id: &AccountId) -> String {
    format!("google:oauth:{}", account_id.0)
}

fn http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("xbabel/0.1 (GoogleMail)")
        .timeout(HTTP_TIMEOUT)
        .build()
        .map_err(|err| format!("HTTP client failed: {err}"))
}

/// A Google API the mail adapters call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoogleApi {
    People,
    Gmail,
}

impl GoogleApi {
    /// The API's name as Google's console shows it.
    pub fn name(self) -> &'static str {
        match self {
            GoogleApi::People => "People API",
            GoogleApi::Gmail => "Gmail API",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        [GoogleApi::People, GoogleApi::Gmail]
            .into_iter()
            .find(|api| api.name() == name)
    }
}

/// Google refused because the API is switched off in the user's own Cloud project. It travels
/// as the error message (`message()`); the **Hub** reads it back with `from_message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleApiDisabled {
    pub api: GoogleApi,
    /// The console page that switches the API on, as Google returned it.
    pub activation_url: String,
}

const API_DISABLED_PREFIX: &str = "Google API disabled: ";

impl GoogleApiDisabled {
    pub fn message(&self) -> String {
        format!(
            "{API_DISABLED_PREFIX}{} {}",
            self.api.name(),
            self.activation_url
        )
    }

    pub fn from_message(message: &str) -> Option<Self> {
        let rest = message.strip_prefix(API_DISABLED_PREFIX)?;
        let (name, url) = rest.rsplit_once(' ')?;
        Some(Self {
            api: GoogleApi::from_name(name)?,
            activation_url: url.to_string(),
        })
    }

    /// Google's «service disabled» refusal: HTTP 403 with an `ErrorInfo` whose reason is
    /// `SERVICE_DISABLED` and whose metadata carries the `activationUrl`.
    fn from_refusal(api: GoogleApi, status: u16, body: &str) -> Option<Self> {
        if status != 403 {
            return None;
        }
        let parsed: Value = serde_json::from_str(body).ok()?;
        parsed["error"]["details"]
            .as_array()?
            .iter()
            .filter(|detail| {
                detail["@type"].as_str() == Some("type.googleapis.com/google.rpc.ErrorInfo")
                    && detail["reason"].as_str() == Some("SERVICE_DISABLED")
            })
            .find_map(|detail| detail["metadata"]["activationUrl"].as_str())
            .filter(|url| !url.is_empty())
            .map(|url| Self {
                api,
                activation_url: url.to_string(),
            })
    }
}

/// The error for a refused Google request: the disabled-API message when Google says the API
/// is switched off, else `{label} HTTP {status}: {body}`.
fn google_refusal(api: GoogleApi, label: &str, status: u16, body: &str) -> String {
    match GoogleApiDisabled::from_refusal(api, status, body) {
        Some(disabled) => disabled.message(),
        None => format!("{label} HTTP {status}: {body}"),
    }
}

fn ensure_source(source: &AddressBookSourceConfig, source_id: &str) -> Result<(), ProviderError> {
    if source.id != source_id {
        return Err(ProviderError::new(
            "write names a different AddressBookSource",
        ));
    }
    Ok(())
}

pub fn fetch_google_people(
    api_base: &str,
    access_token: &str,
    source_id: &str,
    context: ContextKind,
) -> Result<Vec<AddressBookEntry>, String> {
    let mut url = Url::parse(&format!(
        "{}/people/me/connections",
        api_base.trim_end_matches('/')
    ))
    .map_err(|err| format!("people URL invalid: {err}"))?;
    url.query_pairs_mut()
        .append_pair("personFields", "names,emailAddresses,photos")
        .append_pair("pageSize", "200");

    let resp = http_client()?
        .get(url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("People HTTP failed: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("People read failed: {err}"))?;
    if !status.is_success() {
        return Err(google_refusal(
            GoogleApi::People,
            "People",
            status.as_u16(),
            &body,
        ));
    }
    let parsed: Value =
        serde_json::from_str(&body).map_err(|err| format!("People JSON invalid: {err}"))?;
    let mut entries = Vec::new();
    for person in parsed["connections"]
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        let display_name = person["names"]
            .as_array()
            .and_then(|names| names.first())
            .and_then(|n| n["displayName"].as_str())
            .unwrap_or("")
            .to_string();
        let emails = person["emailAddresses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| e["value"].as_str().map(str::to_string))
            .filter(|e| !e.is_empty())
            .collect::<Vec<_>>();
        if emails.is_empty() && display_name.is_empty() {
            continue;
        }
        let image = extract_google_person_photo(&person);
        entries.push(AddressBookEntry {
            source_id: source_id.to_string(),
            display_name,
            emails,
            phones: Vec::new(),
            image,
            context,
        });
    }
    Ok(entries)
}

fn extract_google_person_photo(person: &Value) -> Option<String> {
    let photos = person["photos"].as_array()?;
    let mut fallback: Option<String> = None;
    for photo in photos {
        if photo["metadata"]["default"].as_bool() == Some(true)
            || photo["default"].as_bool() == Some(true)
        {
            continue;
        }
        let Some(url) = photo["url"]
            .as_str()
            .map(str::trim)
            .filter(|url| !url.is_empty())
        else {
            continue;
        };
        if photo["metadata"]["primary"].as_bool() == Some(true) {
            return Some(url.to_string());
        }
        if fallback.is_none() {
            fallback = Some(url.to_string());
        }
    }
    fallback
}

const PEOPLE_WRITE_FIELDS: &str = "names,emailAddresses,phoneNumbers";

fn people_exchange(request: reqwest::blocking::RequestBuilder) -> Result<String, String> {
    let resp = request
        .send()
        .map_err(|err| format!("People HTTP failed: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("People read failed: {err}"))?;
    if !status.is_success() {
        return Err(google_refusal(
            GoogleApi::People,
            "People",
            status.as_u16(),
            &body,
        ));
    }
    Ok(body)
}

fn person_body(display_name: &str, emails: &[String], phones: &[String]) -> Value {
    json!({
        "names": [{ "displayName": display_name }],
        "emailAddresses": emails
            .iter()
            .map(|value| json!({ "value": value }))
            .collect::<Vec<_>>(),
        "phoneNumbers": phones
            .iter()
            .map(|value| json!({ "value": value }))
            .collect::<Vec<_>>(),
    })
}

fn find_person_by_emails(
    api_base: &str,
    access_token: &str,
    emails: &[String],
) -> Result<(String, Option<String>), String> {
    let mut url = Url::parse(&format!(
        "{}/people/me/connections",
        api_base.trim_end_matches('/')
    ))
    .map_err(|err| format!("people URL invalid: {err}"))?;
    url.query_pairs_mut()
        .append_pair("personFields", PEOPLE_WRITE_FIELDS)
        .append_pair("pageSize", "200");
    let body = people_exchange(http_client()?.get(url).bearer_auth(access_token))?;
    let parsed: Value =
        serde_json::from_str(&body).map_err(|err| format!("People JSON invalid: {err}"))?;
    let wanted: Vec<String> = emails
        .iter()
        .map(|email| normalize_email(email))
        .filter(|email| !email.is_empty())
        .collect();
    for person in parsed["connections"].as_array().into_iter().flatten() {
        let matches = person["emailAddresses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|email| email["value"].as_str())
            .any(|value| {
                let normalized = normalize_email(value);
                wanted.iter().any(|email| email == &normalized)
            });
        if !matches {
            continue;
        }
        let resource_name = person["resourceName"].as_str().unwrap_or("").to_string();
        if resource_name.is_empty() {
            return Err("People entry has no resource name".into());
        }
        return Ok((resource_name, person["etag"].as_str().map(str::to_string)));
    }
    Err("People entry not found".into())
}

fn gmail_header_values(payload: &Value, name: &str) -> Vec<String> {
    payload["headers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|h| {
            h["name"]
                .as_str()
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
        })
        .filter_map(|h| h["value"].as_str().map(str::to_string))
        .collect()
}

fn parse_gmail_address_header(payload: &Value, name: &str) -> Vec<String> {
    gmail_header_values(payload, name)
        .into_iter()
        .flat_map(|raw| parse_address_header(&raw))
        .collect()
}

/// Split a RFC822-ish address header into email addresses.
pub fn parse_address_header(raw: &str) -> Vec<String> {
    raw.split(',')
        .filter_map(|part| {
            let part = part.trim();
            if let Some(start) = part.rfind('<') {
                let end = part.rfind('>')?;
                Some(part[start + 1..end].trim().to_string())
            } else if part.contains('@') {
                Some(part.trim().trim_matches('"').to_string())
            } else {
                None
            }
        })
        .filter(|e| !e.is_empty())
        .collect()
}

pub fn fetch_gmail_messages(
    api_base: &str,
    access_token: &str,
    source_id: &str,
    context: ContextKind,
    from_epoch_secs: i64,
    to_epoch_secs: i64,
) -> Result<Vec<MailMessage>, String> {
    let mut list_url = Url::parse(&format!("{}/messages", api_base.trim_end_matches('/')))
        .map_err(|err| format!("gmail list URL invalid: {err}"))?;
    list_url
        .query_pairs_mut()
        .append_pair("maxResults", "50")
        .append_pair(
            "q",
            &format!("after:{from_epoch_secs} before:{to_epoch_secs}"),
        );

    let resp = http_client()?
        .get(list_url)
        .bearer_auth(access_token)
        .send()
        .map_err(|err| format!("Gmail list HTTP failed: {err}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .map_err(|err| format!("Gmail list read failed: {err}"))?;
    if !status.is_success() {
        return Err(google_refusal(
            GoogleApi::Gmail,
            "Gmail list",
            status.as_u16(),
            &body,
        ));
    }
    let parsed: Value =
        serde_json::from_str(&body).map_err(|err| format!("Gmail list JSON invalid: {err}"))?;
    let ids: Vec<String> = parsed["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str().map(str::to_string))
        .collect();

    let mut messages = Vec::new();
    for id in ids {
        let meta_url = format!("{}/messages/{id}", api_base.trim_end_matches('/'));
        let resp = http_client()?
            .get(&meta_url)
            .bearer_auth(access_token)
            .query(&[("format", "full")])
            .send()
            .map_err(|err| format!("Gmail meta HTTP failed: {err}"))?;
        let status = resp.status();
        let body = resp
            .text()
            .map_err(|err| format!("Gmail meta read failed: {err}"))?;
        if !status.is_success() {
            return Err(google_refusal(
                GoogleApi::Gmail,
                "Gmail meta",
                status.as_u16(),
                &body,
            ));
        }
        let item: Value =
            serde_json::from_str(&body).map_err(|err| format!("Gmail meta JSON invalid: {err}"))?;
        let payload = &item["payload"];
        let internal = item["internalDate"]
            .as_str()
            .and_then(|s| s.parse::<i64>().ok())
            .map(|ms| ms / 1000)
            .unwrap_or(0);
        if internal < from_epoch_secs || internal > to_epoch_secs {
            continue;
        }
        messages.push(MailMessage {
            id,
            source_id: source_id.to_string(),
            context,
            subject: gmail_header_values(payload, "Subject")
                .into_iter()
                .next()
                .unwrap_or_default(),
            snippet: item["snippet"].as_str().unwrap_or("").to_string(),
            sent_at_epoch_secs: internal,
            from: parse_gmail_address_header(payload, "From"),
            to: parse_gmail_address_header(payload, "To"),
            cc: parse_gmail_address_header(payload, "Cc"),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        });
    }
    let _ = DateTime::<Utc>::from_timestamp(0, 0);
    Ok(messages)
}

pub struct GooglePeopleProvider<'a> {
    pub source: &'a AddressBookSourceConfig,
    pub access_token: &'a str,
    pub api_base: &'a str,
}

impl AddressBookProvider for GooglePeopleProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
        fetch_google_people(
            self.api_base,
            self.access_token,
            &self.source.id,
            self.source.context,
        )
        .map_err(ProviderError::new)
    }

    fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
        ensure_source(self.source, &write.source_id)?;
        let url = format!(
            "{}/people:createContact",
            self.api_base.trim_end_matches('/')
        );
        let body = person_body(&write.display_name, &write.emails, &write.phones);
        people_exchange(
            http_client()
                .map_err(ProviderError::new)?
                .post(url)
                .bearer_auth(self.access_token)
                .header("content-type", "application/json")
                .query(&[("personFields", PEOPLE_WRITE_FIELDS)])
                .body(body.to_string()),
        )
        .map_err(ProviderError::new)?;
        Ok(())
    }

    fn replace_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
        ensure_source(self.source, &write.source_id)?;
        let (resource_name, etag) =
            find_person_by_emails(self.api_base, self.access_token, &write.emails)
                .map_err(ProviderError::new)?;
        let url = format!(
            "{}/{resource_name}:updateContact",
            self.api_base.trim_end_matches('/')
        );
        let mut body = person_body(&write.display_name, &write.emails, &write.phones);
        body["resourceName"] = json!(resource_name);
        if let Some(etag) = etag {
            body["etag"] = json!(etag);
        }
        people_exchange(
            http_client()
                .map_err(ProviderError::new)?
                .patch(url)
                .bearer_auth(self.access_token)
                .header("content-type", "application/json")
                .query(&[("updatePersonFields", PEOPLE_WRITE_FIELDS)])
                .body(body.to_string()),
        )
        .map_err(ProviderError::new)?;
        Ok(())
    }

    fn remove_entry(&mut self, _source_id: &str, email: &str) -> Result<(), ProviderError> {
        let (resource_name, _) =
            find_person_by_emails(self.api_base, self.access_token, &[email.to_string()])
                .map_err(ProviderError::new)?;
        let url = format!(
            "{}/{resource_name}:deleteContact",
            self.api_base.trim_end_matches('/')
        );
        people_exchange(
            http_client()
                .map_err(ProviderError::new)?
                .delete(url)
                .bearer_auth(self.access_token),
        )
        .map_err(ProviderError::new)?;
        Ok(())
    }
}

pub struct GoogleGmailProvider<'a> {
    pub source: &'a MailSourceConfig,
    pub access_token: &'a str,
    pub api_base: &'a str,
}

impl MailProvider for GoogleGmailProvider<'_> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_messages(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<MailMessage>, ProviderError> {
        let from = from_epoch_secs.max(to_epoch_secs.saturating_sub(MAIL_HISTORY_WINDOW_SECS));
        fetch_gmail_messages(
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
            "{}/messages/{message_id}",
            self.api_base.trim_end_matches('/')
        );
        let resp = http_client()
            .map_err(ProviderError::new)?
            .get(url)
            .bearer_auth(self.access_token)
            .query(&[("format", "full")])
            .send()
            .map_err(|err| ProviderError::new(format!("Gmail body HTTP failed: {err}")))?;
        let status = resp.status();
        let body = resp
            .text()
            .map_err(|err| ProviderError::new(format!("Gmail body read failed: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(google_refusal(
                GoogleApi::Gmail,
                "Gmail body",
                status.as_u16(),
                &body,
            )));
        }
        let parsed: Value = serde_json::from_str(&body)
            .map_err(|err| ProviderError::new(format!("Gmail body JSON invalid: {err}")))?;
        Ok(parsed["snippet"].as_str().map(str::to_string))
    }
}
