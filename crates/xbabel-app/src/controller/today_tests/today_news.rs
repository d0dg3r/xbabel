use super::*;
use xbabel_core::{NewsFeedConfig, NewsItem};
use xbabel_store::NewsStore;

fn sample_feed(
    id: &str,
    title: Option<&str>,
    url: &str,
    category: Option<&str>,
    context: ContextKind,
    enabled: bool,
) -> NewsFeedConfig {
    NewsFeedConfig {
        id: id.into(),
        url: url.into(),
        title: title.map(str::to_string),
        category: category.map(str::to_string),
        context,
        enabled,
    }
}

fn sample_item(
    feed_id: &str,
    item_id: &str,
    title: &str,
    published_epoch_secs: i64,
    read: bool,
) -> NewsItem {
    NewsItem {
        feed_id: feed_id.into(),
        item_id: item_id.into(),
        title: title.into(),
        link: format!("https://example.com/{feed_id}/{item_id}"),
        excerpt: Some(format!("Excerpt for {title}")),
        published_epoch_secs: Some(published_epoch_secs),
        fetched_epoch_secs: published_epoch_secs,
        read,
    }
}

#[test]
fn today_news_section_filters_by_context_and_enabled_without_changing_chat_unread() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let ts = now.timestamp() - 300;
    store
        .upsert_news_items(
            "feed-work",
            &[sample_item("feed-work", "w1", "Rust 1.90", ts, false)],
        )
        .expect("upsert work");
    store
        .upsert_news_items(
            "feed-personal",
            &[sample_item(
                "feed-personal",
                "p1",
                "Swiss Alps",
                ts - 60,
                false,
            )],
        )
        .expect("upsert personal");
    store
        .upsert_news_items(
            "feed-disabled",
            &[sample_item("feed-disabled", "d1", "Hidden Item", ts, false)],
        )
        .expect("upsert disabled");

    let config = HubConfig {
        news_feeds: vec![
            sample_feed(
                "feed-work",
                Some("Rust Blog"),
                "https://blog.rust-lang.org/feed.xml",
                Some("Tech"),
                ContextKind::Work,
                true,
            ),
            sample_feed(
                "feed-personal",
                Some("SRF"),
                "https://srf.ch/news.xml",
                Some("World"),
                ContextKind::Personal,
                true,
            ),
            sample_feed(
                "feed-disabled",
                Some("Muted"),
                "https://muted.example.com/rss",
                Some("Muted"),
                ContextKind::Work,
                false,
            ),
        ],
        ..HubConfig::default()
    };

    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    let all_section = hub.today_news_section(now);
    let all_titles: Vec<&str> = all_section.rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(all_titles, vec!["Rust 1.90", "Swiss Alps"]);
    assert_eq!(all_section.unread_count, 2);

    // Unread NewsItems must never inflate chat unread counters in Today header or rail.
    assert_eq!(hub.today_header(now).unread_total, 0);
    assert!(hub.area_rail().iter().all(|e| e.unread_count.is_none()));

    hub.set_context_filter(ContextFilter::Work);
    let work_titles: Vec<String> = hub
        .today_news_section(now)
        .rows
        .into_iter()
        .map(|r| r.title)
        .collect();
    assert_eq!(work_titles, vec!["Rust 1.90"]);

    hub.set_context_filter(ContextFilter::Personal);
    let personal_titles: Vec<String> = hub
        .today_news_section(now)
        .rows
        .into_iter()
        .map(|r| r.title)
        .collect();
    assert_eq!(personal_titles, vec!["Swiss Alps"]);
}

