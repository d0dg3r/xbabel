//! The desktop autostart entry (claims-match-code 02).

use std::path::{Path, PathBuf};

use xbabel_core::autostart::{
    AUTOSTART_FILE, autostart_dir, autostart_entry, remove_autostart_entry, write_autostart_entry,
};

#[test]
fn the_autostart_folder_follows_xdg_config_home_then_home() {
    assert_eq!(
        autostart_dir(Some("/cfg"), Some("/home/ada")),
        Some(PathBuf::from("/cfg/autostart"))
    );
    assert_eq!(
        autostart_dir(None, Some("/home/ada")),
        Some(PathBuf::from("/home/ada/.config/autostart"))
    );
    assert_eq!(
        autostart_dir(Some(""), Some("/home/ada")),
        Some(PathBuf::from("/home/ada/.config/autostart"))
    );
    assert_eq!(autostart_dir(None, None), None);
}

#[test]
fn the_entry_runs_the_hub_and_quotes_a_path_with_spaces() {
    let entry = autostart_entry(Path::new("/opt/xbabel/xbabel"));
    assert!(entry.starts_with("[Desktop Entry]\n"), "{entry}");
    assert!(entry.contains("\nType=Application\n"), "{entry}");
    assert!(entry.contains("\nName=xbabel\n"), "{entry}");
    assert!(entry.contains("\nExec=/opt/xbabel/xbabel\n"), "{entry}");

    let spaced = autostart_entry(Path::new("/home/ada/my apps/xbabel"));
    assert!(
        spaced.contains("\nExec=\"/home/ada/my apps/xbabel\"\n"),
        "{spaced}"
    );
}

#[test]
fn writing_then_removing_the_entry() {
    let root = tempfile::tempdir().expect("tempdir");
    let dir = root.path().join("autostart");

    write_autostart_entry(&dir, Path::new("/opt/xbabel/xbabel")).expect("write");
    let written = std::fs::read_to_string(dir.join(AUTOSTART_FILE)).expect("entry");
    assert_eq!(written, autostart_entry(Path::new("/opt/xbabel/xbabel")));

    remove_autostart_entry(&dir).expect("remove");
    assert!(!dir.join(AUTOSTART_FILE).exists());
    remove_autostart_entry(&dir).expect("removing twice is fine");
}
