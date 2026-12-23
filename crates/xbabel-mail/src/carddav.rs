//! CardDAV **AddressBookSource** with a fake directory for tests and a live REPORT client.

use reqwest::Method;
use reqwest::blocking::Client;
use reqwest::redirect::Policy;
use std::time::Duration;
use xbabel_core::{
    AccountId, AddressBookEntry, AddressBookProvider, AddressBookSourceConfig, AddressBookWrite,
    ProviderError, SecretStore,
};

pub fn carddav_secret_key(account_id: &AccountId, source_id: &str) -> String {
    format!("carddav:{}:{}", account_id.0, source_id)
}

/// Minimal directory seam so tests never need a live CardDAV server.
pub trait CardDavDirectory {
    fn list_entries(&self) -> Result<Vec<AddressBookEntry>, String>;

    fn create_entry(&self, _write: &AddressBookWrite) -> Result<(), String> {
        Err("CardDAV create_entry unsupported".into())
    }

    fn replace_entry(&self, _write: &AddressBookWrite) -> Result<(), String> {
        Err("CardDAV replace_entry unsupported".into())
    }

    fn remove_entry(&self, _email: &str) -> Result<(), String> {
        Err("CardDAV remove_entry unsupported".into())
    }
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
#[derive(Clone)]
pub struct LiveCardDavDirectory {
    pub url: String,
    pub username: String,
    pub password: String,
}

/// Leaves the secret out (audit B10).
impl std::fmt::Debug for LiveCardDavDirectory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveCardDavDirectory")
            .field("url", &self.url)
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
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

        authorize(self, &self.url)?;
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

    fn create_entry(&self, write: &AddressBookWrite) -> Result<(), String> {
        let href = entry_href(&self.url, primary_email(write)?)?;
        put_vcard(self, &href, &render_vcard(write))
    }

    fn replace_entry(&self, write: &AddressBookWrite) -> Result<(), String> {
        let href = href_for_email(self, primary_email(write)?)?;
        put_vcard(self, &href, &render_vcard(write))
    }

    fn remove_entry(&self, email: &str) -> Result<(), String> {
        let href = href_for_email(self, email)?;
        delete_entry(self, &href)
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
        let close_start = xml[..close_name].rfind(close_pat).unwrap_or(close_name);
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
        let mut entries = self.directory.list_entries().map_err(ProviderError::new)?;
        for entry in &mut entries {
            entry.source_id = self.source.id.clone();
            entry.context = self.source.context;
        }
        Ok(entries)
    }

    fn create_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
        self.directory
            .create_entry(&write)
            .map_err(ProviderError::new)
    }

    fn replace_entry(&mut self, write: AddressBookWrite) -> Result<(), ProviderError> {
        self.directory
            .replace_entry(&write)
            .map_err(ProviderError::new)
    }

    fn remove_entry(&mut self, _source_id: &str, email: &str) -> Result<(), ProviderError> {
        self.directory
            .remove_entry(email)
            .map_err(ProviderError::new)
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
        image: None,
        context: xbabel_core::ContextKind::Personal,
    }
}

fn primary_email(write: &AddressBookWrite) -> Result<&str, String> {
    write
        .emails
        .iter()
        .map(String::as_str)
        .find(|email| !email.trim().is_empty())
        .ok_or_else(|| "CardDAV E-Mail fehlt".to_string())
}

fn entry_href(collection_url: &str, email: &str) -> Result<String, String> {
    let email = email.trim();
    if email.is_empty() {
        return Err("CardDAV E-Mail fehlt".into());
    }
    let slug: String = email
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let base = collection_url.trim().trim_end_matches('/');
    Ok(format!("{base}/{slug}.vcf"))
}

fn render_vcard(write: &AddressBookWrite) -> String {
    let mut lines = vec![
        "BEGIN:VCARD".to_string(),
        "VERSION:3.0".to_string(),
        format!("FN:{}", write.display_name),
    ];
    for email in &write.emails {
        if !email.trim().is_empty() {
            lines.push(format!("EMAIL;TYPE=INTERNET:{email}"));
        }
    }
    for phone in &write.phones {
        if !phone.trim().is_empty() {
            lines.push(format!("TEL:{phone}"));
        }
    }
    lines.push("END:VCARD".to_string());
    let mut body = lines.join("\r\n");
    body.push_str("\r\n");
    body
}

