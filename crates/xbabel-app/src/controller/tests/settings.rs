use super::*;

#[test]
fn set_babelfish_enabled_persists_opt_in_toggle() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    assert!(!hub.babelfish_enabled());
    hub.set_babelfish_enabled(true).expect("enable");
    assert!(hub.babelfish_enabled());
    let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
    assert!(reloaded.babelfish.enabled);
    hub.set_babelfish_enabled(false).expect("disable");
    assert!(!hub.babelfish_enabled());
}

#[test]
fn set_babelfish_ollama_base_url_persists() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_babelfish_ollama_base_url("https://ollama.example.org:11434/")
        .expect("set url");
    assert_eq!(
        hub.config().babelfish.ollama_base_url,
        "https://ollama.example.org:11434"
    );
    let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
    assert_eq!(
        reloaded.babelfish.ollama_base_url,
        "https://ollama.example.org:11434"
    );
}

#[test]
fn set_babelfish_model_persists() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_babelfish_model("qwen2.5").expect("set model");
    assert_eq!(hub.config().babelfish.model, "qwen2.5");
    let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.babelfish.model, "qwen2.5");
}

#[test]
fn set_babelfish_translate_default_persists() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_babelfish_translate_default("fr-CH")
        .expect("set lang");
    assert_eq!(hub.config().babelfish.translate_default, "fr-CH");
    let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.babelfish.translate_default, "fr-CH");
}

#[test]
fn storage_line_belongs_to_the_backup_page_only() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let config = std::path::Path::new("/home/u/.config/xbabel/config.toml");
    let sqlite = std::path::Path::new("/home/u/.local/share/xbabel/hub.sqlite");
    hub.select_settings_area(SettingsArea::HubBackup);
    assert_eq!(
        hub.settings_storage_line(config, sqlite).as_deref(),
        Some(
            "Config: /home/u/.config/xbabel/config.toml | SQLite: /home/u/.local/share/xbabel/hub.sqlite | Secrets: OS-Keyring"
        )
    );
    for area in [
        SettingsArea::Accounts,
        SettingsArea::Devices,
        SettingsArea::Notifications,
        SettingsArea::Startup,
        SettingsArea::Sync,
        SettingsArea::NewsFeeds,
        SettingsArea::Hub,
        SettingsArea::Babelfish,
        SettingsArea::Transcription,
    ] {
        hub.select_settings_area(area);
        assert_eq!(hub.settings_storage_line(config, sqlite), None, "{area:?}");
    }
}

#[test]
fn babelfish_target_choice_lists_the_interface_languages() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.babelfish_translate_target_choices(),
        vec![
            (InterfaceLanguage::German, "German".to_string()),
            (InterfaceLanguage::English, "English".to_string()),
        ]
    );
}

#[test]
fn babelfish_target_reads_an_existing_stored_language_tag() {
    let mut config = HubConfig::default();
    config.babelfish.translate_default = "en-GB".into();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    assert_eq!(
        hub.babelfish_translate_target(),
        Some(InterfaceLanguage::English)
    );

    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(
        hub.babelfish_translate_target(),
        Some(InterfaceLanguage::German)
    );
}

#[test]
fn babelfish_target_choice_keeps_the_stored_language_tag_format() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_babelfish_translate_target(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(
        xbabel_store::load_config(&cfg_path)
            .expect("reload")
            .babelfish
            .translate_default,
        "en"
    );
    hub.set_babelfish_translate_target(InterfaceLanguage::German)
        .expect("german");
    assert_eq!(
        xbabel_store::load_config(&cfg_path)
            .expect("reload")
            .babelfish
            .translate_default,
        "de-CH"
    );
}

#[test]
fn english_card_of_every_calendar_is_headed_all_calendars() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.settings_field_label(SettingsField::AccountRemove),
        "All calendars"
    );
}

#[test]
fn the_ollama_url_takes_plain_http_only_on_this_machine() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let before = hub.config().babelfish.ollama_base_url.clone();
    let err = hub
        .set_babelfish_ollama_base_url("http://ollama.lan:11434")
        .expect_err("plain http to another machine");
    assert_eq!(
        err.to_string(),
        "The local LLM takes plain http only on this computer; use https for another host"
    );
    assert_eq!(hub.config().babelfish.ollama_base_url, before);
    hub.set_babelfish_ollama_base_url("http://127.0.0.1:11434")
        .expect("loopback");
    hub.set_babelfish_ollama_base_url("https://llm.example.org")
        .expect("https");
}
