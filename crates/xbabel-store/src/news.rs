//! RSS 2.0 and Atom 1.0 feed parsing and conditional HTTP fetching for **NewsFeed**s.

use crate::StoreError;
use chrono::DateTime;
use reqwest::StatusCode;
use reqwest::header::{ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, USER_AGENT};
use roxmltree::{Document, Node};
use std::time::Duration;
use xbabel_core::normalize_news_feed_url;

const EXCERPT_MAX_CHARS: usize = 240;
const NEWS_FETCH_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedNewsFeed {
    pub title: Option<String>,
    pub items: Vec<ParsedNewsItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedNewsItem {
    pub item_id: String,
    pub title: String,
    pub link: String,
    pub excerpt: Option<String>,
    pub published_epoch_secs: Option<i64>,
}

/// Result of a conditional HTTP fetch for a **NewsFeed**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewsFetchOutcome {
    NotModified {
        etag: Option<String>,
        last_modified: Option<String>,
    },
    Updated {
        feed: ParsedNewsFeed,
        etag: Option<String>,
        last_modified: Option<String>,
    },
}

/// Fetches an RSS 2.0 or Atom 1.0 **NewsFeed** over HTTP(S) using `ETag` / `Last-Modified`
/// conditional headers.
pub fn fetch_news_feed(
    url: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
) -> Result<NewsFetchOutcome, StoreError> {
    let normalized = normalize_news_feed_url(url).map_err(StoreError::new)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(NEWS_FETCH_TIMEOUT)
        .build()
        .map_err(|err| StoreError::new(format!("build HTTP client failed: {err}")))?;

    let mut req = client
        .get(&normalized)
        .header(USER_AGENT, "xbabel/0.1 (+https://xbabel.dev)");
    if let Some(tag) = etag.map(str::trim).filter(|s| !s.is_empty()) {
        req = req.header(IF_NONE_MATCH, tag);
    }
    if let Some(lm) = last_modified.map(str::trim).filter(|s| !s.is_empty()) {
        req = req.header(IF_MODIFIED_SINCE, lm);
    }

    let resp = req
        .send()
        .map_err(|err| StoreError::new(format!("fetch NewsFeed failed: {err}")))?;
    let status = resp.status();
    let resp_etag = resp
        .headers()
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let resp_last_modified = resp
        .headers()
        .get(LAST_MODIFIED)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if status == StatusCode::NOT_MODIFIED {
        return Ok(NewsFetchOutcome::NotModified {
            etag: resp_etag.or_else(|| etag.map(str::to_string)),
            last_modified: resp_last_modified.or_else(|| last_modified.map(str::to_string)),
        });
    }
    if !status.is_success() {
        return Err(StoreError::new(format!(
            "NewsFeed HTTP error {}",
            status.as_u16()
        )));
    }
    let body = resp
        .text()
        .map_err(|err| StoreError::new(format!("read NewsFeed response failed: {err}")))?;
    let feed = parse_news_feed_xml(&body)?;
    Ok(NewsFetchOutcome::Updated {
        feed,
        etag: resp_etag,
        last_modified: resp_last_modified,
    })
}

/// Parses an RSS 2.0 or Atom 1.0 XML payload into a [`ParsedNewsFeed`].
pub fn parse_news_feed_xml(xml: &str) -> Result<ParsedNewsFeed, StoreError> {
    let doc = Document::parse(xml)
        .map_err(|err| StoreError::new(format!("invalid feed XML: {err}")))?;
    let root = doc.root_element();
    match root.tag_name().name() {
        "rss" => parse_rss_2(root),
        "feed" => parse_atom_1(root),
        other => Err(StoreError::new(format!(
            "unsupported feed root element <{other}>"
        ))),
    }
}

fn parse_rss_2(root: Node<'_, '_>) -> Result<ParsedNewsFeed, StoreError> {
    let channel = root
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "channel")
        .ok_or_else(|| StoreError::new("RSS feed missing <channel> element"))?;

    let title = child_text(channel, "title").and_then(non_empty_trimmed);
    let mut items = Vec::new();

    for item in channel
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "item")
    {
        let raw_title = child_text(item, "title").and_then(non_empty_trimmed);
        let guid = child_text(item, "guid").and_then(non_empty_trimmed);
        let link = child_text(item, "link")
            .and_then(non_empty_trimmed)
            .or_else(|| {
                guid.as_ref()
                    .filter(|g| g.starts_with("http://") || g.starts_with("https://"))
                    .cloned()
            })
            .unwrap_or_default();
        let title = match raw_title {
            Some(t) => t,
            None if !link.is_empty() => link.clone(),
            None => continue,
        };
        let published_epoch_secs = child_text(item, "pubDate")
            .or_else(|| child_text(item, "date"))
            .and_then(|raw| parse_feed_timestamp(&raw));
        let item_id = guid
            .or_else(|| (!link.is_empty()).then(|| link.clone()))
            .unwrap_or_else(|| {
                format!(
                    "rss:{}:{}",
                    title,
                    published_epoch_secs.unwrap_or_default()
                )
            });
        let raw_excerpt =
            child_text(item, "description").or_else(|| child_text(item, "encoded"));
        let excerpt = raw_excerpt.and_then(|raw| strip_html_to_excerpt(&raw));

        items.push(ParsedNewsItem {
            item_id,
            title,
            link,
            excerpt,
            published_epoch_secs,
        });
    }

    Ok(ParsedNewsFeed { title, items })
}

