use super::*;
use xbabel_core::NewsFeedConfig;

/// Default page cap for the **Today** **News** briefing card before expanding.
pub const TODAY_NEWS_PAGE_CAP: usize = 15;

/// One rendered **NewsItem** row in the **Today** **News** briefing card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayNewsRow {
    pub feed_id: String,
    pub item_id: String,
    pub title: String,
    pub source_name: String,
    pub excerpt: Option<String>,
    pub relative_time: String,
    pub read: bool,
}

/// View model for the **Today** **News** briefing card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayNewsSection {
    pub categories: Vec<String>,
    pub selected_category: Option<String>,
    pub show_all: bool,
    pub expanded: bool,
    pub has_feeds: bool,
    pub unread_count: usize,
    pub total_matching: usize,
    pub rows: Vec<TodayNewsRow>,
}

impl HubController {
    /// **Today** **News** briefing view model filtered by active **Context**, category pill,
    /// `Unread | All` toggle, and initial 15-item cap.
    pub fn today_news_section(&self, now: DateTime<Local>) -> TodayNewsSection {
        let visible_feeds: HashMap<&str, &NewsFeedConfig> = self
            .config
            .news_feeds
            .iter()
            .filter(|feed| feed.enabled && self.news_feed_matches_context(feed))
            .map(|feed| (feed.id.as_str(), feed))
            .collect();

        let mut categories: Vec<String> = visible_feeds
            .values()
            .filter_map(|feed| {
                feed.category
                    .as_deref()
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .map(str::to_string)
            })
            .collect();
        categories.sort();
        categories.dedup();

        let selected_category = self
            .today_news_selected_category
            .as_ref()
            .filter(|selected| categories.iter().any(|c| c == *selected))
            .cloned();

        let mut unread_count = 0usize;
        let mut matching: Vec<TodayNewsRow> = Vec::new();
        let now_secs = now.timestamp();

        for item in &self.cached_news_items {
            let Some(feed) = visible_feeds.get(item.feed_id.as_str()).copied() else {
                continue;
            };
            let feed_category = feed
                .category
                .as_deref()
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .map(str::to_string);
            if let Some(selected) = selected_category.as_deref()
                && feed_category.as_deref() != Some(selected)
            {
                continue;
            }
            if !item.read {
                unread_count += 1;
            }
            if !self.today_news_show_all && item.read {
                continue;
            }
            let source_name = news_feed_source_name(feed);
            let ts = item.published_epoch_secs.unwrap_or(item.fetched_epoch_secs);
            let relative_time = format_news_relative_time(self.interface_language, now_secs, ts);
            matching.push(TodayNewsRow {
                feed_id: item.feed_id.clone(),
                item_id: item.item_id.clone(),
                title: item.title.clone(),
                source_name,
                excerpt: item.excerpt.clone(),
                relative_time,
                read: item.read,
            });
        }

        let total_matching = matching.len();
        if !self.today_news_expanded && matching.len() > TODAY_NEWS_PAGE_CAP {
            matching.truncate(TODAY_NEWS_PAGE_CAP);
        }

        TodayNewsSection {
            categories,
            selected_category,
            show_all: self.today_news_show_all,
            expanded: self.today_news_expanded,
            has_feeds: !visible_feeds.is_empty(),
            unread_count,
            total_matching,
            rows: matching,
        }
    }

