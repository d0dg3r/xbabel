//! **Settings** area «Transkription»: the on/off switch, the model choice and a model file
//! the user already has on disk. The model status comes from the file, never from a flag.

use super::*;

impl HubController {
    /// The «Transkription» switch. A fresh **Hub** reports off.
    pub fn transcription_enabled(&self) -> bool {
        self.config.transcription.enabled
    }

    /// Stores the «Transkription» switch at once. The saved value writes nothing.
    pub fn set_transcription_enabled(&mut self, enabled: bool) -> Result<(), StoreError> {
        if self.config.transcription.enabled == enabled {
            return Ok(());
        }
        self.config.transcription.enabled = enabled;
        self.persist_config()
    }

    /// The «Transkription» row in the **Settings** navigation.
    pub(super) fn transcript_settings_area_entry(&self) -> SettingsAreaEntry {
        let (name, subtitle) = match self.interface_language {
            InterfaceLanguage::German => ("Transkription", "Lokales Whisper, Modell"),
            InterfaceLanguage::English => ("Transcription", "Local Whisper, model"),
        };
        SettingsAreaEntry {
            area: SettingsArea::Transcription,
            name: name.into(),
            subtitle: subtitle.into(),
            count_badge: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn fresh_hub(language: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language(language);
        hub
    }

    #[test]
    fn settings_list_the_transkription_area_after_babelfish() {
        let hub = fresh_hub("de");
        let names: Vec<String> = hub
            .settings_areas()
            .into_iter()
            .map(|area| area.name)
            .collect();
        let babelfish = names.iter().position(|name| name == "Babelfish");
        let transcript = names.iter().position(|name| name == "Transkription");
        assert_eq!(transcript, babelfish.map(|index| index + 1));
    }

    #[test]
    fn a_fresh_hub_has_transcription_off() {
        let hub = fresh_hub("de");
        assert!(!hub.transcription_enabled());
    }

    fn hub_with_config_at(path: &std::path::Path, config: HubConfig) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot_with_secrets(
            config,
            Some(path.to_path_buf()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot")
    }

    #[test]
    fn transcription_turned_on_stays_on_after_a_restart() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let mut hub = hub_with_config_at(&path, HubConfig::default());
        hub.set_transcription_enabled(true).expect("turn on");
        let reloaded = xbabel_store::load_config(&path).expect("reload");
        let hub = hub_with_config_at(&path, reloaded);
        assert!(hub.transcription_enabled());
    }
}