fn parse_atom_1(root: Node<'_, '_>) -> Result<ParsedNewsFeed, StoreError> {
    let title = child_text(root, "title").and_then(non_empty_trimmed);
    let mut items = Vec::new();

    for entry in root
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "entry")
    {
        let raw_title = child_text(entry, "title").and_then(non_empty_trimmed);
        let id = child_text(entry, "id").and_then(non_empty_trimmed);
        let link = atom_entry_link(entry).unwrap_or_default();
        let title = match raw_title {
            Some(t) => t,
            None if !link.is_empty() => link.clone(),
            None => continue,
        };
        let published_epoch_secs = child_text(entry, "published")
            .or_else(|| child_text(entry, "updated"))
            .and_then(|raw| parse_feed_timestamp(&raw));
        let item_id = id
            .or_else(|| (!link.is_empty()).then(|| link.clone()))
            .unwrap_or_else(|| {
                format!(
                    "atom:{}:{}",
                    title,
                    published_epoch_secs.unwrap_or_default()
                )
            });
        let raw_excerpt = child_text(entry, "summary").or_else(|| child_text(entry, "content"));
        let excerpt = raw_excerpt.and_then(|raw| strip_html_to_excerpt(&raw));

        items.push(ParsedNewsItem {
            item_id,
            title,
            link,
            excerpt,
            published_epoch_secs,
        });
    }

    Ok(ParsedNewsFeed { title, items })
}

fn atom_entry_link(entry: Node<'_, '_>) -> Option<String> {
    let mut fallback = None;
    for link in entry
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "link")
    {
        let Some(href) = link.attribute("href").map(str::trim).filter(|h| !h.is_empty()) else {
            continue;
        };
        match link.attribute("rel").map(str::trim) {
            None | Some("alternate") => return Some(href.to_string()),
            _ => {
                if fallback.is_none() {
                    fallback = Some(href.to_string());
                }
            }
        }
    }
    fallback
}

fn child_text(parent: Node<'_, '_>, local_name: &str) -> Option<String> {
    parent
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == local_name)
        .map(collect_text)
}

fn collect_text(node: Node<'_, '_>) -> String {
    let mut out = String::new();
    for descendant in node.descendants() {
        if descendant.is_text()
            && let Some(text) = descendant.text()
        {
            out.push_str(text);
        }
    }
    out
}

fn non_empty_trimmed(raw: String) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn parse_feed_timestamp(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.timestamp());
    }
    if let Ok(dt) = DateTime::parse_from_rfc2822(trimmed) {
        return Some(dt.timestamp());
    }
    None
}

fn strip_html_to_excerpt(raw: &str) -> Option<String> {
    let mut no_tags = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => {
                in_tag = true;
                no_tags.push(' ');
            }
            '>' => {
                in_tag = false;
            }
            _ if !in_tag => no_tags.push(ch),
            _ => {}
        }
    }
    let decoded = decode_html_entities(&no_tags);
    let collapsed = decoded
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if collapsed.is_empty() {
        return None;
    }
    if collapsed.chars().count() <= EXCERPT_MAX_CHARS {
        Some(collapsed)
    } else {
        let mut truncated: String = collapsed.chars().take(EXCERPT_MAX_CHARS - 1).collect();
        truncated = truncated.trim_end().to_string();
        truncated.push('…');
        Some(truncated)
    }
}

fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';') {
            let entity = &after[..semi];
            if let Some(decoded) = decode_single_entity(entity) {
                out.push_str(&decoded);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

fn decode_single_entity(entity: &str) -> Option<String> {
    match entity {
        "amp" => Some("&".into()),
        "lt" => Some("<".into()),
        "gt" => Some(">".into()),
        "quot" => Some("\"".into()),
        "apos" => Some("'".into()),
        "nbsp" => Some(" ".into()),
        _ if entity.starts_with('#') => {
            let num = &entity[1..];
            let code = if let Some(hex) = num.strip_prefix(['x', 'X']) {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                num.parse::<u32>().ok()?
            };
            let ch = char::from_u32(code)?;
            Some(ch.to_string())
        }
        _ => None,
    }
}
