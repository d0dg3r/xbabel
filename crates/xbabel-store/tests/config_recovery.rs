//! A configuration that lacks fields or does not parse still gives the **Hub** a configuration.

use xbabel_store::{
    ConfigRecovery, HubConfig, RecoveredFrom, config_backup_path, load_config,
    load_config_recovering, save_config,
};

#[test]
fn a_config_without_the_four_top_level_fields_loads_with_their_defaults() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "music_mode = true\n").expect("seed config");

    let config = load_config(&path).expect("load config");

    let defaults = HubConfig::default();
    assert!(config.music_mode);
    assert_eq!(
        config.default_jitsi_base_url,
        defaults.default_jitsi_base_url
    );
    assert_eq!(
        config.work_default_calendar_id,
        defaults.work_default_calendar_id
    );
    assert_eq!(
        config.personal_default_calendar_id,
        defaults.personal_default_calendar_id
    );
    assert_eq!(config.work_quiet_hours, defaults.work_quiet_hours);
}

#[test]
fn a_config_that_does_not_parse_is_moved_aside_and_the_bak_is_used() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    let good = HubConfig {
        default_jitsi_base_url: "https://from-bak.example".into(),
        ..HubConfig::default()
    };
    save_config(&path, &good).expect("first save");
    save_config(&path, &good).expect("second save makes the bak");
    std::fs::write(&path, "default_jitsi_base_url = \"cut off").expect("break config");

    let (config, recovery) = load_config_recovering(&path);

    assert_eq!(config.default_jitsi_base_url, "https://from-bak.example");
    let Some(ConfigRecovery {
        broken: Some(broken),
        from: RecoveredFrom::Backup(bak),
    }) = recovery
    else {
        panic!("expected a recovery from the bak, got {recovery:?}");
    };
    assert_eq!(bak, config_backup_path(&path));
    assert!(
        broken
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("config.toml.broken-")),
        "{broken:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&broken).expect("broken file kept"),
        "default_jitsi_base_url = \"cut off"
    );
    assert!(!path.exists(), "the broken file was moved, not copied");
}

#[test]
fn without_a_usable_bak_the_recovery_uses_defaults_and_deletes_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "[[broken").expect("break config");
    std::fs::write(config_backup_path(&path), "also = [broken").expect("break bak");

    let (config, recovery) = load_config_recovering(&path);

    assert_eq!(config, HubConfig::default());
    assert!(
        matches!(
            recovery,
            Some(ConfigRecovery {
                broken: Some(_),
                from: RecoveredFrom::Defaults
            })
        ),
        "{recovery:?}"
    );
    assert!(config_backup_path(&path).exists(), "the bak stays");
}

#[test]
fn a_config_that_parses_needs_no_recovery() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    save_config(&path, &HubConfig::default()).expect("save");

    let (_, recovery) = load_config_recovering(&path);

    assert_eq!(recovery, None);
}
