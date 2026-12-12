use super::*;

impl HubController {
    /// Minutes between calendar sync and mail sync. A fresh Hub reports 15.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hub_sync_interval_minutes(&self) -> u16 {
        match self.config.sync_interval_minutes {
            5 | 15 | 60 => self.config.sync_interval_minutes,
            _ => 15,
        }
    }

    /// Stores 5, 15, or 60 minutes immediately.
    /// The interval that is already saved writes nothing.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_hub_sync_interval_minutes(&mut self, minutes: u16) -> Result<(), StoreError> {
        let minutes = match minutes {
            5 | 15 | 60 => minutes,
            _ => return Ok(()),
        };
        if self.config.sync_interval_minutes == minutes {
            return Ok(());
        }
        self.config.sync_interval_minutes = minutes;
        self.persist_config()
    }

    /// Mail sync uses the same wait as calendar sync.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_mail_sync_due(&self, now_epoch_secs: i64) -> bool {
        let wait = i64::from(self.hub_sync_interval_minutes()) * 60;
        match self.last_mail_sync_epoch_secs {
            Some(last) => now_epoch_secs.saturating_sub(last) >= wait,
            None => true,
        }
    }

    /// A Teams Conversation refresh is not scheduled on the sync interval.
    /// `None` means that refresh does not wait on this clock.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn conversation_refresh_wait_secs(&self) -> Option<u64> {
        None
    }

    /// The sync clock runs when a calendar source or a mail source is enabled.
    pub fn sync_clock_has_calendar_or_mail(&self) -> bool {
        self.config
            .calendar_sources
            .iter()
            .any(|source| source.enabled)
            || self.config.mail_sources.iter().any(|source| source.enabled)
    }

    /// IANA name of the Hub clock. Empty means the operating system's zone.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hub_time_zone(&self) -> String {
        if known_iana_time_zone(&self.config.time_zone) {
            self.config.time_zone.clone()
        } else {
            operating_system_time_zone()
        }
    }

    /// The Hub clock as a zone; an unknown name falls back to UTC. Only the dev fixtures read
    /// it so far, hence the feature gate: the calendar views (`calendar.rs` `hub_zone`,
    /// `ui_calendar/mod.rs` `hub_zone`) still parse `hub_time_zone` themselves. The first
    /// release caller drops the gate.
    #[cfg(feature = "screenshot-fixtures")]
    pub fn hub_tz(&self) -> chrono_tz::Tz {
        self.hub_time_zone().parse().unwrap_or(chrono_tz::UTC)
    }

    /// Stores an IANA name immediately. An empty or unknown name uses the operating system zone.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_hub_time_zone(&mut self, name: &str) -> Result<(), StoreError> {
        let stored = if known_iana_time_zone(name) {
            name.to_string()
        } else {
            String::new()
        };
        if self.config.time_zone == stored {
            return Ok(());
        }
        self.config.time_zone = stored;
        self.persist_config()
    }
}

fn known_iana_time_zone(name: &str) -> bool {
    if name.is_empty()
        || name.contains("..")
        || name.contains('\\')
        || name.starts_with('/')
        || name.contains('\0')
    {
        return false;
    }
    std::path::Path::new("/usr/share/zoneinfo")
        .join(name)
        .is_file()
}