    /// Selects a category pill (`None` = All) for the **Today** **News** card.
    pub fn set_today_news_category(&mut self, category: Option<String>) {
        self.today_news_selected_category = category
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty());
        self.today_news_expanded = false;
    }

    /// Toggles `Unread` (`false`, default) vs `All` (`true`) for the **Today** **News** card.
    pub fn set_today_news_show_all(&mut self, show_all: bool) {
        self.today_news_show_all = show_all;
        self.today_news_expanded = false;
    }

    /// Expands or collapses the **Today** **News** card past the 15-item cap.
    pub fn set_today_news_expanded(&mut self, expanded: bool) {
        self.today_news_expanded = expanded;
    }

    /// Opens a **NewsItem** link via `opener` and immediately marks it read in SQLite.
    pub fn open_today_news_item(
        &mut self,
        feed_id: &str,
        item_id: &str,
        opener: &dyn xbabel_core::UrlOpener,
    ) -> Result<bool, ProviderError> {
        let Some(idx) = self
            .cached_news_items
            .iter()
            .position(|item| item.feed_id == feed_id && item.item_id == item_id)
        else {
            return Ok(false);
        };
        let link = self.cached_news_items[idx].link.clone();
        opener.open_url(&link)?;
        if !self.cached_news_items[idx].read {
            self.store
                .set_news_item_read(feed_id, item_id, true)
                .map_err(|err| ProviderError::new(err.to_string()))?;
            self.cached_news_items[idx].read = true;
        }
        Ok(true)
    }

    /// Flips a **NewsItem**'s read state and persists it in SQLite.
    pub fn toggle_today_news_item_read(
        &mut self,
        feed_id: &str,
        item_id: &str,
    ) -> Result<Option<bool>, ProviderError> {
        let Some(idx) = self
            .cached_news_items
            .iter()
            .position(|item| item.feed_id == feed_id && item.item_id == item_id)
        else {
            return Ok(None);
        };
        let next_read = !self.cached_news_items[idx].read;
        self.store
            .set_news_item_read(feed_id, item_id, next_read)
            .map_err(|err| ProviderError::new(err.to_string()))?;
        self.cached_news_items[idx].read = next_read;
        Ok(Some(next_read))
    }

    /// Marks all currently visible unread **NewsItem**s (matching active **Context** and
    /// selected category) as read in SQLite.
    pub fn mark_all_today_news_read(&mut self) -> Result<usize, ProviderError> {
        let visible_feeds: HashMap<String, Option<String>> = self
            .config
            .news_feeds
            .iter()
            .filter(|feed| feed.enabled && self.news_feed_matches_context(feed))
            .map(|feed| {
                let category = feed
                    .category
                    .as_deref()
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .map(str::to_string);
                (feed.id.clone(), category)
            })
            .collect();

        let effective_category = self
            .today_news_selected_category
            .as_ref()
            .filter(|selected| {
                visible_feeds
                    .values()
                    .any(|cat| cat.as_deref() == Some(selected.as_str()))
            })
            .cloned();

        let keys: Vec<(String, String)> = self
            .cached_news_items
            .iter()
            .filter(|item| {
                if item.read {
                    return false;
                }
                let Some(feed_cat) = visible_feeds.get(&item.feed_id) else {
                    return false;
                };
                if let Some(selected) = effective_category.as_deref()
                    && feed_cat.as_deref() != Some(selected)
                {
                    return false;
                }
                true
            })
            .map(|item| (item.feed_id.clone(), item.item_id.clone()))
            .collect();

        if keys.is_empty() {
            return Ok(0);
        }

        let marked = self
            .store
            .mark_news_items_read(&keys)
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let key_set: HashSet<(String, String)> = keys.into_iter().collect();
        for item in &mut self.cached_news_items {
            if key_set.contains(&(item.feed_id.clone(), item.item_id.clone())) {
                item.read = true;
            }
        }
        Ok(marked)
    }

    /// Adds a **NewsFeed** from the **Today** inline `+` form, validating/normalizing the URL,
    /// assigning the active **Context** (`All` -> `Work`), persisting to `HubConfig`, and
    /// requesting a background refresh.
    pub fn add_today_news_feed(
        &mut self,
        url: &str,
        title: Option<&str>,
        category: Option<&str>,
    ) -> Result<NewsFeedConfig, ProviderError> {
        let normalized_url =
            xbabel_core::normalize_news_feed_url(url).map_err(ProviderError::new)?;
        let clean_title = title
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let clean_category = category
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let context = match self.context_filter {
            ContextFilter::All | ContextFilter::Work => ContextKind::Work,
            ContextFilter::Personal => ContextKind::Personal,
        };
        let mut next_num = self.config.news_feeds.len() + 1;
        while self
            .config
            .news_feeds
            .iter()
            .any(|feed| feed.id == format!("feed-{next_num}"))
        {
            next_num += 1;
        }
        let feed = NewsFeedConfig {
            id: format!("feed-{next_num}"),
            url: normalized_url,
            title: clean_title,
            category: clean_category,
            context,
            enabled: true,
        };
        self.config.news_feeds.push(feed.clone());
        self.persist_config()
            .map_err(|err| ProviderError::new(err.to_string()))?;
        self.news_refresh_requested = true;
        Ok(feed)
    }

    /// Signals that the background **NewsFeed** sync loop should run a manual refresh.
    pub fn request_news_feed_refresh(&mut self) {
        self.news_refresh_requested = true;
    }

    /// Whether a manual **NewsFeed** refresh has been requested and not yet consumed.
    pub fn news_feed_refresh_pending(&self) -> bool {
        self.news_refresh_requested
    }

    pub fn today_news_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "News",
        }
    }

    pub fn today_news_all_categories_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Alle",
            InterfaceLanguage::English => "All",
        }
    }

    pub fn today_news_unread_tab_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Ungelesen",
            InterfaceLanguage::English => "Unread",
        }
    }

    pub fn today_news_all_tab_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Alle",
            InterfaceLanguage::English => "All",
        }
    }

    pub fn today_news_mark_all_read_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Alle gelesen",
            InterfaceLanguage::English => "Mark all read",
        }
    }

    pub fn today_news_refresh_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Feeds aktualisieren",
            InterfaceLanguage::English => "Refresh feeds",
        }
    }

    pub fn today_news_add_feed_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Feed hinzufügen",
            InterfaceLanguage::English => "Add feed",
        }
    }

    pub fn today_news_url_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "https://…",
        }
    }

    pub fn today_news_title_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Titel (optional)",
            InterfaceLanguage::English => "Title (optional)",
        }
    }

    pub fn today_news_category_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kategorie (optional)",
            InterfaceLanguage::English => "Category (optional)",
        }
    }

    pub fn today_news_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Speichern",
            InterfaceLanguage::English => "Save",
        }
    }

    pub fn today_news_empty_no_feeds(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Noch keine NewsFeeds abonniert",
            InterfaceLanguage::English => "No news feeds subscribed yet",
        }
    }

    pub fn today_news_empty_all_read(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Alles gelesen",
            InterfaceLanguage::English => "All caught up",
        }
    }

    pub fn today_news_mark_read_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Als gelesen markieren",
            InterfaceLanguage::English => "Mark as read",
        }
    }

    pub fn today_news_mark_unread_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Als ungelesen markieren",
            InterfaceLanguage::English => "Mark as unread",
        }
    }

    pub fn today_news_show_more_label(&self, remaining: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("{remaining} weitere anzeigen"),
            InterfaceLanguage::English => format!("Show {remaining} more"),
        }
    }

    pub fn today_news_show_less_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Weniger anzeigen",
            InterfaceLanguage::English => "Show less",
        }
    }

    pub(crate) fn news_feed_matches_context(&self, feed: &NewsFeedConfig) -> bool {
        matches!(
            (self.context_filter, feed.context),
            (ContextFilter::All, _)
                | (ContextFilter::Work, ContextKind::Work)
                | (ContextFilter::Personal, ContextKind::Personal)
        )
    }
}

