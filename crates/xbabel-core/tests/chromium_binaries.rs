//! Which Chromium-family browsers the **Hub** finds (more-chromium-browsers 01).

use std::path::Path;

use xbabel_core::cdp::{CHROMIUM_BINARIES, first_present_binary};

#[test]
fn edge_and_vivaldi_are_looked_for_after_chromium_chrome_and_brave() {
    assert_eq!(
        CHROMIUM_BINARIES,
        [
            "/usr/bin/chromium",
            "/usr/bin/google-chrome-stable",
            "/usr/local/bin/google-chrome",
            "/usr/bin/google-chrome",
            "/usr/bin/brave",
            "/usr/bin/microsoft-edge-stable",
            "/usr/bin/microsoft-edge",
            "/usr/bin/vivaldi-stable",
            "/usr/bin/vivaldi",
        ]
    );
}

#[test]
fn a_machine_with_only_edge_or_only_vivaldi_finds_it() {
    let only = |installed: &'static str| move |path: &Path| path == Path::new(installed);
    assert_eq!(
        first_present_binary(CHROMIUM_BINARIES, only("/usr/bin/microsoft-edge")),
        Some("/usr/bin/microsoft-edge")
    );
    assert_eq!(
        first_present_binary(CHROMIUM_BINARIES, only("/usr/bin/vivaldi-stable")),
        Some("/usr/bin/vivaldi-stable")
    );
    assert_eq!(first_present_binary(CHROMIUM_BINARIES, |_| false), None);
}

#[test]
fn chromium_still_wins_when_several_are_installed() {
    assert_eq!(
        first_present_binary(CHROMIUM_BINARIES, |_| true),
        Some("/usr/bin/chromium")
    );
}
