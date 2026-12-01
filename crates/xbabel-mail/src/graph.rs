//! Microsoft Graph contacts and mail (Work).

use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde_json::Value;
use url::Url;
use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, ContextKind,
    MAIL_HISTORY_WINDOW_SECS, MailMessage, MailProvider, MailSourceConfig, ProviderError,
};

pub const GRAPH_API_BASE: &str = "https://graph.microsoft.com/v1.0/me";
const HTTP_TIMEOUT: Duration = Duration::from_secs(15);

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
    let mut url = Url::parse(&format!(
        "{}/contacts",
        api_base.trim_end_matches('/')
    ))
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
    let parsed: Value = serde_json::from_str(&body)
        .map_err(|err| format!("Graph contacts JSON invalid: {err}"))?;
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
