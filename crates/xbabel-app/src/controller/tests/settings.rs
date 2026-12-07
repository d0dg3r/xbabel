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
    hub.set_babelfish_ollama_base_url("http://ollama.lan:11434/")
        .expect("set url");
    assert_eq!(
        hub.config().babelfish.ollama_base_url,
        "http://ollama.lan:11434"
    );
    let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
    assert_eq!(
        reloaded.babelfish.ollama_base_url,
        "http://ollama.lan:11434"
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
