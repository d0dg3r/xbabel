use super::*;
use xbabel_core::{NewsFeedConfig, normalize_news_feed_url};

/// One configured **NewsFeed** row with its latest sync/error health for **Settings**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsNewsFeedRow {
    pub id: String,
    pub url: String,
    pub title: Option<String>,
    pub display_title: String,
    pub category: Option<String>,
    pub context: ContextKind,
    pub enabled: bool,
    pub last_fetched_epoch_secs: Option<i64>,
    pub last_error: Option<String>,
}

/// Localized labels and copy for the **Settings** `NewsFeeds` management page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsNewsFeedsCopy {
    pub overview_title: &'static str,
    pub overview_subtitle: &'static str,
    pub refresh_now: &'static str,
    pub refresh_requested: &'static str,
    pub add_heading: &'static str,
    pub edit_heading: &'static str,
    pub url_label: &'static str,
    pub url_placeholder: &'static str,
    pub title_label: &'static str,
    pub title_placeholder: &'static str,
    pub category_label: &'static str,
    pub category_placeholder: &'static str,
    pub context_label: &'static str,
    pub add_button: &'static str,
    pub save_button: &'static str,
    pub cancel_button: &'static str,
    pub list_heading: &'static str,
    pub empty_list: &'static str,
    pub edit_button: &'static str,
    pub delete_button: &'static str,
    pub enabled_label: &'static str,
    pub disabled_label: &'static str,
    pub added_notice: &'static str,
    pub updated_notice: &'static str,
    pub deleted_notice: &'static str,
}

fn clean_optional_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

impl HubController {
    fn next_news_feed_id(&self) -> String {
        let mut idx = self.config.news_feeds.len() + 1;
        loop {
            let candidate = format!("news-feed-{idx}");
            if !self
                .config
                .news_feeds
                .iter()
                .any(|feed| feed.id == candidate)
            {
                return candidate;
            }
            idx += 1;
        }
    }

    pub fn add_news_feed(
        &mut self,
        url: &str,
        title: Option<&str>,
        category: Option<&str>,
        context: ContextKind,
    ) -> Result<NewsFeedConfig, StoreError> {
        let normalized_url = normalize_news_feed_url(url).map_err(StoreError::new)?;
        if self
            .config
            .news_feeds
            .iter()
            .any(|feed| feed.url.eq_ignore_ascii_case(&normalized_url))
        {
            return Err(StoreError::new(match self.interface_language {
                InterfaceLanguage::German => "Dieser News-Feed ist bereits vorhanden.",
                InterfaceLanguage::English => "This NewsFeed is already configured.",
            }));
        }
        let feed = NewsFeedConfig {
            id: self.next_news_feed_id(),
            url: normalized_url,
            title: clean_optional_text(title),
            category: clean_optional_text(category),
            context,
            enabled: true,
        };
        self.config.news_feeds.push(feed.clone());
        self.persist_config()?;
        Ok(feed)
    }

    pub fn update_news_feed(
        &mut self,
        feed_id: &str,
        url: &str,
        title: Option<&str>,
        category: Option<&str>,
        context: ContextKind,
    ) -> Result<NewsFeedConfig, StoreError> {
        let normalized_url = normalize_news_feed_url(url).map_err(StoreError::new)?;
        if self
            .config
            .news_feeds
            .iter()
            .any(|feed| feed.id != feed_id && feed.url.eq_ignore_ascii_case(&normalized_url))
        {
            return Err(StoreError::new(match self.interface_language {
                InterfaceLanguage::German => "Dieser News-Feed ist bereits vorhanden.",
                InterfaceLanguage::English => "This NewsFeed is already configured.",
            }));
        }
        let missing = match self.interface_language {
            InterfaceLanguage::German => format!("News-Feed {feed_id} nicht gefunden."),
            InterfaceLanguage::English => format!("NewsFeed {feed_id} not found."),
        };
        let feed = self
            .config
            .news_feeds
            .iter_mut()
            .find(|feed| feed.id == feed_id)
            .ok_or_else(|| StoreError::new(missing))?;
        feed.url = normalized_url;
        feed.title = clean_optional_text(title);
        feed.category = clean_optional_text(category);
        feed.context = context;
        let updated = feed.clone();
        self.persist_config()?;
        Ok(updated)
    }

