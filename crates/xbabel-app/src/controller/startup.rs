use super::*;

impl HubController {
    /// Whether the operating system opens the Hub at login.
    /// A fresh Hub reports off.
    pub fn hub_start_at_login(&self) -> bool {
        self.config.start_at_login
    }

    /// Login opens the Hub only when start-at-login is on.
    /// Off leaves the Hub closed. A normal launch still uses boot.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn launch_at_login(
        config: HubConfig,
        store: Box<dyn HubStore>,
    ) -> Result<Option<Self>, StoreError> {
        if !config.start_at_login {
            return Ok(None);
        }
        Self::boot(config, store).map(Some)
    }

    /// Where the desktop autostart entry goes and what it runs. `use_desktop_autostart` sets it; without it
    /// (tests) start at login only stores the flag.
    pub(crate) fn set_autostart_target(
        &mut self,
        dir: std::path::PathBuf,
        exec: std::path::PathBuf,
    ) {
        self.autostart_target = Some((dir, exec));
    }

    /// Point start at login at this desktop's autostart folder and this executable.
    pub fn use_desktop_autostart(&mut self) {
        let dir = xbabel_core::autostart::autostart_dir(
            std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
            std::env::var("HOME").ok().as_deref(),
        );
        if let (Some(dir), Ok(exec)) = (dir, std::env::current_exe()) {
            self.set_autostart_target(dir, exec);
        }
    }

    /// Stores whether login opens the Hub.
    /// The value that is already saved writes nothing.
    pub fn set_hub_start_at_login(&mut self, enabled: bool) -> Result<(), StoreError> {
        if self.config.start_at_login == enabled {
            return Ok(());
        }
        if let Some((dir, exec)) = &self.autostart_target {
            let written = if enabled {
                xbabel_core::autostart::write_autostart_entry(dir, exec)
            } else {
                xbabel_core::autostart::remove_autostart_entry(dir)
            };
            written.map_err(|err| StoreError::new(format!("autostart: {err}")))?;
        }
        self.config.start_at_login = enabled;
        self.persist_config()
    }

    /// The stored launch-section value. A fresh Hub start opens Today and leaves this value stored.
    pub fn hub_launch_section(&self) -> HubSection {
        match self.config.launch_section {
            xbabel_core::HubLaunchSection::Today => HubSection::Today,
            xbabel_core::HubLaunchSection::Calendar => HubSection::Calendar,
            xbabel_core::HubLaunchSection::Chats => HubSection::Chats,
            xbabel_core::HubLaunchSection::Groups => HubSection::Groups,
            xbabel_core::HubLaunchSection::Channels => HubSection::Channels,
            xbabel_core::HubLaunchSection::Personen => HubSection::Personen,
            xbabel_core::HubLaunchSection::Calls => HubSection::Calls,
            xbabel_core::HubLaunchSection::Drafts => HubSection::Drafts,
            xbabel_core::HubLaunchSection::Settings => HubSection::Settings,
        }
    }

    /// Stores the rail section the next launch opens.
    /// The value that is already saved writes nothing.
    pub fn set_hub_launch_section(&mut self, section: HubSection) -> Result<(), StoreError> {
        let stored = match section {
            HubSection::Today => xbabel_core::HubLaunchSection::Today,
            HubSection::Calendar => xbabel_core::HubLaunchSection::Calendar,
            HubSection::Chats => xbabel_core::HubLaunchSection::Chats,
            HubSection::Groups => xbabel_core::HubLaunchSection::Groups,
            HubSection::Channels => xbabel_core::HubLaunchSection::Channels,
            HubSection::Personen => xbabel_core::HubLaunchSection::Personen,
            HubSection::Calls => xbabel_core::HubLaunchSection::Calls,
            HubSection::Drafts => xbabel_core::HubLaunchSection::Drafts,
            HubSection::Settings => xbabel_core::HubLaunchSection::Settings,
        };
        if self.config.launch_section == stored {
            return Ok(());
        }
        self.config.launch_section = stored;
        self.persist_config()
    }

    /// Settings launch choices in rail order.
    /// Each label is that icon's hover name in the active **InterfaceLanguage**.
    pub fn hub_launch_section_choices(&self) -> Vec<(HubSection, String)> {
        self.area_rail()
            .into_iter()
            .map(|entry| (entry.section, entry.hover_name))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::settings_areas::SettingsSearchHit;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn fresh_hub_reports_start_at_login_off() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(!hub.hub_start_at_login());
    }

    #[test]
    fn missing_stored_start_at_login_reports_off() {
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
        .expect("write config without start-at-login");
        let config = xbabel_store::load_config(&path).expect("missing switch still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!(!hub.hub_start_at_login());
    }

    #[test]
    fn turning_start_at_login_on_stores_on() {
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
        hub.set_hub_start_at_login(true)
            .expect("store start-at-login on");
        assert!(hub.hub_start_at_login());
        let reloaded = xbabel_store::load_config(&path).expect("reload stored switch");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert!(hub.hub_start_at_login());
    }

    #[test]
    fn turning_start_at_login_off_stores_off() {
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
        hub.set_hub_start_at_login(true).expect("store on");
        hub.set_hub_start_at_login(false)
            .expect("store start-at-login off");
        assert!(!hub.hub_start_at_login());
        let reloaded = xbabel_store::load_config(&path).expect("reload stored switch");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert!(!hub.hub_start_at_login());
    }

    #[test]
    fn choosing_the_saved_start_at_login_writes_nothing() {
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
        hub.set_hub_start_at_login(true).expect("store on");
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_start_at_login(true)
            .expect("choose the saved start-at-login");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
    }

    #[test]
    fn fresh_hub_reports_the_launch_section_today() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.hub_launch_section(), HubSection::Today);
    }

    #[test]
    fn german_launch_choices_are_the_rail_hover_names() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.hub_launch_section_choices(),
            vec![
                (HubSection::Today, "Heute".to_string()),
                (HubSection::Calendar, "Kalender".to_string()),
                (HubSection::Chats, "Chats".to_string()),
                (HubSection::Groups, "Gruppen".to_string()),
                (HubSection::Channels, "Kanäle".to_string()),
                (HubSection::Personen, "Personen".to_string()),
                (HubSection::Calls, "Calls".to_string()),
                (HubSection::Drafts, "Entwürfe".to_string()),
                (HubSection::Settings, "Einstellungen".to_string()),
            ]
        );
    }

    #[test]
    fn english_launch_choices_are_the_rail_hover_names() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.hub_launch_section_choices(),
            vec![
                (HubSection::Today, "Today".to_string()),
                (HubSection::Calendar, "Calendar".to_string()),
                (HubSection::Chats, "Chats".to_string()),
                (HubSection::Groups, "Groups".to_string()),
                (HubSection::Channels, "Channels".to_string()),
                (HubSection::Personen, "People".to_string()),
                (HubSection::Calls, "Calls".to_string()),
                (HubSection::Drafts, "Drafts".to_string()),
                (HubSection::Settings, "Settings".to_string()),
            ]
        );
    }

    #[test]
    fn setting_the_launch_section_to_groups_stores_groups() {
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
        hub.set_hub_launch_section(HubSection::Groups)
            .expect("store Groups");
        assert_eq!(hub.hub_launch_section(), HubSection::Groups);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Groups);
    }

    #[test]
    fn the_next_launch_opens_today_when_groups_is_stored() {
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
        hub.set_hub_launch_section(HubSection::Groups)
            .expect("store Groups");
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.section(), HubSection::Today);
        assert_eq!(hub.hub_launch_section(), HubSection::Groups);
    }

    #[test]
    fn navigating_to_channels_records_the_launch_section() {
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
        hub.set_section(HubSection::Channels);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Channels);
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn navigating_to_groups_records_the_launch_section() {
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
        hub.set_section(HubSection::Groups);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Groups);
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn navigating_to_personen_records_the_launch_section() {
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
        hub.set_section(HubSection::Personen);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Personen);
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn setting_the_launch_section_to_channels_stores_channels() {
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
        hub.set_hub_launch_section(HubSection::Channels)
            .expect("store Channels");
        assert_eq!(hub.hub_launch_section(), HubSection::Channels);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Channels);
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn setting_the_launch_section_to_chats_stores_chats() {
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
        hub.set_hub_launch_section(HubSection::Chats)
            .expect("store Chats");
        assert_eq!(hub.hub_launch_section(), HubSection::Chats);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Chats);
    }

    #[test]
    fn unknown_stored_launch_section_reports_today() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
