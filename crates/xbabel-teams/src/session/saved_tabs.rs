//! Forgets the tabs of the last run in an **Account**'s own Chromium profile, before the next start.
//!
//! Brave reopens them even without a window and then opens the start page as well, so every
//! start added one more Teams page. Cookies and site storage live elsewhere in the profile, so
//! the sign-in stays.

use std::path::Path;

const SESSIONS: &str = "Default/Sessions";

/// Only for a browser that is not running.
pub(super) fn forget(profile: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(profile.join(SESSIONS)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
