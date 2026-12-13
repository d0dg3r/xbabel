//! **HubBackup** files and restored Teams profiles are readable only by their owner
//! (local-attack-surface 02, audit B3).
#![cfg(unix)]

use super::*;
use std::os::unix::fs::PermissionsExt;

fn mode(path: &std::path::Path) -> u32 {
    std::fs::metadata(path)
        .expect("metadata")
        .permissions()
        .mode()
        & 0o777
}

#[test]
fn a_created_hub_backup_and_its_folder_are_private() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());

    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");

    let folder = dir.path().join("hub-backups");
    assert_eq!(mode(&folder.join("Reise")), 0o600);
    assert_eq!(mode(&folder), 0o700);
}

#[test]
fn a_restored_teams_profile_file_and_its_folder_are_private() {
    let imported = confirm_a_backup_that_drops_lokal();

    assert_eq!(mode(&imported.reise_profile.join("Cookies")), 0o600);
    assert_eq!(mode(&imported.reise_profile), 0o700);
}
