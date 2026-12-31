//! Forgets the tabs of the last run in a MeetingStage Chromium profile, before the next start.
//!
//! Brave reopens them even without a window and then opens the start page as well. Cookies and
//! site storage live elsewhere in the profile.

use std::path::Path;

const SESSIONS: &str = "Default/Sessions";

/// Only for a browser that is not running.
pub(crate) fn forget(profile: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(profile.join(SESSIONS)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
