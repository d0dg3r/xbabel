use xbabel_core::{
    AccountId, CalendarSourceKind, CockpitSlot, CompanionWidget, ContextKind, ProviderKind,
    WidgetPlacement,
};
use xbabel_store::{
    AccountConfig, BabelfishConfig, CalendarSourceConfig, HubConfig, InMemorySecretStore,
    QuickLinkConfig, QuietHoursConfig, SecretStore, load_config, save_config,
};

#[test]
fn legacy_config_without_talk_accounts_deserializes() {
    let raw = r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#;
    let cfg: HubConfig = toml::from_str(raw).expect("parse legacy config");
    assert!(cfg.talk_accounts.is_empty());
}

#[test]
fn legacy_config_without_jitsi_always_meeting_stage_defaults_off() {
    let raw = r#"
default_jitsi_base_url = "https://meet.jit.si"
mirror_self_view = true

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#;
    let cfg: HubConfig = toml::from_str(raw).expect("parse legacy config");
    assert!(!cfg.jitsi_always_meeting_stage);
}

#[test]
fn legacy_config_without_babelfish_defaults_off_with_safe_ollama() {
    let raw = r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#;
    let cfg: HubConfig = toml::from_str(raw).expect("parse legacy config");
    assert!(!cfg.babelfish.enabled);
    assert_eq!(cfg.babelfish.ollama_base_url, "http://127.0.0.1:11434");
    assert_eq!(cfg.babelfish.model, "llama3.2");
    assert_eq!(cfg.babelfish.translate_default, "de-CH");
}

#[test]
fn partial_babelfish_section_fills_missing_fields_from_defaults() {
    let raw = r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18

[babelfish]
enabled = true
"#;
    let cfg: HubConfig = toml::from_str(raw).expect("parse partial babelfish");
    assert!(cfg.babelfish.enabled);
    assert_eq!(cfg.babelfish.ollama_base_url, "http://127.0.0.1:11434");
    assert_eq!(cfg.babelfish.model, "llama3.2");
    assert_eq!(cfg.babelfish.translate_default, "de-CH");
}

#[test]
fn missing_config_returns_defaults_and_round_trips_without_secrets() {
    let dir = tempfile::tempdir().expect("create tempdir");
    let config_path = dir.path().join("xbabel/config.toml");

    let defaults = load_config(&config_path).expect("load missing config");
    assert_eq!(defaults.default_jitsi_base_url, "https://meet.jit.si");
    assert!(defaults.accounts.is_empty());
    assert!(defaults.calendar_sources.is_empty());
    assert_eq!(defaults.work_quiet_hours.active_start_hour, 8);
    assert_eq!(defaults.work_quiet_hours.active_end_hour, 18);

    let custom = HubConfig {
        default_jitsi_base_url: "https://meet.example.lan".into(),
        work_default_calendar_id: Some("src-work-caldav".into()),
        personal_default_calendar_id: Some("src-personal-icloud".into()),
        work_quiet_hours: QuietHoursConfig {
            enabled: true,
            active_start_hour: 9,
            active_end_hour: 17,
        },
        personal_quiet_hours: QuietHoursConfig {
            enabled: false,
            active_start_hour: 8,
            active_end_hour: 22,
        },
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Acme Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-work-caldav".into(),
            account_id: AccountId("work-caldav".into()),
            kind: CalendarSourceKind::CalDav,
            context: ContextKind::Work,
            name: "Work Calendar".into(),
            color_hex: "#F5C542".into(),
            enabled: true,
            writable: true,
            url: "https://cloud.example.lan/remote.php/dav/calendars/joe/work/".into(),
            username: Some("joe".into()),
        }],
        address_book_sources: Vec::new(),
        mail_sources: Vec::new(),
        sip_endpoints: Vec::new(),
        matrix_accounts: Vec::new(),
        slack_accounts: Vec::new(),
        talk_accounts: Vec::new(),
        plugin_accounts: Vec::new(),
        babelfish: BabelfishConfig::default(),
        transcription: xbabel_store::TranscriptionConfig::default(),
        interface_language: None,
        hub_text_size: xbabel_core::HubTextSize::Standard,
        hub_call_devices: xbabel_core::HubCallDevices::default(),
        noise_suppression: xbabel_core::NoiseSuppression::Auto,
        music_mode: false,
        mirror_self_view: true,
        jitsi_always_meeting_stage: false,
        notification_sound: true,
        start_at_login: false,
        launch_section: xbabel_core::HubLaunchSection::Today,
        sync_interval_minutes: 15,
        time_zone: String::new(),
        call_cockpit: xbabel_core::CallCockpitLayout::default(),
        speed_dials: Vec::new(),
        quick_links: Vec::new(),
        news_feeds: Vec::new(),
    };

    save_config(&config_path, &custom).expect("save config");
    let raw_toml = std::fs::read_to_string(&config_path).expect("read saved config.toml");
    assert!(!raw_toml.contains("password"));
    assert!(!raw_toml.contains("secret"));
    assert!(!raw_toml.contains("token"));

    let reloaded = load_config(&config_path).expect("reload config");
    assert_eq!(reloaded, custom);
}