launch_section = "kitchen"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config with an unknown launch section");
        let config = xbabel_store::load_config(&path).expect("unknown section still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_launch_section(), HubSection::Today);
    }

    #[test]
    fn stored_personen_launch_value_stays_stored_and_opens_today() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
launch_section = "personen"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config with a personen launch section");
        let config = xbabel_store::load_config(&path).expect("personen section still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_launch_section(), HubSection::Personen);
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn missing_stored_launch_section_reports_today() {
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
        .expect("write config without a launch section");
        let config = xbabel_store::load_config(&path).expect("missing section still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_launch_section(), HubSection::Today);
    }

    #[test]
    fn setting_the_launch_section_to_calendar_stores_calendar() {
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
        hub.set_hub_launch_section(HubSection::Calendar)
            .expect("store Calendar");
        assert_eq!(hub.hub_launch_section(), HubSection::Calendar);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Calendar);
    }

    #[test]
    fn setting_the_launch_section_to_calls_stores_calls() {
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
        hub.set_hub_launch_section(HubSection::Calls)
            .expect("store Calls");
        assert_eq!(hub.hub_launch_section(), HubSection::Calls);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Calls);
    }

    #[test]
    fn setting_the_launch_section_to_drafts_stores_drafts() {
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
        hub.set_hub_launch_section(HubSection::Drafts)
            .expect("store Drafts");
        assert_eq!(hub.hub_launch_section(), HubSection::Drafts);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Drafts);
    }

    #[test]
    fn setting_the_launch_section_to_settings_stores_settings() {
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
        hub.set_hub_launch_section(HubSection::Settings)
            .expect("store Settings");
        assert_eq!(hub.hub_launch_section(), HubSection::Settings);
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Settings);
    }

    #[test]
    fn setting_the_launch_section_leaves_the_six_rail_sections() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let before: Vec<HubSection> = hub.area_rail().iter().map(|entry| entry.section).collect();
        hub.set_hub_launch_section(HubSection::Calls)
            .expect("store Calls");
        let after: Vec<HubSection> = hub.area_rail().iter().map(|entry| entry.section).collect();
        assert_eq!(
            after,
            vec![
                HubSection::Today,
                HubSection::Calendar,
                HubSection::Chats,
                HubSection::Groups,
                HubSection::Channels,
                HubSection::Personen,
                HubSection::Calls,
                HubSection::Drafts,
                HubSection::Settings,
            ]
        );
        assert_eq!(after, before);
    }

    #[test]
    fn choosing_the_saved_launch_section_writes_nothing() {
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
        hub.set_hub_launch_section(HubSection::Chats)
            .expect("store Chats");
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_launch_section(HubSection::Chats)
            .expect("choose the saved launch section");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
    }

    #[test]
    fn the_next_launch_opens_today_when_drafts_is_stored() {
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
        hub.set_hub_launch_section(HubSection::Drafts)
            .expect("store Drafts");
        let reloaded = xbabel_store::load_config(&path).expect("reload launch section");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert_eq!(hub.hub_launch_section(), HubSection::Drafts);
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn start_at_login_off_does_not_launch_the_hub_at_login() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let launched =
            HubController::launch_at_login(HubConfig::default(), Box::new(store)).expect("login");
        assert!(launched.is_none());
    }

    #[test]
    fn a_hub_backup_restores_start_at_login_and_the_launch_section() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_start_at_login(true)
            .expect("backup start-at-login on");
        hub.set_hub_launch_section(HubSection::Calendar)
            .expect("backup Calendar");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_hub_start_at_login(false)
            .expect("live start-at-login off");
        hub.set_hub_launch_section(HubSection::Chats)
            .expect("live Chats");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert!(hub.hub_start_at_login());
        assert_eq!(hub.hub_launch_section(), HubSection::Calendar);
    }

    #[test]
    fn german_startup_page_is_titled_start() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let page = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Startup)
            .expect("Start");
        assert_eq!(page.name, "Start");
    }

    #[test]
    fn english_startup_page_is_titled_startup() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let page = hub
            .settings_areas()
            .into_iter()
            .find(|area| area.area == SettingsArea::Startup)
            .expect("Startup");
        assert_eq!(page.name, "Startup");
    }

    #[test]
    fn german_search_for_start_opens_the_page_and_marks_the_field() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Start");
        let hits = hub.settings_search_hits();
        assert_eq!(
            hits,
            vec![
                SettingsSearchHit {
                    area: SettingsArea::Startup,
                    field: Some(SettingsField::LaunchSection),
                    label: "Start".into(),
                },
                SettingsSearchHit {
                    area: SettingsArea::Transcription,
                    field: Some(SettingsField::TranscriptionStartMode),
                    label: "Startmodus".into(),
                },
            ]
        );
        let hit = &hits[0];
        hub.choose_settings_search_hit(hit.area, hit.field);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Startup);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::LaunchSection)
        );
    }

    #[test]
    fn english_search_for_startup_opens_the_page_and_marks_the_field() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Startup");
        let hits = hub.settings_search_hits();
        assert_eq!(
            hits,
            vec![SettingsSearchHit {
                area: SettingsArea::Startup,
                field: Some(SettingsField::LaunchSection),
                label: "Startup".into(),
            }]
        );
        let hit = &hits[0];
        hub.choose_settings_search_hit(hit.area, hit.field);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Startup);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::LaunchSection)
        );
    }
}
