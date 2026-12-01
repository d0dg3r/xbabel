//! CardDAV **AddressBookSource** with a fake directory for tests and a live REPORT client.

use reqwest::Method;
use reqwest::blocking::Client;
use reqwest::redirect::Policy;
use std::time::Duration;
use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, ProviderError,
    SecretStore,
};

pub fn carddav_secret_key(account_id: &AccountId, source_id: &str) -> String {
    format!("carddav:{}:{}", account_id.0, source_id)
}

/// Minimal directory seam so tests never need a live CardDAV server.
pub trait CardDavDirectory {
    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, String>;
}

#[derive(Debug, Default, Clone)]
pub struct FakeCardDavDirectory {
    pub entries: Vec<AddressBookEntry>,
}

impl CardDavDirectory for FakeCardDavDirectory {
    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, String> {
        Ok(self.entries.clone())
    }
}

/// Live CardDAV directory over HTTP Basic + `addressbook-query` REPORT.
#[derive(Debug, Clone)]
pub struct LiveCardDavDirectory {
    pub url: String,
    pub username: String,
    pub password: String,
}

impl LiveCardDavDirectory {
    pub fn from_source(source: &AddressBookSourceConfig, password: &str) -> Result<Self, String> {
        let url = source.url.trim();
        if url.is_empty() {
            return Err("CardDAV URL fehlt".into());
        }
        let username = source
            .username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "CardDAV username fehlt".to_string())?;
        Ok(Self {
            url: url.to_string(),
            username: username.to_string(),
            password: password.to_string(),
        })
    }
}

impl CardDavDirectory for LiveCardDavDirectory {
    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, String> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .redirect(Policy::limited(5))
            .build()
            .map_err(|err| format!("CardDAV HTTP client: {err}"))?;

        let body = r#"<?xml version="1.0" encoding="utf-8"?>
<card:addressbook-query xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav">
  <d:prop>
    <d:getetag/>
    <card:address-data/>
  </d:prop>
</card:addressbook-query>"#;

        let resp = client
            .request(Method::from_bytes(b"REPORT").expect("REPORT"), &self.url)
            .basic_auth(&self.username, Some(&self.password))
            .header("Depth", "1")
            .header("Content-Type", "application/xml; charset=utf-8")
            .body(body)
            .send()
            .map_err(|err| format!("CardDAV REPORT failed: {err}"))?;

        let status = resp.status().as_u16();
        if status != 207 && !(200..300).contains(&status) {
            return Err(format!("CardDAV REPORT HTTP {status}"));
        }

        let xml = resp
            .text()
            .map_err(|err| format!("CardDAV REPORT body: {err}"))?;
        Ok(parse_addressbook_multistatus(&xml))
    }
}

fn parse_addressbook_multistatus(xml: &str) -> Vec<AddressBookEntry> {
    let mut entries = Vec::new();
    let lower = xml.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(rel) = lower[search_from..].find("address-data") {
        let start_tag = search_from + rel;
        let Some(gt) = xml[start_tag..].find('>') else {
            break;
        };
        let content_start = start_tag + gt + 1;
        let close_pat = "</";
        let Some(close_rel) = lower[content_start..].find("address-data") else {
            break;
        };
        // Walk back to the '<' of the closing tag.
        let close_name = content_start + close_rel;
        let close_start = xml[..close_name]
            .rfind(close_pat)
            .unwrap_or(close_name);
        let mut content = xml[content_start..close_start].trim();
        if let Some(inner) = content
            .strip_prefix("<![CDATA[")
            .and_then(|s| s.strip_suffix("]]>"))
        {
            content = inner.trim();
        }
        if !content.is_empty() {
            let entry = parse_vcard(content);
            if !entry.emails.is_empty() || !entry.display_name.is_empty() {
                entries.push(entry);
            }
        }
        search_from = close_name + "address-data".len();
    }
    entries
}

pub struct CardDavAddressBookProvider<'a, D: CardDavDirectory + ?Sized> {
    pub source: &'a AddressBookSourceConfig,
    pub directory: &'a D,
}

impl<D: CardDavDirectory + ?Sized> AddressBookProvider for CardDavAddressBookProvider<'_, D> {
    fn account_id(&self) -> &AccountId {
        &self.source.account_id
    }

    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, ProviderError> {
        let mut entries = self
            .directory
            .list_entries()
            .map_err(ProviderError::new)?;
        for entry in &mut entries {
            entry.source_id = self.source.id.clone();
            entry.context = self.source.context;
        }
        Ok(entries)
    }
}

/// Load CardDAV password from the secret store (never from config.toml).
pub fn load_carddav_password(
    secrets: &dyn SecretStore,
    account_id: &AccountId,
    source_id: &str,
) -> Result<Option<String>, ProviderError> {
    secrets
        .get_secret(&carddav_secret_key(account_id, source_id))
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Parse FN / EMAIL / TEL from a single vCard body (CardDAV address-data).
pub fn parse_vcard(text: &str) -> AddressBookEntry {
    let mut display_name = String::new();
    let mut emails = Vec::new();
    let mut phones = Vec::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((name_part, value)) = split_vcard_line(line) else {
            continue;
        };
        let prop = name_part
            .split(';')
            .next()
            .unwrap_or(name_part)
            .to_ascii_uppercase();
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        match prop.as_str() {
            "FN" => {
                if display_name.is_empty() {
                    display_name = value.to_string();
                }
            }
            "EMAIL" => emails.push(value.to_string()),
            "TEL" => phones.push(value.to_string()),
            _ => {}
        }
    }

    AddressBookEntry {
        source_id: String::new(),
        display_name,
        emails,
        phones,
        context: xbabel_core::ContextKind::Personal,
    }
}

fn split_vcard_line(line: &str) -> Option<(&str, &str)> {
    let mut in_quote = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' => in_quote = !in_quote,
            ':' if !in_quote => return Some((&line[..idx], &line[idx + 1..])),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_vcard_extracts_fn_email_and_tel() {
        let card = "BEGIN:VCARD\r\n\
VERSION:3.0\r\n\
FN:Ada Lovelace\r\n\
EMAIL;TYPE=INTERNET:ada@example.com\r\n\
TEL;TYPE=CELL:+41 79 123 45 67\r\n\
TEL:sip:ada@example.com\r\n\
END:VCARD\r\n";
        let entry = parse_vcard(card);
        assert_eq!(entry.display_name, "Ada Lovelace");
        assert_eq!(entry.emails, vec!["ada@example.com".to_string()]);
        assert_eq!(
            entry.phones,
            vec![
                "+41 79 123 45 67".to_string(),
                "sip:ada@example.com".to_string()
            ]
        );
    }
}
