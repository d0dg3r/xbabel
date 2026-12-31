//! The frame that renews a Teams **Session** may use its cookies, also in Brave
//! (hub-upstream-ui-ports 25).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use xbabel_core::{
    AccountId, ChromiumProfileLock, ContextKind, RecordingProcessSpawner, stage_partition_name,
};
use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};
use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

const ENTRY: &str = "https://[*.]microsoftonline.com,https://teams.cloud.microsoft";

struct Profile {
    root: tempfile::TempDir,
    preferences: PathBuf,
    spec: TeamsSessionSpec,
}

impl Profile {
    fn with(preferences: Option<&str>) -> Self {
        let root = tempfile::tempdir().expect("profiles");
        let account = AccountId("teams-org".into());
        let spec = TeamsSessionSpec {
            account_id: account.clone(),
            context: ContextKind::Work,
            kind: TeamsAccountKind::Org,
            partition_name: stage_partition_name(&account, ContextKind::Work),
        };
        let default_dir = manager(&root).profile_dir(&spec).join("Default");
        let path = default_dir.join("Preferences");
        if let Some(text) = preferences {
            std::fs::create_dir_all(&default_dir).expect("default dir");
            std::fs::write(&path, text).expect("preferences");
        }
        Self {
            root,
            preferences: path,
            spec,
        }
    }

    fn start(&self) {
        manager(&self.root)
            .begin_session_start(&self.spec, TeamsLaunchMode::Headless, self.spec.entry_url())
            .expect("start");
    }

    fn text(&self) -> String {
        std::fs::read_to_string(&self.preferences).expect("preferences")
    }

    fn stored(&self) -> Value {
        serde_json::from_str(&self.text()).expect("json")
    }
}

fn manager(root: &tempfile::TempDir) -> TeamsSessionManager {
    TeamsSessionManager::with_runtime(
        root.path().to_path_buf(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(RecordingProcessSpawner::with_binary("brave-test")),
        Duration::from_millis(0),
    )
}

#[test]
fn a_new_profile_allows_the_sign_in_frame_inside_teams_only() {
    let profile = Profile::with(None);
    profile.start();
    let stored = profile.stored();
    let cookies = stored["profile"]["content_settings"]["exceptions"]["cookies"]
        .as_object()
        .expect("cookies");
    assert_eq!(cookies[ENTRY]["setting"], 1);
    for rule in cookies.keys() {
        let (frame, page) = rule.split_once(',').expect("frame and page");
        assert!(frame.contains("microsoftonline.") || frame == "https://login.live.com");
        assert!(page.starts_with("https://teams."), "{page}");
    }
}

#[test]
fn what_the_browser_and_the_user_wrote_stays() {
    let before = json!({
        "browser": {"window": 3},
        "profile": {"content_settings": {"exceptions": {
            "cookies": {ENTRY: {"setting": 2}}, "geolocation": {}
        }}}
    });
    let profile = Profile::with(Some(&before.to_string()));
    profile.start();
    let once = profile.stored();
    assert_eq!(once["browser"]["window"], 3);
    let exceptions = &once["profile"]["content_settings"]["exceptions"];
    assert_eq!(exceptions["cookies"][ENTRY]["setting"], 2);
    assert!(exceptions["geolocation"].is_object());

    profile.start();
    assert_eq!(profile.stored(), once);
}

#[test]
fn a_preferences_file_in_another_shape_is_left_alone() {
    for text in [r#"{"profile":3}"#, "[]", "not json"] {
        let profile = Profile::with(Some(text));
        profile.start();
        assert_eq!(profile.text(), text);
    }
}