#[test]
fn in_memory_secret_store_sets_gets_and_deletes() {
    let mut secrets = InMemorySecretStore::default();
    assert_eq!(
        secrets.get_secret("caldav:work").expect("get missing"),
        None
    );

    secrets
        .set_secret("caldav:work", "app-specific-pass")
        .expect("set secret");
    assert_eq!(
        secrets.get_secret("caldav:work").expect("get saved"),
        Some("app-specific-pass".into())
    );

    secrets.delete_secret("caldav:work").expect("delete secret");
    assert_eq!(
        secrets.get_secret("caldav:work").expect("get deleted"),
        None
    );
}

#[test]
fn legacy_config_without_call_cockpit_uses_variant_b_defaults() {
    let raw = r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#;
    let cfg: HubConfig = toml::from_str(raw).expect("parse legacy config");
    assert_eq!(
        cfg.call_cockpit.placement(CompanionWidget::Chat),
        WidgetPlacement {
            slot: CockpitSlot::Bottom,
            open: true,
        }
    );
    assert_eq!(
        cfg.call_cockpit.placement(CompanionWidget::Mails),
        WidgetPlacement {
            slot: CockpitSlot::RightTop,
            open: true,
        }
    );
    assert_eq!(
        cfg.call_cockpit.placement(CompanionWidget::Kalender),
        WidgetPlacement {
            slot: CockpitSlot::RightBottom,
            open: true,
        }
    );
}

#[test]
fn hub_config_round_trips_quick_links_and_defaults_when_missing() {
    let legacy_raw = r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#;
    let legacy: HubConfig = toml::from_str(legacy_raw).expect("parse legacy config");
    assert!(legacy.quick_links.is_empty());

    let dir = tempfile::tempdir().expect("create tempdir");
    let config_path = dir.path().join("xbabel/config.toml");
    let config = HubConfig {
        quick_links: vec![
            QuickLinkConfig {
                id: "ql-1".into(),
                label: "Forgejo".into(),
                url: "https://git.example.lan".into(),
                context: Some(ContextKind::Work),
            },
            QuickLinkConfig {
                id: "ql-2".into(),
                label: "Docs".into(),
                url: "https://docs.rs".into(),
                context: None,
            },
        ],
        ..HubConfig::default()
    };

    save_config(&config_path, &config).expect("save config");
    let reloaded = load_config(&config_path).expect("reload config");
    assert_eq!(reloaded.quick_links, config.quick_links);
}

