//! The **Hub**'s own files are readable only by their owner (local-attack-surface 02, audit B3).
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use xbabel_store::{HubConfig, SqliteHubStore, config_backup_path, save_config};

fn mode(path: &Path) -> u32 {
    std::fs::metadata(path)
        .expect("metadata")
        .permissions()
        .mode()
        & 0o777
}

fn loosen(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
}

#[test]
fn a_new_hub_database_and_its_folder_are_private() {
    let root = tempfile::tempdir().expect("tempdir");
    let db = root.path().join("data").join("hub.sqlite");

    SqliteHubStore::open(&db).expect("open");

    assert_eq!(mode(&db), 0o600);
    assert_eq!(mode(db.parent().unwrap()), 0o700);
}

#[test]
fn an_existing_world_readable_hub_database_is_tightened_on_open() {
    let root = tempfile::tempdir().expect("tempdir");
    let dir = root.path().join("data");
    let db = dir.join("hub.sqlite");
    drop(SqliteHubStore::open(&db).expect("first open"));
    loosen(&db, 0o644);
    loosen(&dir, 0o755);

    SqliteHubStore::open(&db).expect("open again");

    assert_eq!(mode(&db), 0o600);
    assert_eq!(mode(&dir), 0o700);
}

#[test]
fn a_saved_config_its_backup_and_its_folder_are_private() {
    let root = tempfile::tempdir().expect("tempdir");
    let dir = root.path().join("config");
    let path = dir.join("config.toml");
    save_config(&path, &HubConfig::default()).expect("first save");
    loosen(&path, 0o644);
    loosen(&dir, 0o755);

    save_config(&path, &HubConfig::default()).expect("second save");

    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(&config_backup_path(&path)), 0o600);
    assert_eq!(mode(&dir), 0o700);
}

#[test]
fn the_avatar_fallback_lives_in_the_runtime_folder_and_is_private() {
    let runtime = tempfile::tempdir().expect("runtime");
    let temp = tempfile::tempdir().expect("temp");

    let cache = xbabel_store::AvatarCache::private_fallback(Some(runtime.path()), temp.path())
        .expect("fallback");

    assert_eq!(cache.dir(), runtime.path().join("xbabel-avatars"));
    assert_eq!(mode(cache.dir()), 0o700);
}

#[test]
fn without_a_runtime_folder_the_avatar_fallback_is_a_fresh_private_folder() {
    let temp = tempfile::tempdir().expect("temp");
    std::fs::create_dir(temp.path().join("xbabel-avatars")).expect("planted folder");

    let cache = xbabel_store::AvatarCache::private_fallback(None, temp.path()).expect("fallback");

    assert_ne!(cache.dir(), temp.path().join("xbabel-avatars"));
    assert!(cache.dir().starts_with(temp.path()));
    assert_eq!(mode(cache.dir()), 0o700);
}
