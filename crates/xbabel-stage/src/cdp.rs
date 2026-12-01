//! Re-export of the shared CDP client. Meeting-stage commands live with the launcher.

pub use xbabel_core::cdp::{
    CdpTarget, cdp_navigate, cdp_toggle_mute, detect_chromium_binary, pick_free_port,
    query_page_targets, send_cdp_command, wait_for_page_target,
};
