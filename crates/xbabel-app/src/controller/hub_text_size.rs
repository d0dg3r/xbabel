use super::*;

pub use xbabel_core::HubTextSize;

/// Visible option copy for the **HubTextSize** control.
/// The field label comes from `settings_field_label(SettingsField::HubTextSize)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubTextSizeControl {
    pub standard_option: String,
    pub larger_option: String,
}

/// Title, body, and meta sizes in px for the active **HubTextSize**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HubTextScale {
    pub title_px: u16,
    pub body_px: u16,
    pub meta_px: u16,
}

impl HubController {
    /// Active **HubTextSize**. A fresh Hub is **Standard**.
    pub fn hub_text_size(&self) -> HubTextSize {
        self.hub_text_size
    }

    /// Title, body, and meta sizes in px for the active step.
    pub fn hub_text_scale(&self) -> HubTextScale {
        match self.hub_text_size {
            HubTextSize::Standard => HubTextScale {
                title_px: 20,
                body_px: 14,
                meta_px: 12,
            },
            HubTextSize::Larger => HubTextScale {
                title_px: 22,
                body_px: 16,
                meta_px: 14,
            },
        }
    }

    /// Saves **HubTextSize** and applies it immediately.
    pub fn set_hub_text_size(&mut self, size: HubTextSize) -> Result<(), StoreError> {
        if self.hub_text_size == size {
            return Ok(());
        }
        self.hub_text_size = size;
        self.config.hub_text_size = size;
        self.persist_config()
    }

    /// Option copy for the **HubTextSize** control in the active **InterfaceLanguage**.
    pub fn hub_text_size_control(&self) -> HubTextSizeControl {
        let (standard_option, larger_option) = match self.interface_language {
            InterfaceLanguage::German => ("Standard", "Grösser"),
            InterfaceLanguage::English => ("Standard", "Larger"),
        };
        HubTextSizeControl {
            standard_option: standard_option.into(),
            larger_option: larger_option.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::settings_areas::SettingsSearchHit;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn fresh_hub_reports_standard_at_20_14_and_12() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.hub_text_size(), HubTextSize::Standard);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (20, 14, 12));
    }

    #[test]
    fn setting_larger_stores_it_and_reports_22_16_and_14() {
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
            .expect("save larger");
        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (22, 16, 14));
        let saved = xbabel_store::load_config(&path).expect("reload");
        assert_eq!(saved.hub_text_size, HubTextSize::Larger);
    }

    #[test]
    fn setting_standard_again_restores_20_14_and_12() {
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
            .expect("save larger");
        hub.set_hub_text_size(HubTextSize::Standard)
            .expect("save standard");
        assert_eq!(hub.hub_text_size(), HubTextSize::Standard);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (20, 14, 12));
        let saved = xbabel_store::load_config(&path).expect("reload");
        assert_eq!(saved.hub_text_size, HubTextSize::Standard);
    }

    #[test]
    fn setting_the_active_step_leaves_the_stored_configuration_unchanged() {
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
            .expect("save larger");
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_text_size(HubTextSize::Larger)
            .expect("set the active step");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
    }

    #[test]
    fn missing_hub_text_size_loads_as_standard() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            "default_jitsi_base_url = \"https://meet.jit.si\"\n\n[work_quiet_hours]\nenabled = true\nactive_start_hour = 8\nactive_end_hour = 18\n",
        )
        .expect("write config without HubTextSize");
        let config = xbabel_store::load_config(&path).expect("old hub config still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_text_size(), HubTextSize::Standard);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (20, 14, 12));
    }

    #[test]
    fn unknown_hub_text_size_loads_as_standard() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            "default_jitsi_base_url = \"https://meet.jit.si\"\nhub_text_size = \"huge\"\n\n[work_quiet_hours]\nenabled = true\nactive_start_hour = 8\nactive_end_hour = 18\n",
        )
        .expect("write config with an unknown HubTextSize");
        let config = xbabel_store::load_config(&path).expect("unknown value still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.hub_text_size(), HubTextSize::Standard);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (20, 14, 12));
    }

    #[test]
    fn saved_larger_is_larger_on_the_next_boot() {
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
            .expect("save larger");
        let saved = xbabel_store::load_config(&path).expect("reload saved choice");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let again = HubController::boot(saved, Box::new(store)).expect("boot again");
        assert_eq!(again.hub_text_size(), HubTextSize::Larger);
        let scale = again.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (22, 16, 14));
    }

    #[test]
    fn german_hub_text_size_control_reads_schriftgroesse_standard_and_groesser() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.settings_field_label(SettingsField::HubTextSize),
            "Schriftgrösse"
        );
        let control = hub.hub_text_size_control();
        assert_eq!(control.standard_option, "Standard");
        assert_eq!(control.larger_option, "Grösser");
    }

    #[test]
    fn english_hub_text_size_control_reads_text_size_standard_and_larger() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.settings_field_label(SettingsField::HubTextSize),
            "Text size"
        );
        let control = hub.hub_text_size_control();
        assert_eq!(control.standard_option, "Standard");
        assert_eq!(control.larger_option, "Larger");
    }

    #[test]
    fn changing_interface_language_leaves_hub_text_size() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_hub_text_size(HubTextSize::Larger)
            .expect("save larger");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
        let scale = hub.hub_text_scale();
        assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (22, 16, 14));
    }

    #[test]
    fn changing_hub_text_size_leaves_interface_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        hub.set_hub_text_size(HubTextSize::Larger)
            .expect("save larger");
        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    #[test]
    fn german_search_for_schriftgroesse_opens_the_hub_field() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("Text size");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("Schriftgrösse");
        assert_eq!(
            hub.settings_search_hits(),
            vec![SettingsSearchHit {
                area: SettingsArea::Hub,
                field: Some(SettingsField::HubTextSize),
                label: "Schriftgrösse".into(),
            }]
        );
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::HubTextSize));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubTextSize)
        );
    }

    #[test]
    fn english_search_for_text_size_opens_the_hub_field() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("Schriftgrösse");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("Text size");
        assert_eq!(
            hub.settings_search_hits(),
            vec![SettingsSearchHit {
                area: SettingsArea::Hub,
                field: Some(SettingsField::HubTextSize),
                label: "Text size".into(),
            }]
        );
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::HubTextSize));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubTextSize)
        );
    }
}
