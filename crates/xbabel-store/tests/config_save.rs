//! `save_config` replaces `config.toml` atomically and keeps the previous file as `.bak`.

use xbabel_store::{HubConfig, save_config};

#[test]
fn a_save_over_an_existing_config_keeps_the_previous_file_as_bak() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    let previous = "# hand edited\ndefault_jitsi_base_url = \"https://old.example\"\n";
    std::fs::write(&path, previous).expect("seed config");
    let config = HubConfig {
        default_jitsi_base_url: "https://new.example".into(),
        ..HubConfig::default()
    };

    save_config(&path, &config).expect("save config");

    let saved = std::fs::read_to_string(&path).expect("read config");
    assert!(saved.contains("https://new.example"), "{saved}");
    let bak = std::fs::read_to_string(dir.path().join("config.toml.bak")).expect("read bak");
    assert_eq!(bak, previous);
}

#[test]
fn a_save_that_cannot_write_keeps_the_previous_config_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    let previous = "default_jitsi_base_url = \"https://old.example\"\n";
    std::fs::write(&path, previous).expect("seed config");
    // A directory where the temporary file goes makes the write fail before the rename.
    let blocker = dir
        .path()
        .join(format!("config.toml.tmp.{}", std::process::id()));
    std::fs::create_dir(&blocker).expect("blocker");

    let saved = save_config(&path, &HubConfig::default());

    assert!(saved.is_err(), "save must report the failed write");
    assert_eq!(std::fs::read_to_string(&path).expect("read"), previous);
    let mut left: Vec<String> = std::fs::read_dir(dir.path())
        .expect("list")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    left.sort();
    assert_eq!(
        left,
        vec![
            "config.toml".to_string(),
            blocker.file_name().unwrap().to_string_lossy().into_owned()
        ]
    );
}

#[test]
fn the_first_save_creates_the_config_without_a_bak() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");

    save_config(&path, &HubConfig::default()).expect("save config");

    assert!(path.exists());
    assert!(!dir.path().join("config.toml.bak").exists());
}
