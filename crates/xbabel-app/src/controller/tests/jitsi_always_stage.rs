//! «Jitsi immer in der MeetingStage öffnen» skips the native Jitsi **Call** path
//! (ticket jitsi-native-call 06).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_store::InMemorySecretStore;

#[test]
fn the_always_meeting_stage_setting_is_saved_to_the_config_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        Some(config_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: Rc::new(RefCell::new(Vec::new())),
            muted: Rc::new(RefCell::new(false)),
            closed: Rc::new(RefCell::new(0)),
        }),
    )
    .expect("boot");
    assert!(!hub.hub_jitsi_always_meeting_stage());

    hub.set_hub_jitsi_always_meeting_stage(true)
        .expect("save setting");

    assert!(hub.hub_jitsi_always_meeting_stage());
    let saved = xbabel_store::load_config(&config_path).expect("reload");
    assert!(saved.jitsi_always_meeting_stage);
}