#[test]
fn hub_config_round_trips_news_feeds_and_defaults_when_missing() {
    let legacy_raw = r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#;
    let legacy: HubConfig = toml::from_str(legacy_raw).expect("parse legacy config");
    assert!(legacy.news_feeds.is_empty());

    let dir = tempfile::tempdir().expect("create tempdir");
    let config_path = dir.path().join("xbabel/config.toml");
    let config = HubConfig {
        news_feeds: vec![
            xbabel_store::NewsFeedConfig {
                id: "nf-1".into(),
                url: "https://blog.rust-lang.org/feed.xml".into(),
                title: Some("Rust Blog".into()),
                category: Some("Tech".into()),
                context: ContextKind::Work,
                enabled: true,
            },
            xbabel_store::NewsFeedConfig {
                id: "nf-2".into(),
                url: "https://www.srf.ch/news/bnf/rss/1646".into(),
                title: None,
                category: None,
                context: ContextKind::Personal,
                enabled: false,
            },
        ],
        ..HubConfig::default()
    };

    save_config(&config_path, &config).expect("save config");
    let reloaded = load_config(&config_path).expect("reload config");
    assert_eq!(reloaded.news_feeds, config.news_feeds);

    // HubBackup serializes HubConfig as JSON; verify NewsFeedConfig survives JSON round-trip
    // while no SQLite news_items field exists in HubConfig.
    let backup_json = serde_json::to_string(&config).expect("serialize HubConfig for HubBackup");
    assert!(backup_json.contains("\"news_feeds\""));
    assert!(!backup_json.contains("\"news_items\""));
    let restored: HubConfig =
        serde_json::from_str(&backup_json).expect("deserialize HubConfig from HubBackup");
    assert_eq!(restored.news_feeds, config.news_feeds);
}

#[test]
fn news_feed_url_normalizes_https_and_rejects_invalid_schemes() {
    assert_eq!(
        xbabel_store::normalize_news_feed_url("  blog.rust-lang.org/feed.xml  ")
            .expect("bare host"),
        "https://blog.rust-lang.org/feed.xml"
    );
    assert_eq!(
        xbabel_store::normalize_news_feed_url("HTTP://example.com/rss").expect("http scheme"),
        "http://example.com/rss"
    );
    assert_eq!(
        xbabel_store::normalize_news_feed_url("https://localhost:8080/feed.xml")
            .expect("https with port"),
        "https://localhost:8080/feed.xml"
    );
    assert_eq!(
        xbabel_store::normalize_news_feed_url("localhost:8080/feed.xml")
            .expect("bare host with port"),
        "https://localhost:8080/feed.xml"
    );

    assert!(xbabel_store::normalize_news_feed_url("").is_err());
    assert!(xbabel_store::normalize_news_feed_url("   ").is_err());
    assert!(xbabel_store::normalize_news_feed_url("ftp://example.com/rss").is_err());
    assert!(xbabel_store::normalize_news_feed_url("javascript:alert(1)").is_err());
    assert!(xbabel_store::normalize_news_feed_url("file:///etc/passwd").is_err());
    assert!(xbabel_store::normalize_news_feed_url("https://bad host/rss").is_err());
    assert!(xbabel_store::normalize_news_feed_url("https://").is_err());
}

fn teams_calendar(account: &str, context: ContextKind) -> CalendarSourceConfig {
    CalendarSourceConfig {
        id: "src-teams-14".into(),
        account_id: AccountId(account.into()),
        kind: CalendarSourceKind::OutlookTeams,
        context,
        name: format!("{account} Kalender"),
        color_hex: "#60A5FA".into(),
        enabled: true,
        writable: true,
        url: "https://graph.microsoft.com/v1.0/me/calendars/primary".into(),
        username: None,
    }
}

/// The owner's config of 2026-12-11: both Teams **Account**s carried `src-teams-14`.
#[test]
fn a_config_whose_calendar_sources_share_an_id_loads_with_the_second_one_renamed() {
    let dir = tempfile::tempdir().expect("create tempdir");
    let path = dir.path().join("config.toml");
    let saved = HubConfig {
        calendar_sources: vec![
            teams_calendar("teams:personal:4", ContextKind::Personal),
            teams_calendar("teams:org:4", ContextKind::Work),
        ],
        ..HubConfig::default()
    };
    save_config(&path, &saved).expect("save config");

    let cfg = load_config(&path).expect("load config");

    let ids: Vec<(&str, &str)> = cfg
        .calendar_sources
        .iter()
        .map(|source| (source.account_id.0.as_str(), source.id.as_str()))
        .collect();
    assert_eq!(ids[0], ("teams:personal:4", "src-teams-14"));
    assert_eq!(ids[1].0, "teams:org:4");
    assert_ne!(ids[1].1, "src-teams-14");
}