/// Basic auth goes only over https or to this machine, and an entry `href` the server names
/// may not take it to a foreign host (audit B4). Redirects drop the credentials on a host
/// or scheme change in `reqwest` itself.
fn authorize(directory: &LiveCardDavDirectory, url: &str) -> Result<(), String> {
    use xbabel_core::web_credentials::{
        OTHER_ORIGIN_REFUSED, PLAIN_HTTP_REFUSED, may_carry_credentials, may_follow,
    };
    if !may_carry_credentials(url) {
        return Err(PLAIN_HTTP_REFUSED.to_string());
    }
    if url != directory.url && !may_follow(&directory.url, url) {
        return Err(OTHER_ORIGIN_REFUSED.to_string());
    }
    Ok(())
}

fn carddav_http_client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .redirect(Policy::limited(5))
        .build()
        .map_err(|err| format!("CardDAV HTTP client: {err}"))
}

fn put_vcard(directory: &LiveCardDavDirectory, url: &str, body: &str) -> Result<(), String> {
    authorize(directory, url)?;
    let response = carddav_http_client()?
        .put(url)
        .basic_auth(&directory.username, Some(&directory.password))
        .header("Content-Type", "text/vcard; charset=utf-8")
        .body(body.to_string())
        .send()
        .map_err(|err| format!("CardDAV PUT failed: {err}"))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("CardDAV PUT HTTP {status}"));
    }
    Ok(())
}

fn report_address_data(directory: &LiveCardDavDirectory) -> Result<String, String> {
    let body = r#"<?xml version="1.0" encoding="utf-8"?>
<card:addressbook-query xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav">
  <d:prop>
    <d:getetag/>
    <card:address-data/>
  </d:prop>
</card:addressbook-query>"#;
    authorize(directory, &directory.url)?;
    let response = carddav_http_client()?
        .request(
            Method::from_bytes(b"REPORT").expect("REPORT"),
            &directory.url,
        )
        .basic_auth(&directory.username, Some(&directory.password))
        .header("Depth", "1")
        .header("Content-Type", "application/xml; charset=utf-8")
        .body(body)
        .send()
        .map_err(|err| format!("CardDAV REPORT failed: {err}"))?;
    let status = response.status().as_u16();
    if status != 207 && !(200..300).contains(&status) {
        return Err(format!("CardDAV REPORT HTTP {status}"));
    }
    response
        .text()
        .map_err(|err| format!("CardDAV REPORT body: {err}"))
}

fn href_for_email(directory: &LiveCardDavDirectory, email: &str) -> Result<String, String> {
    let wanted = xbabel_core::normalize_email(email);
    if wanted.is_empty() {
        return Err("CardDAV E-Mail fehlt".into());
    }
    let xml = report_address_data(directory)?;
    for (href, vcard) in parse_href_and_vcard(&xml) {
        let entry = parse_vcard(&vcard);
        if entry
            .emails
            .iter()
            .any(|found| xbabel_core::normalize_email(found) == wanted)
        {
            return Ok(absolute_href(&directory.url, &href));
        }
    }
    Err(format!("CardDAV Eintrag fehlt: {email}"))
}

fn absolute_href(collection_url: &str, href: &str) -> String {
    let href = href.trim();
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    if let Some(path) = href.strip_prefix('/')
        && let Some((scheme, rest)) = collection_url.split_once("://")
    {
        let host = rest.split('/').next().unwrap_or(rest);
        return format!("{scheme}://{host}/{path}");
    }
    let base = collection_url.trim().trim_end_matches('/');
    format!("{base}/{}", href.trim_start_matches('/'))
}

fn parse_href_and_vcard(xml: &str) -> Vec<(String, String)> {
    let lower = xml.to_ascii_lowercase();
    let mut search_from = 0;
    let mut found = Vec::new();
    while let Some(rel) = lower[search_from..].find("address-data") {
        let start_tag = search_from + rel;
        let Some(gt) = xml[start_tag..].find('>') else {
            break;
        };
        let content_start = start_tag + gt + 1;
        let Some(close_rel) = lower[content_start..].find("address-data") else {
            break;
        };
        let close_name = content_start + close_rel;
        let close_start = xml[..close_name].rfind("</").unwrap_or(close_name);
        let mut content = xml[content_start..close_start].trim();
        if let Some(inner) = content
            .strip_prefix("<![CDATA[")
            .and_then(|text| text.strip_suffix("]]>"))
        {
            content = inner.trim();
        }
        if let Some(href) = href_before(&xml[..start_tag])
            && !content.is_empty()
        {
            found.push((href, content.to_string()));
        }
        search_from = close_name + "address-data".len();
    }
    found
}

