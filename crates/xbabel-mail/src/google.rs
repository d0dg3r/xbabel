//! Google People and Gmail (Personal).

use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde_json::Value;
use url::Url;
use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, ContextKind,
    MAIL_HISTORY_WINDOW_SECS, MailMessage, MailProvider, MailSourceConfig, ProviderError,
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
        .append_pair("personFields", "names,emailAddresses")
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
        return Err(format!("People HTTP {}: {body}", status.as_u16()));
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
        entries.push(AddressBookEntry {
            source_id: source_id.to_string(),
            display_name,
            emails,
            phones: Vec::new(),
            context,
        });
    }
    Ok(entries)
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
        return Err(format!("Gmail list HTTP {}: {body}", status.as_u16()));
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
            return Err(format!("Gmail meta HTTP {}: {body}", status.as_u16()));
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
            return Err(ProviderError::new(format!(
                "Gmail body HTTP {}: {body}",
                status.as_u16()
            )));
        }
        let parsed: Value = serde_json::from_str(&body)
            .map_err(|err| ProviderError::new(format!("Gmail body JSON invalid: {err}")))?;
        Ok(parsed["snippet"].as_str().map(str::to_string))
    }
}