    pub fn set_news_feed_enabled(
        &mut self,
        feed_id: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        let missing = match self.interface_language {
            InterfaceLanguage::German => format!("News-Feed {feed_id} nicht gefunden."),
            InterfaceLanguage::English => format!("NewsFeed {feed_id} not found."),
        };
        let feed = self
            .config
            .news_feeds
            .iter_mut()
            .find(|feed| feed.id == feed_id)
            .ok_or_else(|| StoreError::new(missing))?;
        if feed.enabled == enabled {
            return Ok(());
        }
        feed.enabled = enabled;
        self.persist_config()
    }

    pub fn delete_news_feed(&mut self, feed_id: &str) -> Result<(), StoreError> {
        let missing = match self.interface_language {
            InterfaceLanguage::German => format!("News-Feed {feed_id} nicht gefunden."),
            InterfaceLanguage::English => format!("NewsFeed {feed_id} not found."),
        };
        let pos = self
            .config
            .news_feeds
            .iter()
            .position(|feed| feed.id == feed_id)
            .ok_or_else(|| StoreError::new(missing))?;
        self.config.news_feeds.remove(pos);
        self.persist_config()?;
        self.store.delete_news_feed_data(feed_id)?;
        Ok(())
    }

    pub fn settings_news_feeds(&self) -> Vec<SettingsNewsFeedRow> {
        let states: HashMap<String, xbabel_core::NewsFeedState> = self
            .store
            .list_news_feed_states()
            .unwrap_or_default()
            .into_iter()
            .map(|state| (state.feed_id.clone(), state))
            .collect();
        self.config
            .news_feeds
            .iter()
            .map(|feed| {
                let state = states.get(&feed.id);
                let display_title = feed
                    .title
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&feed.url)
                    .to_string();
                SettingsNewsFeedRow {
                    id: feed.id.clone(),
                    url: feed.url.clone(),
                    title: feed.title.clone(),
                    display_title,
                    category: feed.category.clone(),
                    context: feed.context,
                    enabled: feed.enabled,
                    last_fetched_epoch_secs: state.and_then(|s| s.last_fetched_epoch_secs),
                    last_error: state.and_then(|s| s.last_error.clone()),
                }
            })
            .collect()
    }

    /// Records a manual **NewsFeed** refresh request from **Settings** for the background sync loop.
    pub fn request_news_feed_refresh(&mut self) {
        self.news_feed_refresh_requested = true;
    }

    /// Whether a manual **NewsFeed** refresh is currently pending.
    pub fn news_feed_refresh_requested(&self) -> bool {
        self.news_feed_refresh_requested
    }

    /// Localized **Settings** `NewsFeeds` page labels in the active **InterfaceLanguage**.
    pub fn settings_news_feeds_copy(&self) -> SettingsNewsFeedsCopy {
        match self.interface_language {
            InterfaceLanguage::German => SettingsNewsFeedsCopy {
                overview_title: "News-Feeds",
                overview_subtitle: "RSS-2.0- und Atom-1.0-Quellen für Heute verwalten",
                refresh_now: "Jetzt aktualisieren",
                refresh_requested: "Aktualisierung angefordert",
                add_heading: "Neuen News-Feed hinzufügen",
                edit_heading: "News-Feed bearbeiten",
                url_label: "Feed-URL",
                url_placeholder: "https://example.com/rss.xml",
                title_label: "Titel (optional)",
                title_placeholder: "Wird beim ersten Abruf automatisch ergänzt",
                category_label: "Kategorie (optional)",
                category_placeholder: "z. B. Tech, Finanzen",
                context_label: "Kontext",
                add_button: "Feed hinzufügen",
                save_button: "Änderungen speichern",
                cancel_button: "Abbrechen",
                list_heading: "Konfigurierte News-Feeds",
                empty_list: "Noch keine News-Feeds konfiguriert.",
                edit_button: "Bearbeiten",
                delete_button: "Löschen",
                enabled_label: "Aktiv",
                disabled_label: "Deaktiviert",
                added_notice: "News-Feed hinzugefügt.",
                updated_notice: "News-Feed aktualisiert.",
                deleted_notice: "News-Feed entfernt.",
            },
            InterfaceLanguage::English => SettingsNewsFeedsCopy {
                overview_title: "News Feeds",
                overview_subtitle: "Manage RSS 2.0 and Atom 1.0 sources for Today",
                refresh_now: "Refresh now",
                refresh_requested: "Refresh requested",
                add_heading: "Add NewsFeed",
                edit_heading: "Edit NewsFeed",
                url_label: "Feed URL",
                url_placeholder: "https://example.com/rss.xml",
                title_label: "Title (optional)",
                title_placeholder: "Auto-filled on first fetch if left blank",
                category_label: "Category (optional)",
                category_placeholder: "e.g. Tech, Finance",
                context_label: "Context",
                add_button: "Add feed",
                save_button: "Save changes",
                cancel_button: "Cancel",
                list_heading: "Configured NewsFeeds",
                empty_list: "No NewsFeeds configured yet.",
                edit_button: "Edit",
                delete_button: "Delete",
                enabled_label: "Enabled",
                disabled_label: "Disabled",
                added_notice: "NewsFeed added.",
                updated_notice: "NewsFeed updated.",
                deleted_notice: "NewsFeed deleted.",
            },
        }
    }

    /// Localized **Context** label for a **NewsFeed** row or form toggle.
    pub fn settings_news_feed_context_label(&self, context: ContextKind) -> &'static str {
        match (self.interface_language, context) {
            (InterfaceLanguage::German, ContextKind::Work) => "Arbeit",
            (InterfaceLanguage::German, ContextKind::Personal) => "Privat",
            (InterfaceLanguage::English, ContextKind::Work) => "Work",
            (InterfaceLanguage::English, ContextKind::Personal) => "Personal",
        }
    }

    /// Localized sync/error status line for a **NewsFeed** row.
    pub fn settings_news_feed_status_line(&self, row: &SettingsNewsFeedRow) -> String {
        let synced = match row.last_fetched_epoch_secs {
            Some(secs) => {
                let formatted = Local
                    .timestamp_opt(secs, 0)
                    .single()
                    .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_else(|| secs.to_string());
                match self.interface_language {
                    InterfaceLanguage::German => format!("Zuletzt synchronisiert: {formatted}"),
                    InterfaceLanguage::English => format!("Last synced: {formatted}"),
                }
            }
            None => match self.interface_language {
                InterfaceLanguage::German => "Noch nie synchronisiert".into(),
                InterfaceLanguage::English => "Never synced".into(),
            },
        };
        match row.last_error.as_deref() {
            Some(err) if !err.trim().is_empty() => match self.interface_language {
                InterfaceLanguage::German => format!("{synced} · Fehler: {err}"),
                InterfaceLanguage::English => format!("{synced} · Error: {err}"),
            },
            _ => synced,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::NewsFeedConfig;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn news_feeds_area_appears_in_settings_catalog_with_localized_labels_and_count_badge() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            news_feeds: vec![
                NewsFeedConfig {
                    id: "feed-1".into(),
                    url: "https://example.com/rss.xml".into(),
                    title: Some("Example".into()),
                    category: Some("Tech".into()),
                    context: ContextKind::Work,
                    enabled: true,
                },
                NewsFeedConfig {
                    id: "feed-2".into(),
                    url: "https://news.example.org/atom.xml".into(),
                    title: None,
                    category: None,
                    context: ContextKind::Personal,
                    enabled: false,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

        hub.resolve_interface_language("de");
        let de_areas = hub.settings_areas();
        for existing in [
            SettingsArea::Accounts,
            SettingsArea::Devices,
            SettingsArea::Notifications,
            SettingsArea::Startup,
            SettingsArea::Sync,
            SettingsArea::Hub,
            SettingsArea::Babelfish,
            SettingsArea::HubBackup,
        ] {
            assert!(
                de_areas.iter().any(|entry| entry.area == existing),
                "missing existing settings area {existing:?}"
            );
        }
        let de_news = de_areas
            .iter()
            .find(|entry| entry.area == SettingsArea::NewsFeeds)
            .expect("NewsFeeds area in German");
        assert_eq!(de_news.name, "News-Feeds");
        assert_eq!(de_news.count_badge.as_deref(), Some("2"));

        hub.resolve_interface_language("en");
        let en_areas = hub.settings_areas();
        let en_news = en_areas
            .iter()
            .find(|entry| entry.area == SettingsArea::NewsFeeds)
            .expect("NewsFeeds area in English");
        assert_eq!(en_news.name, "News Feeds");
        assert_eq!(en_news.count_badge.as_deref(), Some("2"));
        assert_eq!(
            hub.settings_page_shape(SettingsArea::NewsFeeds),
            SettingsPageShape::Flat
        );
    }

    #[test]
    fn settings_add_news_feed_normalizes_url_and_persists_to_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let added = hub
            .add_news_feed(
                "heise.de/rss/heise-atom.xml",
                Some("  Heise Online  "),
                Some("  Tech  "),
                ContextKind::Work,
            )
            .expect("add feed");
        assert_eq!(added.url, "https://heise.de/rss/heise-atom.xml");
        assert_eq!(added.title.as_deref(), Some("Heise Online"));
        assert_eq!(added.category.as_deref(), Some("Tech"));
        assert_eq!(added.context, ContextKind::Work);
        assert!(added.enabled);
        assert!(!added.id.is_empty());

        let reloaded = xbabel_store::load_config(&path).expect("reload config");
        assert_eq!(reloaded.news_feeds, vec![added]);
    }

    #[test]
    fn settings_update_news_feed_edits_title_url_category_and_context() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let created = hub
            .add_news_feed(
                "https://example.com/rss.xml",
                Some("Old Title"),
                Some("General"),
                ContextKind::Work,
            )
            .expect("add");

        let updated = hub
            .update_news_feed(
                &created.id,
                "news.example.org/atom.xml",
                Some("New Title"),
                Some("Rust"),
                ContextKind::Personal,
            )
            .expect("update");
        assert_eq!(updated.id, created.id);
        assert_eq!(updated.url, "https://news.example.org/atom.xml");
        assert_eq!(updated.title.as_deref(), Some("New Title"));
        assert_eq!(updated.category.as_deref(), Some("Rust"));
        assert_eq!(updated.context, ContextKind::Personal);
        assert!(updated.enabled);

        let reloaded = xbabel_store::load_config(&path).expect("reload");
        assert_eq!(reloaded.news_feeds, vec![updated]);
    }

    #[test]
    fn settings_set_news_feed_enabled_toggles_and_persists() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let created = hub
            .add_news_feed("https://example.com/rss.xml", None, None, ContextKind::Work)
            .expect("add");
        assert!(created.enabled);

        hub.set_news_feed_enabled(&created.id, false)
            .expect("disable");
        assert!(!hub.config().news_feeds[0].enabled);

        let reloaded = xbabel_store::load_config(&path).expect("reload");
        assert!(!reloaded.news_feeds[0].enabled);

        hub.set_news_feed_enabled(&created.id, true)
            .expect("re-enable");
        assert!(hub.config().news_feeds[0].enabled);
    }

    #[test]
    fn settings_delete_news_feed_removes_config_and_cached_sqlite_items() {
        use xbabel_core::{NewsFeedState, NewsItem};
        use xbabel_store::NewsStore;

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let db_path = dir.path().join("hub.db");
        let mut store = SqliteHubStore::open(&db_path).expect("open db");
        store
            .upsert_news_items(
                "news-feed-1",
                &[NewsItem {
                    feed_id: "news-feed-1".into(),
                    item_id: "item-1".into(),
                    title: "Headline".into(),
                    link: "https://example.com/1".into(),
                    excerpt: Some("Summary".into()),
                    published_epoch_secs: Some(1_700_000_000),
                    fetched_epoch_secs: 1_700_000_010,
                    read: false,
                }],
            )
            .expect("seed item");
        store
            .upsert_news_feed_state(&NewsFeedState {
                feed_id: "news-feed-1".into(),
                etag: Some("\"v1\"".into()),
                last_modified: None,
                last_fetched_epoch_secs: Some(1_700_000_010),
                last_error: None,
            })
            .expect("seed state");

        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let created = hub
            .add_news_feed("https://example.com/rss.xml", None, None, ContextKind::Work)
            .expect("add");
        assert_eq!(created.id, "news-feed-1");

        hub.delete_news_feed(&created.id).expect("delete");
        assert!(hub.config().news_feeds.is_empty());

        let reloaded_cfg = xbabel_store::load_config(&path).expect("reload config");
        assert!(reloaded_cfg.news_feeds.is_empty());

        let verify_store = SqliteHubStore::open(&db_path).expect("reopen db");
        assert!(verify_store.list_news_items().expect("list").is_empty());
        assert!(
            verify_store
                .get_news_feed_state(&created.id)
                .expect("state")
                .is_none()
        );
    }

    #[test]
    fn settings_news_feeds_exposes_last_sync_timestamp_and_error_status() {
        use xbabel_core::NewsFeedState;
        use xbabel_store::NewsStore;

        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_news_feed_state(&NewsFeedState {
                feed_id: "feed-ok".into(),
                etag: Some("\"etag-1\"".into()),
                last_modified: None,
                last_fetched_epoch_secs: Some(1_700_000_500),
                last_error: None,
            })
            .expect("seed ok state");
        store
            .upsert_news_feed_state(&NewsFeedState {
                feed_id: "feed-err".into(),
                etag: None,
                last_modified: None,
                last_fetched_epoch_secs: Some(1_700_000_100),
                last_error: Some("HTTP 503 Service Unavailable".into()),
            })
            .expect("seed err state");

        let config = HubConfig {
            news_feeds: vec![
                NewsFeedConfig {
                    id: "feed-ok".into(),
                    url: "https://ok.example.com/rss.xml".into(),
                    title: Some("OK Feed".into()),
                    category: Some("Tech".into()),
                    context: ContextKind::Work,
                    enabled: true,
                },
                NewsFeedConfig {
                    id: "feed-err".into(),
                    url: "https://broken.example.com/atom.xml".into(),
                    title: None,
                    category: None,
                    context: ContextKind::Personal,
                    enabled: true,
                },
            ],
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");

        let rows = hub.settings_news_feeds();
        assert_eq!(rows.len(), 2);

        assert_eq!(rows[0].id, "feed-ok");
        assert_eq!(rows[0].display_title, "OK Feed");
        assert_eq!(rows[0].last_fetched_epoch_secs, Some(1_700_000_500));
        assert_eq!(rows[0].last_error, None);

        assert_eq!(rows[1].id, "feed-err");
        assert_eq!(rows[1].display_title, "https://broken.example.com/atom.xml");
        assert_eq!(rows[1].last_fetched_epoch_secs, Some(1_700_000_100));
        assert_eq!(
            rows[1].last_error.as_deref(),
            Some("HTTP 503 Service Unavailable")
        );
    }

    #[test]
    fn settings_request_news_feed_refresh_sets_pending_flag() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        assert!(!hub.news_feed_refresh_requested());
        hub.request_news_feed_refresh();
        assert!(hub.news_feed_refresh_requested());
    }

    #[test]
    fn settings_news_feeds_copy_localizes_for_german_and_english() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        hub.resolve_interface_language("de");
        let de = hub.settings_news_feeds_copy();
        assert_eq!(de.refresh_now, "Jetzt aktualisieren");
        assert_eq!(de.add_button, "Feed hinzufügen");
        assert_eq!(
            hub.settings_news_feed_context_label(ContextKind::Work),
            "Arbeit"
        );
        assert_eq!(
            hub.settings_news_feed_context_label(ContextKind::Personal),
            "Privat"
        );

        hub.resolve_interface_language("en");
        let en = hub.settings_news_feeds_copy();
        assert_eq!(en.refresh_now, "Refresh now");
        assert_eq!(en.add_button, "Add feed");
        assert_eq!(
            hub.settings_news_feed_context_label(ContextKind::Work),
            "Work"
        );
        assert_eq!(
            hub.settings_news_feed_context_label(ContextKind::Personal),
            "Personal"
        );
    }
}