fn href_before(prefix: &str) -> Option<String> {
    let lower = prefix.to_ascii_lowercase();
    let mut from = 0;
    let mut last_open = None;
    while let Some(rel) = lower[from..].find("href") {
        let at = from + rel;
        let is_close = prefix.as_bytes().get(at.wrapping_sub(1)) == Some(&b'/');
        if !is_close && let Some(gt_rel) = prefix[at..].find('>') {
            let content_start = at + gt_rel + 1;
            if let Some(end_rel) = prefix[content_start..].find('<') {
                let value = prefix[content_start..content_start + end_rel].trim();
                if !value.is_empty() {
                    last_open = Some(value.to_string());
                }
            }
        }
        from = at + "href".len();
    }
    last_open
}

fn delete_entry(directory: &LiveCardDavDirectory, url: &str) -> Result<(), String> {
    authorize(directory, url)?;
    let response = carddav_http_client()?
        .delete(url)
        .basic_auth(&directory.username, Some(&directory.password))
        .send()
        .map_err(|err| format!("CardDAV DELETE failed: {err}"))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("CardDAV DELETE HTTP {status}"));
    }
    Ok(())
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
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    fn plain_http_directory() -> LiveCardDavDirectory {
        LiveCardDavDirectory {
            url: "http://contacts.example.org/addressbooks/alice/".into(),
            username: "alice".into(),
            password: "app-password".into(),
        }
    }

    #[test]
    fn carddav_refuses_to_list_over_plain_http_to_another_machine() {
        let err = plain_http_directory().list_entries().expect_err("refused");
        assert_eq!(err, xbabel_core::web_credentials::PLAIN_HTTP_REFUSED);
    }

    #[test]
    fn carddav_refuses_to_write_over_plain_http_to_another_machine() {
        let err = plain_http_directory()
            .remove_entry("bob@example.org")
            .expect_err("refused");
        assert_eq!(err, xbabel_core::web_credentials::PLAIN_HTTP_REFUSED);
    }

    #[test]
    fn carddav_debug_output_has_no_password() {
        let shown = format!("{:?}", plain_http_directory());
        assert!(!shown.contains("app-password"), "{shown}");
        assert!(shown.contains("alice"), "{shown}");
    }

    #[derive(Debug, Clone)]
    struct CardDavExchange {
        method: String,
        path: String,
        body: String,
    }

    #[derive(Debug)]
    struct CardDavDouble {
        exchanges: Vec<CardDavExchange>,
        cards: Vec<(String, String)>,
    }

    fn serve_carddav(initial: Vec<(String, String)>) -> (String, Arc<Mutex<CardDavDouble>>) {
        let state = Arc::new(Mutex::new(CardDavDouble {
            exchanges: Vec::new(),
            cards: initial,
        }));
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let shared = Arc::clone(&state);
        std::thread::spawn(move || {
            for _ in 0..16 {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let Some((method, path, body)) = read_exchange(&mut stream) else {
                    break;
                };
                let mut guard = shared.lock().expect("double");
                guard.exchanges.push(CardDavExchange {
                    method: method.clone(),
                    path: path.clone(),
                    body: body.clone(),
                });
                let response = match method.as_str() {
                    "PUT" => {
                        if let Some(card) = guard.cards.iter_mut().find(|(href, _)| href == &path) {
                            card.1 = body;
                        } else {
                            guard.cards.push((path, body));
                        }
                        http_response(201, "Created", "")
                    }
                    "DELETE" => {
                        guard.cards.retain(|(href, _)| href != &path);
                        http_response(204, "No Content", "")
                    }
                    "REPORT" => {
                        let xml = multistatus(&guard.cards);
                        http_response(207, "Multi-Status", &xml)
                    }
                    _ => http_response(405, "Method Not Allowed", ""),
                };
                drop(guard);
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (format!("http://{addr}"), state)
    }

    fn http_response(status: u16, reason: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/xml; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    fn read_exchange(stream: &mut std::net::TcpStream) -> Option<(String, String, String)> {
        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        let header_end = loop {
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                return None;
            }
            buf.extend_from_slice(&tmp[..n]);
            if let Some(pos) = find_subsequence(&buf, b"\r\n\r\n") {
                break pos + 4;
            }
            if buf.len() > 1024 * 1024 {
                return None;
            }
        };
        let header_text = String::from_utf8_lossy(&buf[..header_end]).into_owned();
        let content_length = content_length_of(&header_text);
        while buf.len() < header_end + content_length {
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..n]);
        }
        let body_end = header_end + content_length.min(buf.len().saturating_sub(header_end));
        let body = String::from_utf8_lossy(&buf[header_end..body_end]).into_owned();
        let request_line = header_text.lines().next().unwrap_or("");
        let mut parts = request_line.split_whitespace();
        let method = parts.next()?.to_string();
        let raw_path = parts.next()?.to_string();
        let path = raw_path.split('?').next().unwrap_or(&raw_path).to_string();
        Some((method, path, body))
    }

    fn content_length_of(headers: &str) -> usize {
        for line in headers.lines() {
            let Some((name, value)) = line.split_once(':') else {
                continue;
            };
            if name.eq_ignore_ascii_case("content-length") {
                return value.trim().parse().unwrap_or(0);
            }
        }
        0
    }

    fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
        haystack
            .windows(needle.len())
            .position(|window| window == needle)
    }

    fn multistatus(cards: &[(String, String)]) -> String {
        let mut xml = String::from(
            "<?xml version=\"1.0\"?>\n<d:multistatus xmlns:d=\"DAV:\" xmlns:card=\"urn:ietf:params:xml:ns:carddav\">\n",
        );
        for (href, vcard) in cards {
            xml.push_str(&format!(
                "  <d:response>\n    <d:href>{href}</d:href>\n    <d:propstat>\n      <d:prop>\n        <d:getetag>\"{href}\"</d:getetag>\n        <card:address-data><![CDATA[{vcard}]]></card:address-data>\n      </d:prop>\n      <d:status>HTTP/1.1 200 OK</d:status>\n    </d:propstat>\n  </d:response>\n"
            ));
        }
        xml.push_str("</d:multistatus>\n");
        xml
    }

    #[test]
    fn carddav_provider_creates_replaces_and_deletes_one_entry() {
        let (base, state) = serve_carddav(Vec::new());
        let source = AddressBookSourceConfig {
            id: "ab-carddav".into(),
            account_id: AccountId("home".into()),
            kind: xbabel_core::AddressBookSourceKind::CardDav,
            context: xbabel_core::ContextKind::Personal,
            name: "CardDAV".into(),
            enabled: true,
            url: format!("{base}/addressbooks/joe/default/"),
            username: Some("joe".into()),
        };
        let directory = LiveCardDavDirectory::from_source(&source, "s3cret").expect("directory");
        let mut provider = CardDavAddressBookProvider {
            source: &source,
            directory: &directory,
        };

        provider
            .create_entry(xbabel_core::AddressBookWrite {
                source_id: source.id.clone(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@analytical.example".into(), "ada@work.example".into()],
                phones: vec!["+41791234567".into(), "+41442001122".into()],
            })
            .expect("create");

        provider
            .replace_entry(xbabel_core::AddressBookWrite {
                source_id: source.id.clone(),
                display_name: "Ada King".into(),
                emails: vec!["ada@analytical.example".into(), "ada@work.example".into()],
                phones: vec!["+41790000001".into()],
            })
            .expect("replace");

        provider
            .remove_entry(&source.id, "ada@analytical.example")
            .expect("delete");

        let exchanges = state.lock().expect("double").exchanges.clone();
        let puts: Vec<_> = exchanges
            .iter()
            .filter(|exchange| {
                exchange.method == "PUT" && exchange.body.contains("ada@analytical.example")
            })
            .collect();
        assert_eq!(puts.len(), 2, "{exchanges:?}");
        let path = puts[0].path.clone();
        assert!(path.starts_with("/addressbooks/joe/default/"), "{path}");
        assert!(path.ends_with(".vcf"), "{path}");
        assert_eq!(puts[1].path, path);
        for needle in [
            "Ada Lovelace",
            "ada@analytical.example",
            "ada@work.example",
            "+41791234567",
            "+41442001122",
        ] {
            assert!(
                puts[0].body.contains(needle),
                "{needle} missing in {}",
                puts[0].body
            );
        }
        for needle in ["Ada King", "ada@work.example", "+41790000001"] {
            assert!(
                puts[1].body.contains(needle),
                "{needle} missing in {}",
                puts[1].body
            );
        }
        assert!(!puts[1].body.contains("Ada Lovelace"));
        assert!(!puts[1].body.contains("+41791234567"));
        assert!(!puts[1].body.contains("+41442001122"));
        let deletes: Vec<_> = exchanges
            .iter()
            .filter(|exchange| exchange.method == "DELETE")
            .collect();
        assert_eq!(deletes.len(), 1, "{exchanges:?}");
        assert_eq!(deletes[0].path, path);
    }

    #[test]
    fn carddav_replace_sends_that_entry_only_and_delete_removes_it() {
        let ada_href = "/addressbooks/joe/default/ada.vcf";
        let grace_href = "/addressbooks/joe/default/grace.vcf";
        let ada_card = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ada Lovelace\r\nEMAIL;TYPE=INTERNET:ada@analytical.example\r\nTEL:+41791234567\r\nEND:VCARD\r\n";
        let grace_card = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Grace Hopper\r\nEMAIL;TYPE=INTERNET:grace@navy.example\r\nTEL:+12025550199\r\nEND:VCARD\r\n";
        let (base, state) = serve_carddav(vec![
            (ada_href.to_string(), ada_card.to_string()),
            (grace_href.to_string(), grace_card.to_string()),
        ]);
        let source = AddressBookSourceConfig {
            id: "ab-carddav".into(),
            account_id: AccountId("home".into()),
            kind: xbabel_core::AddressBookSourceKind::CardDav,
            context: xbabel_core::ContextKind::Personal,
            name: "CardDAV".into(),
            enabled: true,
            url: format!("{base}/addressbooks/joe/default/"),
            username: Some("joe".into()),
        };
        let directory = LiveCardDavDirectory::from_source(&source, "s3cret").expect("directory");
        let mut provider = CardDavAddressBookProvider {
            source: &source,
            directory: &directory,
        };

        provider
            .replace_entry(xbabel_core::AddressBookWrite {
                source_id: source.id.clone(),
                display_name: "Ada King".into(),
                emails: vec!["ada@analytical.example".into()],
                phones: vec!["+41790000001".into()],
            })
            .expect("replace");

        provider
            .remove_entry(&source.id, "ada@analytical.example")
            .expect("delete");

        let double = state.lock().expect("double");
        let puts: Vec<_> = double
            .exchanges
            .iter()
            .filter(|exchange| exchange.method == "PUT")
            .collect();
        assert_eq!(puts.len(), 1, "{:?}", double.exchanges);
        assert_eq!(puts[0].path, ada_href);
        assert!(puts[0].body.contains("Ada King"), "{}", puts[0].body);
        assert!(
            puts[0].body.contains("ada@analytical.example"),
            "{}",
            puts[0].body
        );
        assert!(puts[0].body.contains("+41790000001"), "{}", puts[0].body);
        assert!(
            !puts[0].body.contains("grace@navy.example"),
            "{}",
            puts[0].body
        );
        let deletes: Vec<_> = double
            .exchanges
            .iter()
            .filter(|exchange| exchange.method == "DELETE")
            .collect();
        assert_eq!(deletes.len(), 1, "{:?}", double.exchanges);
        assert_eq!(deletes[0].path, ada_href);
        for exchange in &double.exchanges {
            for forbidden in [
                "ADR",
                "PHOTO",
                "BDAY",
                "NOTE",
                "X-ADDRESSBOOKSERVER-KIND",
                "KIND:GROUP",
            ] {
                assert!(
                    !exchange.body.to_ascii_uppercase().contains(forbidden),
                    "{forbidden} recorded in {} {}",
                    exchange.method,
                    exchange.body
                );
            }
        }
        assert!(
            double
                .cards
                .iter()
                .any(|(href, body)| href == grace_href && body == grace_card)
        );
        assert!(double.cards.iter().all(|(href, _)| href != ada_href));
    }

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
