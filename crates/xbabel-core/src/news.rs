//! Domain types for **NewsFeed** subscriptions and **NewsItem** entries.

use crate::ContextKind;
use serde::{Deserialize, Serialize};

fn default_news_feed_enabled() -> bool {
    true
}

/// A user-subscribed **NewsFeed** persisted in the **Hub** configuration and included in a
/// **HubBackup**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsFeedConfig {
    pub id: String,
    pub url: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    pub context: ContextKind,
    #[serde(default = "default_news_feed_enabled")]
    pub enabled: bool,
}

/// A single article entry fetched from a **NewsFeed**, persisted in SQLite outside **HubBackup**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsItem {
    pub feed_id: String,
    pub item_id: String,
    pub title: String,
    pub link: String,
    pub excerpt: Option<String>,
    pub published_epoch_secs: Option<i64>,
    pub fetched_epoch_secs: i64,
    pub read: bool,
}

/// Per-**NewsFeed** conditional HTTP and sync health metadata stored in SQLite outside
/// **HubBackup**.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NewsFeedState {
    pub feed_id: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub last_fetched_epoch_secs: Option<i64>,
    pub last_error: Option<String>,
}

/// Validates a **NewsFeed** URL, automatically prepending `https://` when the scheme is omitted
/// and rejecting non-`http`/`https` schemes or malformed hosts.
pub fn normalize_news_feed_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("NewsFeed URL is empty.".into());
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err("NewsFeed URL must not contain whitespace.".into());
    }
    let candidate = if let Some((scheme, rest)) = trimmed.split_once("://") {
        if scheme.eq_ignore_ascii_case("http") {
            format!("http://{rest}")
        } else if scheme.eq_ignore_ascii_case("https") {
            format!("https://{rest}")
        } else {
            return Err("Only http:// and https:// NewsFeed URLs are supported.".into());
        }
    } else {
        let authority_end = trimmed.find(['/', '?', '#']).unwrap_or(trimmed.len());
        let head = &trimmed[..authority_end];
        if let Some((before_colon, after_colon)) = head.split_once(':') {
            let is_port = !before_colon.is_empty()
                && !after_colon.is_empty()
                && after_colon.chars().all(|c| c.is_ascii_digit());
            if !is_port {
                return Err("Only http:// and https:// NewsFeed URLs are supported.".into());
            }
        }
        format!("https://{trimmed}")
    };

    let parsed = url::Url::parse(&candidate)
        .map_err(|err| format!("Invalid NewsFeed URL: {err}"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Only http:// and https:// NewsFeed URLs are supported.".into());
    }
    let host = parsed
        .host_str()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| "NewsFeed URL is missing a valid host.".to_string())?;
    let _ = host;
    Ok(candidate)
}