#[test]
fn today_news_section_filters_by_category_pill() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let ts = now.timestamp() - 120;
    store
        .upsert_news_items(
            "f-tech",
            &[sample_item("f-tech", "t1", "Kernel 7", ts, false)],
        )
        .expect("upsert tech");
    store
        .upsert_news_items(
            "f-sec",
            &[sample_item("f-sec", "s1", "CVE Alert", ts - 10, false)],
        )
        .expect("upsert sec");

    let config = HubConfig {
        news_feeds: vec![
            sample_feed(
                "f-tech",
                Some("LWN"),
                "https://lwn.net/rss",
                Some("Tech"),
                ContextKind::Work,
                true,
            ),
            sample_feed(
                "f-sec",
                Some("CERT"),
                "https://cert.ch/rss",
                Some("Security"),
                ContextKind::Work,
                true,
            ),
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    let initial = hub.today_news_section(now);
    assert_eq!(initial.categories, vec!["Security", "Tech"]);
    assert_eq!(initial.selected_category, None);
    assert_eq!(initial.rows.len(), 2);

    hub.set_today_news_category(Some("Security".into()));
    let filtered = hub.today_news_section(now);
    assert_eq!(filtered.selected_category.as_deref(), Some("Security"));
    let titles: Vec<&str> = filtered.rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(titles, vec!["CVE Alert"]);

    hub.set_today_news_category(None);
    assert_eq!(hub.today_news_section(now).rows.len(), 2);
}

#[test]
fn today_news_section_defaults_to_unread_and_toggles_all() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let ts = now.timestamp() - 120;
    store
        .upsert_news_items(
            "f1",
            &[
                sample_item("f1", "unread-1", "Fresh Story", ts, false),
                sample_item("f1", "read-1", "Old Story", ts - 60, true),
            ],
        )
        .expect("upsert");
    let config = HubConfig {
        news_feeds: vec![sample_feed(
            "f1",
            Some("Heise"),
            "https://heise.de/rss",
            None,
            ContextKind::Work,
            true,
        )],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    let unread_only = hub.today_news_section(now);
    assert!(!unread_only.show_all);
    let titles: Vec<&str> = unread_only.rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(titles, vec!["Fresh Story"]);

    hub.set_today_news_show_all(true);
    let all = hub.today_news_section(now);
    assert!(all.show_all);
    let all_titles: Vec<&str> = all.rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(all_titles, vec!["Fresh Story", "Old Story"]);
}

#[test]
fn today_news_section_caps_initial_page_at_15_and_expands() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let base = now.timestamp() - 10_000;
    let items: Vec<NewsItem> = (0..20)
        .map(|i| {
            sample_item(
                "f1",
                &format!("id-{i:02}"),
                &format!("Headline {i}"),
                base + i * 60,
                false,
            )
        })
        .collect();
    store.upsert_news_items("f1", &items).expect("upsert 20");

    let config = HubConfig {
        news_feeds: vec![sample_feed(
            "f1",
            Some("Wire"),
            "https://wire.example.com/rss",
            None,
            ContextKind::Work,
            true,
        )],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    let collapsed = hub.today_news_section(now);
    assert!(!collapsed.expanded);
    assert_eq!(collapsed.total_matching, 20);
    assert_eq!(collapsed.rows.len(), 15);

    hub.set_today_news_expanded(true);
    let expanded = hub.today_news_section(now);
    assert!(expanded.expanded);
    assert_eq!(expanded.total_matching, 20);
    assert_eq!(expanded.rows.len(), 20);
}

struct RecordingUrlOpener {
    opened: std::sync::Mutex<Vec<String>>,
}

impl RecordingUrlOpener {
    fn new() -> Self {
        Self {
            opened: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn opened_urls(&self) -> Vec<String> {
        self.opened.lock().expect("lock").clone()
    }
}

impl xbabel_core::UrlOpener for RecordingUrlOpener {
    fn open_url(&self, url: &str) -> Result<(), ProviderError> {
        self.opened.lock().expect("lock").push(url.to_string());
        Ok(())
    }
}

#[test]
fn opening_a_today_news_item_invokes_url_opener_and_persists_read_state() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("hub.sqlite");
    let mut store = SqliteHubStore::open(&db_path).expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    store
        .upsert_news_items(
            "f1",
            &[sample_item(
                "f1",
                "a1",
                "Deep Dive",
                now.timestamp() - 60,
                false,
            )],
        )
        .expect("upsert");
    let config = HubConfig {
        news_feeds: vec![sample_feed(
            "f1",
            Some("Blog"),
            "https://example.com/rss",
            None,
            ContextKind::Work,
            true,
        )],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let opener = RecordingUrlOpener::new();

    assert!(
        hub.open_today_news_item("f1", "a1", &opener)
            .expect("open item")
    );
    assert_eq!(opener.opened_urls(), vec!["https://example.com/f1/a1"]);
    assert!(hub.today_news_section(now).rows.is_empty());

    // Verify read state persisted in SQLite.
    let reopened = SqliteHubStore::open(&db_path).expect("reopen");
    let items = reopened.list_news_items().expect("list");
    assert_eq!(items.len(), 1);
    assert!(items[0].read);
}

#[test]
fn toggling_a_today_news_item_read_state_flips_and_persists() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("hub.sqlite");
    let mut store = SqliteHubStore::open(&db_path).expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    store
        .upsert_news_items(
            "f1",
            &[sample_item(
                "f1",
                "a1",
                "Toggle Me",
                now.timestamp() - 60,
                false,
            )],
        )
        .expect("upsert");
    let config = HubConfig {
        news_feeds: vec![sample_feed(
            "f1",
            Some("Blog"),
            "https://example.com/rss",
            None,
            ContextKind::Work,
            true,
        )],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    assert_eq!(
        hub.toggle_today_news_item_read("f1", "a1")
            .expect("toggle 1"),
        Some(true)
    );
    assert_eq!(hub.today_news_section(now).unread_count, 0);

    assert_eq!(
        hub.toggle_today_news_item_read("f1", "a1")
            .expect("toggle 2"),
        Some(false)
    );
    assert_eq!(hub.today_news_section(now).unread_count, 1);

    let reopened = SqliteHubStore::open(&db_path).expect("reopen");
    assert!(!reopened.list_news_items().expect("list")[0].read);
}

#[test]
fn marking_all_today_news_read_marks_only_visible_items_in_sqlite() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("hub.sqlite");
    let mut store = SqliteHubStore::open(&db_path).expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let ts = now.timestamp() - 120;
    store
        .upsert_news_items(
            "f-tech",
            &[
                sample_item("f-tech", "t1", "Tech 1", ts, false),
                sample_item("f-tech", "t2", "Tech 2", ts - 10, false),
            ],
        )
        .expect("upsert tech");
    store
        .upsert_news_items(
            "f-personal",
            &[sample_item(
                "f-personal",
                "p1",
                "Personal 1",
                ts - 20,
                false,
            )],
        )
        .expect("upsert personal");

    let config = HubConfig {
        news_feeds: vec![
            sample_feed(
                "f-tech",
                Some("Tech"),
                "https://tech.example.com/rss",
                Some("Tech"),
                ContextKind::Work,
                true,
            ),
            sample_feed(
                "f-personal",
                Some("Home"),
                "https://home.example.com/rss",
                Some("Home"),
                ContextKind::Personal,
                true,
            ),
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    hub.set_context_filter(ContextFilter::Work);
    let marked = hub.mark_all_today_news_read().expect("mark all");
    assert_eq!(marked, 2);
    assert_eq!(hub.today_news_section(now).unread_count, 0);

    // Personal item remains unread in SQLite and in Personal context.
    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(hub.today_news_section(now).unread_count, 1);

    let reopened = SqliteHubStore::open(&db_path).expect("reopen");
    let unread_ids: Vec<String> = reopened
        .list_news_items()
        .expect("list")
        .into_iter()
        .filter(|i| !i.read)
        .map(|i| i.item_id)
        .collect();
    assert_eq!(unread_ids, vec!["p1"]);
}

#[test]
fn adding_a_today_news_feed_normalizes_url_assigns_context_and_persists() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(config_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    // Reject invalid / non-http(s) URLs.
    assert!(hub.add_today_news_feed("   ", None, None).is_err());
    assert!(
        hub.add_today_news_feed("javascript:alert(1)", None, None)
            .is_err()
    );
    assert!(
        hub.add_today_news_feed("file:///etc/passwd", None, None)
            .is_err()
    );

    // ContextFilter::All maps to ContextKind::Work; bare host gets https:// prepended.
    hub.set_context_filter(ContextFilter::All);
    let work_feed = hub
        .add_today_news_feed("blog.rust-lang.org/feed.xml", Some("  "), Some(" Tech "))
        .expect("add work feed");
    assert_eq!(work_feed.url, "https://blog.rust-lang.org/feed.xml");
    assert_eq!(work_feed.title, None);
    assert_eq!(work_feed.category.as_deref(), Some("Tech"));
    assert_eq!(work_feed.context, ContextKind::Work);
    assert!(work_feed.enabled);
    assert!(hub.news_feed_refresh_pending());

    // ContextFilter::Personal maps to ContextKind::Personal.
    hub.set_context_filter(ContextFilter::Personal);
    let personal_feed = hub
        .add_today_news_feed("https://srf.ch/news.xml", Some("SRF"), None)
        .expect("add personal feed");
    assert_eq!(personal_feed.context, ContextKind::Personal);
    assert_eq!(personal_feed.title.as_deref(), Some("SRF"));

    let reloaded = xbabel_store::load_config(&config_path).expect("reload config");
    assert_eq!(reloaded.news_feeds.len(), 2);
    assert_eq!(
        reloaded.news_feeds[0].url,
        "https://blog.rust-lang.org/feed.xml"
    );
    assert_eq!(reloaded.news_feeds[1].context, ContextKind::Personal);
}

#[test]
fn german_empty_news_state_names_news_feeds_in_plain_words() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");

    assert_eq!(
        hub.today_news_empty_no_feeds(),
        "Noch keine News-Feeds abonniert"
    );
}

#[test]
fn today_news_labels_are_localized_without_eszett() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    hub.resolve_interface_language("de-CH");
    let de = [
        hub.today_news_heading(),
        hub.today_news_all_categories_label(),
        hub.today_news_unread_tab_label(),
        hub.today_news_all_tab_label(),
        hub.today_news_mark_all_read_label(),
        hub.today_news_refresh_label(),
        hub.today_news_add_feed_label(),
        hub.today_news_url_placeholder(),
        hub.today_news_title_placeholder(),
        hub.today_news_category_placeholder(),
        hub.today_news_save_label(),
        hub.today_news_empty_no_feeds(),
        hub.today_news_empty_all_read(),
        hub.today_news_mark_read_label(),
        hub.today_news_mark_unread_label(),
        hub.today_news_show_less_label(),
    ];
    assert_eq!(de[0], "News");
    assert_eq!(de[2], "Ungelesen");
    assert_eq!(de[4], "Alle gelesen");
    assert!(de.iter().all(|s| !s.contains('ß')));
    assert!(!hub.today_news_show_more_label(5).contains('ß'));

    hub.resolve_interface_language("en");
    assert_eq!(hub.today_news_heading(), "News");
    assert_eq!(hub.today_news_all_categories_label(), "All");
    assert_eq!(hub.today_news_unread_tab_label(), "Unread");
    assert_eq!(hub.today_news_all_tab_label(), "All");
    assert_eq!(hub.today_news_mark_all_read_label(), "Mark all read");
    assert_eq!(hub.today_news_refresh_label(), "Refresh feeds");
    assert_eq!(hub.today_news_add_feed_label(), "Add feed");
    assert_eq!(hub.today_news_show_more_label(5), "Show 5 more");

    // Manual refresh hook sets the pending flag.
    assert!(!hub.news_feed_refresh_pending());
    hub.request_news_feed_refresh();
    assert!(hub.news_feed_refresh_pending());
}

#[test]
fn news_sync_populates_enabled_feeds_and_skips_disabled() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&db_path).expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let config = HubConfig {
        news_feeds: vec![
            sample_feed(
                "f-on",
                Some("Enabled"),
                "https://on.example.com/rss",
                Some("Tech"),
                ContextKind::Work,
                true,
            ),
            sample_feed(
                "f-off",
                Some("Disabled"),
                "https://off.example.com/rss",
                Some("Tech"),
                ContextKind::Work,
                false,
            ),
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    let mut seen_ids = Vec::new();
    let changed = hub.sync_enabled_news_feeds_with(now.timestamp(), |job| {
        seen_ids.push(job.feed_id.clone());
        Ok(xbabel_store::NewsFetchOutcome::Updated {
            feed: xbabel_store::ParsedNewsFeed {
                title: Some("Enabled".to_string()),
                items: vec![xbabel_store::ParsedNewsItem {
                    item_id: "i1".to_string(),
                    title: "Headline 1".to_string(),
                    link: "https://on.example.com/1".to_string(),
                    excerpt: Some("Short excerpt".to_string()),
                    published_epoch_secs: Some(now.timestamp() - 60),
                }],
            },
            etag: Some("\"v1\"".to_string()),
            last_modified: None,
        })
    });

    assert!(changed);
    assert_eq!(seen_ids, vec!["f-on"]);
    let section = hub.today_news_section(now);
    assert_eq!(section.rows.len(), 1);
    assert_eq!(section.rows[0].title, "Headline 1");
    let reopened = SqliteHubStore::open(&db_path).expect("reopen");
    assert_eq!(reopened.list_news_items().expect("list").len(), 1);
}

#[test]
fn news_sync_autofills_untitled_feed_and_preserves_read_state() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.toml");
    let db_path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&db_path).expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let config = HubConfig {
        news_feeds: vec![sample_feed(
            "f1",
            None,
            "https://blog.example.com/feed.xml",
            None,
            ContextKind::Work,
            true,
        )],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot_with_secrets(
        config,
        Some(config_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let make_outcome = || {
        Ok(xbabel_store::NewsFetchOutcome::Updated {
            feed: xbabel_store::ParsedNewsFeed {
                title: Some("Rust Blog".to_string()),
                items: vec![xbabel_store::ParsedNewsItem {
                    item_id: "post-1".to_string(),
                    title: "Release Notes".to_string(),
                    link: "https://blog.example.com/post-1".to_string(),
                    excerpt: None,
                    published_epoch_secs: Some(now.timestamp() - 30),
                }],
            },
            etag: Some("\"e1\"".to_string()),
            last_modified: None,
        })
    };

    hub.sync_enabled_news_feeds_with(now.timestamp(), |_| make_outcome());
    let reloaded = xbabel_store::load_config(&config_path).expect("reload config");
    assert_eq!(reloaded.news_feeds[0].title.as_deref(), Some("Rust Blog"));

    // Mark read, then re-sync and verify read state survives.
    hub.toggle_today_news_item_read("f1", "post-1")
        .expect("mark read");
    assert_eq!(hub.today_news_section(now).unread_count, 0);

    hub.sync_enabled_news_feeds_with(now.timestamp() + 60, |_| make_outcome());
    assert_eq!(hub.today_news_section(now).unread_count, 0);
}

#[test]
fn news_sync_isolates_failing_feed_with_diagnostic_event() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let config = HubConfig {
        news_feeds: vec![
            sample_feed(
                "f-bad",
                Some("Broken"),
                "https://broken.example.com/rss",
                None,
                ContextKind::Work,
                true,
            ),
            sample_feed(
                "f-good",
                Some("Good"),
                "https://good.example.com/rss",
                None,
                ContextKind::Work,
                true,
            ),
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let capture = xbabel_core::diagnostics::install_capture();

    hub.sync_enabled_news_feeds_with(now.timestamp(), |job| {
        if job.feed_id == "f-bad" {
            Err(StoreError::new("HTTP 503 Service Unavailable"))
        } else {
            Ok(xbabel_store::NewsFetchOutcome::Updated {
                feed: xbabel_store::ParsedNewsFeed {
                    title: Some("Good".to_string()),
                    items: vec![xbabel_store::ParsedNewsItem {
                        item_id: "g1".to_string(),
                        title: "Healthy Item".to_string(),
                        link: "https://good.example.com/1".to_string(),
                        excerpt: None,
                        published_epoch_secs: Some(now.timestamp() - 10),
                    }],
                },
                etag: None,
                last_modified: None,
            })
        }
    });

    assert_eq!(hub.today_news_section(now).rows.len(), 1);
    assert_eq!(hub.today_news_section(now).rows[0].title, "Healthy Item");

    let settings_rows = hub.settings_news_feeds();
    let bad_row = settings_rows.iter().find(|r| r.id == "f-bad").expect("bad");
    assert!(
        bad_row
            .last_error
            .as_deref()
            .is_some_and(|err| err.contains("503"))
    );
    let good_row = settings_rows
        .iter()
        .find(|r| r.id == "f-good")
        .expect("good");
    assert_eq!(good_row.last_error, None);

    let diag_lines = capture.lines();
    assert!(
        diag_lines
            .iter()
            .any(|line| line.contains("news_feed_sync_failed")
                && line.contains("News feed sync failed")
                && line.contains("broken.example.com")),
        "expected diagnostic event for failing feed, got: {diag_lines:?}"
    );
}

#[test]
fn news_sync_in_flight_guard_clears_refresh_request() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        news_feeds: vec![sample_feed(
            "f1",
            Some("Blog"),
            "https://example.com/rss",
            None,
            ContextKind::Work,
            true,
        )],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    hub.request_news_feed_refresh();
    assert!(hub.news_feed_refresh_pending());

    let jobs = hub.begin_news_feed_sync().expect("first sync starts");
    assert_eq!(jobs.len(), 1);
    assert!(!hub.news_feed_refresh_pending());
    assert!(hub.begin_news_feed_sync().is_none());

    hub.finish_news_feed_sync(Vec::new());
    assert!(hub.begin_news_feed_sync().is_some());
}
