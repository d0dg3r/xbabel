//! Cookie settings of an **Account**'s own Chromium profile. Teams renews a **Session** every 24
//! hours in a hidden Microsoft sign-in frame. A browser that gives such a frame no cookies ends
//! the **Session** (`AADSTS700084`). Only settings in `Default/Preferences` are written, never
//! a cookie or a token (ADR-0004).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde_json::{Map, Value, json};

/// Where the sign-in frame runs. The settings name the frame and the page around it.
const TEAMS_PAGES: [&str; 3] = [
    "https://teams.cloud.microsoft",
    "https://teams.microsoft.com",
    "https://teams.live.com",
];
const SIGN_IN_SITES: [&str; 3] = [
    "https://[*.]microsoftonline.com",
    "https://[*.]microsoftonline.us",
    "https://login.live.com",
];
/// Chromium's «allow» in a content setting.
const ALLOW: u8 = 1;

/// Let the sign-in frame keep its cookies. Only for a browser that is not running: Chromium
/// reads the file at its start and writes it at its end. A file in an unknown shape stays as
/// it is.
pub(super) fn allow_renewal_frame(profile_dir: &Path) {
    let default_dir = profile_dir.join("Default");
    let path = default_dir.join("Preferences");
    let stored = match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(stored) => stored,
            Err(_) => return,
        },
        Err(err) if err.kind() == ErrorKind::NotFound => json!({}),
        Err(_) => return,
    };
    let mut wanted = stored.clone();
    if set_cookie_settings(&mut wanted).is_none() || wanted == stored {
        return;
    }
    if fs::create_dir_all(&default_dir).is_err() {
        return;
    }
    let staged = default_dir.join("Preferences.xbabel.tmp");
    if fs::write(&staged, wanted.to_string()).is_ok() {
        let _ = fs::rename(&staged, &path);
    }
}

fn set_cookie_settings(root: &mut Value) -> Option<()> {
    let profile = child_object(root.as_object_mut()?, "profile")?;
    profile.insert("cookie_controls_mode".into(), json!(0));
    profile.insert("block_third_party_cookies".into(), json!(false));
    // Brave blocks the frame all the same, so it is also allowed by name.
    let content = child_object(profile, "content_settings")?;
    let cookies = child_object(child_object(content, "exceptions")?, "cookies")?;
    for page in TEAMS_PAGES {
        for site in SIGN_IN_SITES {
            cookies
                .entry(format!("{site},{page}"))
                .or_insert_with(|| json!({ "setting": ALLOW }));
        }
    }
    Some(())
}

fn child_object<'a>(
    parent: &'a mut Map<String, Value>,
    key: &str,
) -> Option<&'a mut Map<String, Value>> {
    parent
        .entry(key)
        .or_insert_with(|| json!({}))
        .as_object_mut()
}
