//! An imported **HubBackup** brings no running code and no foreign keys (audit B5).

use super::*;

fn plugin(command: &str, args: &[&str], enabled: bool) -> xbabel_core::PluginAccountConfig {
    xbabel_core::PluginAccountConfig {
        id: "src-plugin-1".into(),
        account_id: AccountId("plugin-1".into()),
        context: ContextKind::Work,
        name: "Chat".into(),
        enabled,
        command: command.into(),
        args: args.iter().map(|arg| arg.to_string()).collect(),
    }
}

fn sealed(payload: &serde_json::Value) -> Vec<u8> {
    super::super::seal_payload(
        "correct horse",
        &serde_json::to_vec(payload).expect("payload"),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
    )
    .expect("seal")
}

fn import(hub: &mut HubController, dir: &std::path::Path, bytes: &[u8]) {
    let file = dir.join("given.xbhb");
    std::fs::write(&file, bytes).expect("file");
    hub.begin_hub_backup_import_from_file(&file, "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
}

fn backup_with(config: HubConfig, secrets: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "config": serde_json::to_value(&config).expect("config"),
        "secrets": secrets,
        "profiles": [],
    })
}

#[test]
fn an_imported_plugin_account_arrives_switched_off() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let mut config = HubConfig::default();
    config
        .plugin_accounts
        .push(plugin("/nonexistent/xbabel-given-plugin", &[], true));
    import(
        &mut hub,
        dir.path(),
        &sealed(&backup_with(config, serde_json::json!([]))),
    );
    let imported = &hub.config().plugin_accounts;
    assert_eq!(imported.len(), 1);
    assert!(
        !imported[0].enabled,
        "a given plugin must not start on import"
    );
}

#[test]
fn a_plugin_account_already_running_here_stays_on_after_import() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut local = HubConfig::default();
    local.plugin_accounts.push(plugin("/bin/cat", &[], true));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        local.clone(),
        Some(dir.path().join("config.toml")),
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    let mut given = HubConfig::default();
    given.plugin_accounts.push(plugin("/bin/cat", &[], true));
    given
        .plugin_accounts
        .push(xbabel_core::PluginAccountConfig {
            id: "src-plugin-2".into(),
            account_id: AccountId("plugin-2".into()),
            ..plugin("/bin/cat", &["--from-the-file"], true)
        });
    import(
        &mut hub,
        dir.path(),
        &sealed(&backup_with(given, serde_json::json!([]))),
    );
    let enabled: Vec<(String, bool)> = hub
        .config()
        .plugin_accounts
        .iter()
        .map(|account| (account.id.clone(), account.enabled))
        .collect();
    assert_eq!(
        enabled,
        vec![
            ("src-plugin-1".to_string(), true),
            ("src-plugin-2".to_string(), false)
        ]
    );
}

#[test]
fn an_import_writes_only_the_secrets_of_its_accounts() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let mut source = boot_hub(&dir.path().join("source"));
    let spec = source
        .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    let config = source.config().clone();
    let own = xbabel_core::outlook_graph_secret_key(&spec.account_id);
    let secrets = serde_json::json!([
        {"key": own, "value": "own-secret"},
        {"key": "google:oauth:someone-else", "value": "foreign-secret"},
    ]);
    import(&mut hub, dir.path(), &sealed(&backup_with(config, secrets)));
    assert_eq!(
        hub.secrets().get_secret(&own).expect("read").as_deref(),
        Some("own-secret")
    );
    assert_eq!(
        hub.secrets()
            .get_secret("google:oauth:someone-else")
            .expect("read"),
        None,
        "a key of no imported Account must not reach the keyring"
    );
}

/// A **HubBackup** as the **Hub** sealed it before audit B5: `XBHB1`, Argon2id 19 MiB / t=2.
fn sealed_the_old_way(passphrase: &str, payload: &[u8]) -> Vec<u8> {
    use aes_gcm::aead::Aead;
    use aes_gcm::{Aes256Gcm, KeyInit};
    use argon2::{Algorithm, Argon2, Params, Version};

    let salt = [7u8; 16];
    let nonce = [9u8; 12];
    let argon = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(19 * 1024, 2, 1, Some(32)).expect("params"),
    );
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), &salt, &mut key)
        .expect("argon");
    let ciphertext = Aes256Gcm::new_from_slice(&key)
        .expect("key")
        .encrypt(aes_gcm::Nonce::from_slice(&nonce), payload)
        .expect("seal");
    [b"XBHB1".as_slice(), &salt, &nonce, &ciphertext].concat()
}

#[test]
fn a_new_hub_backup_is_sealed_as_xbhb2() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("copy.bin");
    hub.save_hub_backup_aside("Reise", &aside).expect("aside");
    assert_eq!(&std::fs::read(&aside).expect("bytes")[..5], b"XBHB2");
}

#[test]
fn a_hub_backup_sealed_as_xbhb1_still_opens() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let config = HubConfig {
        default_jitsi_base_url: "https://meet.example.test/old-file".into(),
        ..HubConfig::default()
    };
    let payload = serde_json::to_vec(&backup_with(config, serde_json::json!([]))).expect("json");
    import(
        &mut hub,
        dir.path(),
        &sealed_the_old_way("correct horse", &payload),
    );
    assert_eq!(
        hub.config().default_jitsi_base_url,
        "https://meet.example.test/old-file"
    );
}

#[test]
fn a_passphrase_under_twelve_characters_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut english = boot_hub(dir.path());
    english.interface_language = InterfaceLanguage::English;
    let err = english
        .create_hub_backup("Reise", "kurz-ä-11ch", "kurz-ä-11ch")
        .expect_err("short passphrase");
    assert_eq!(
        err.to_string(),
        "The passphrase needs at least 12 characters"
    );
    assert!(english.hub_backups().is_empty());
    english
        .create_hub_backup("Reise", "zwölf-zeiche", "zwölf-zeiche")
        .expect("twelve characters are enough");
}