fn operating_system_time_zone() -> String {
    std::fs::read_link("/etc/localtime")
        .ok()
        .and_then(|target| {
            target
                .to_string_lossy()
                .rsplit("zoneinfo/")
                .next()
                .map(str::to_string)
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "UTC".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn fresh_hub_reports_a_15_minute_sync_interval() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.hub_sync_interval_minutes(), 15);
    }

    #[test]
    fn missing_stored_sync_interval_reports_15_minutes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config without a sync interval");
        let config = xbabel_store::load_config(&path).expect("missing interval still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_sync_interval_minutes(), 15);
    }

    #[test]
    fn unknown_stored_sync_interval_reports_15_minutes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
sync_interval_minutes = 7

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config with an unknown sync interval");
        let config = xbabel_store::load_config(&path).expect("unknown interval still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_sync_interval_minutes(), 15);
    }

    #[test]
    fn unknown_text_sync_interval_reports_15_minutes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
sync_interval_minutes = "weekly"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config with a text sync interval");
        let config = xbabel_store::load_config(&path).expect("unknown text still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_sync_interval_minutes(), 15);
    }

    #[test]
    fn setting_the_sync_interval_to_5_stores_5_minutes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_sync_interval_minutes(5)
            .expect("store 5 minutes");
        assert_eq!(hub.hub_sync_interval_minutes(), 5);
        let reloaded = xbabel_store::load_config(&path).expect("reload interval");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_sync_interval_minutes(), 5);
    }

    #[test]
    fn setting_the_sync_interval_to_60_stores_60_minutes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_sync_interval_minutes(60)
            .expect("store 60 minutes");
        assert_eq!(hub.hub_sync_interval_minutes(), 60);
        let reloaded = xbabel_store::load_config(&path).expect("reload interval");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_sync_interval_minutes(), 60);
    }

    #[test]
    fn choosing_the_saved_sync_interval_writes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_sync_interval_minutes(5)
            .expect("store 5 minutes");
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_sync_interval_minutes(5)
            .expect("choose the saved interval");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
    }

    #[test]
    fn the_sync_interval_is_the_wait_for_calendar_sync() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let synced_at = 1_700_000_000;
        hub.sync_now(synced_at).expect("calendar sync");
        assert!(!hub.is_sync_due(synced_at + 14 * 60));
        assert!(hub.is_sync_due(synced_at + 15 * 60));
    }

    #[test]
    fn a_60_minute_sync_interval_is_the_wait_for_calendar_sync() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_hub_sync_interval_minutes(60)
            .expect("store 60 minutes");
        let synced_at = 1_700_000_000;
        hub.sync_now(synced_at).expect("calendar sync");
        assert!(!hub.is_sync_due(synced_at + 15 * 60));
        assert!(hub.is_sync_due(synced_at + 60 * 60));
    }

    #[test]
    fn the_sync_interval_is_the_wait_for_mail_sync() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_hub_sync_interval_minutes(5)
            .expect("store 5 minutes");
        let synced_at = 1_700_000_000;
        hub.begin_hub_sync(synced_at).expect("sync starts");
        hub.apply_mail_sync(xbabel_mail::FetchedPersonMail::default(), synced_at);
        assert!(!hub.is_mail_sync_due(synced_at + 4 * 60));
        assert!(hub.is_mail_sync_due(synced_at + 5 * 60));
    }

    #[test]
    fn mail_without_a_calendar_still_counts_for_the_sync_clock() {
        use xbabel_core::{AccountId, MailSourceConfig, MailSourceKind};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mail_only = HubConfig {
            mail_sources: vec![MailSourceConfig {
                id: "src-imap-1".into(),
                account_id: AccountId("imap-1".into()),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Postfach".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("ada".into()),
                imap_port: Some(993),
                invitation_calendar_id: None,
                invitation_scan: None,
                smtp_host: None,
            }],
            ..HubConfig::default()
        };
        let hub = HubController::boot(mail_only, Box::new(store)).expect("boot");
        assert!(hub.sync_clock_has_calendar_or_mail());

        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(!hub.sync_clock_has_calendar_or_mail());
    }

    #[test]
    fn a_teams_conversation_refresh_does_not_take_the_sync_interval() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_hub_sync_interval_minutes(60)
            .expect("store 60 minutes");
        assert_ne!(hub.conversation_refresh_wait_secs(), Some(60 * 60));
    }

    #[test]
    fn changing_the_sync_interval_leaves_hub_text_size_unchanged() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_text_size(HubTextSize::Larger)
            .expect("store larger text");
        hub.set_hub_sync_interval_minutes(60)
            .expect("store 60 minutes");
        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
        let reloaded = xbabel_store::load_config(&path).expect("reload");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
        assert_eq!(hub.hub_sync_interval_minutes(), 60);
    }

    fn operating_system_time_zone() -> String {
        let target = std::fs::read_link("/etc/localtime").expect("operating system zone");
        let text = target.to_string_lossy();
        text.rsplit("zoneinfo/")
            .next()
            .expect("IANA name")
            .to_string()
    }

    #[test]
    fn an_empty_time_zone_resolves_to_the_operating_system_zone() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.hub_time_zone(), operating_system_time_zone());
    }

    #[test]
    fn an_unknown_time_zone_resolves_to_the_operating_system_zone() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
time_zone = "Not/AZone"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config with an unknown time zone");
        let config = xbabel_store::load_config(&path).expect("unknown zone still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_time_zone(), operating_system_time_zone());
    }

    #[test]
    fn a_stored_iana_time_zone_is_reported_back() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
time_zone = "Pacific/Auckland"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config with an IANA time zone");
        let config = xbabel_store::load_config(&path).expect("stored zone loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_time_zone(), "Pacific/Auckland");
    }

    #[test]
    fn a_hub_backup_restores_the_sync_interval_and_the_time_zone() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_sync_interval_minutes(60)
            .expect("backup 60 minutes");
        hub.set_hub_time_zone("Pacific/Auckland")
            .expect("backup time zone");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_hub_sync_interval_minutes(5)
            .expect("live 5 minutes");
        hub.set_hub_time_zone("Europe/Zurich")
            .expect("live time zone");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert_eq!(hub.hub_sync_interval_minutes(), 60);
        assert_eq!(hub.hub_time_zone(), "Pacific/Auckland");
    }

    #[test]
    fn german_sync_page_is_titled_sync() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let page = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Sync)
            .expect("Sync");
        assert_eq!(page.name, "Sync");
    }

    #[test]
    fn english_sync_page_is_titled_sync() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let page = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Sync)
            .expect("Sync");
        assert_eq!(page.name, "Sync");
    }

    #[test]
    fn search_for_sync_opens_the_page_and_marks_the_field() {
        use crate::controller::settings_areas::SettingsSearchHit;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Sync");
        let hits = hub.settings_search_hits();
        assert_eq!(
            hits,
            vec![SettingsSearchHit {
                area: SettingsArea::Sync,
                field: Some(SettingsField::SyncInterval),
                label: "Sync".into(),
            }]
        );
        let hit = &hits[0];
        hub.choose_settings_search_hit(hit.area, hit.field);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Sync);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::SyncInterval)
        );
    }
}