pub(crate) fn news_feed_source_name(feed: &NewsFeedConfig) -> String {
    if let Some(title) = feed.title.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        return title.to_string();
    }
    let after_scheme = feed
        .url
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(feed.url.as_str());
    let authority = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .split('@')
        .next_back()
        .unwrap_or("");
    let host = authority.split(':').next().unwrap_or("").trim();
    if !host.is_empty() {
        return host.strip_prefix("www.").unwrap_or(host).to_string();
    }
    feed.url.clone()
}

fn format_news_relative_time(
    language: InterfaceLanguage,
    now_secs: i64,
    item_secs: i64,
) -> String {
    let diff = (now_secs - item_secs).max(0);
    if diff < 60 {
        return match language {
            InterfaceLanguage::German => "gerade eben".into(),
            InterfaceLanguage::English => "just now".into(),
        };
    }
    if diff < 3600 {
        let mins = diff / 60;
        return match language {
            InterfaceLanguage::German => format!("vor {mins} Min."),
            InterfaceLanguage::English => format!("{mins}m ago"),
        };
    }
    if diff < 86_400 {
        let hours = diff / 3600;
        return match language {
            InterfaceLanguage::German => format!("vor {hours} Std."),
            InterfaceLanguage::English => format!("{hours}h ago"),
        };
    }
    let days = diff / 86_400;
    match language {
        InterfaceLanguage::German => format!("vor {days} Tg."),
        InterfaceLanguage::English => format!("{days}d ago"),
    }
}
