//! In the Flatpak the browser runs on the computer, not in the sandbox (ADR-0042).

use std::path::Path;

use xbabel_core::flatpak::{browser_on_host, host_has};
use xbabel_core::platform::ProcessCommand;

fn browser(devtools: Option<u16>) -> ProcessCommand {
    ProcessCommand {
        program: "/usr/bin/chromium".into(),
        args: vec!["--remote-debugging-pipe".into(), "--no-first-run".into()],
        devtools,
    }
}

#[test]
fn a_browser_with_a_devtools_pipe_starts_on_the_host_and_ends_with_the_hub() {
    let started = browser_on_host(&browser(Some(7)));
    assert_eq!(started.program, "flatpak-spawn");
    assert_eq!(
        started.args,
        [
            "--host",
            "--watch-bus",
            "--forward-fd=3",
            "--forward-fd=4",
            "/usr/bin/chromium",
            "--remote-debugging-pipe",
            "--no-first-run",
        ]
    );
    assert_eq!(started.devtools, Some(7));
}

#[test]
fn a_browser_without_a_pipe_hands_on_no_pipe() {
    let started = browser_on_host(&browser(None));
    assert_eq!(
        started.args[..3],
        ["--host", "--watch-bus", "/usr/bin/chromium"]
    );
}

#[test]
fn only_a_known_browser_leaves_the_sandbox() {
    let mut other = browser(None);
    other.program = "/usr/bin/bash".into();
    assert_eq!(browser_on_host(&other), other);
}

/// Chrome's file in `/usr/bin` links into `/opt`, which the sandbox does not show.
#[cfg(unix)]
#[test]
fn a_host_browser_counts_even_when_its_link_leads_out_of_view() {
    let host = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(host.path().join("usr/bin")).expect("usr/bin");
    std::os::unix::fs::symlink(
        "/opt/not-in-view/google-chrome",
        host.path().join("usr/bin/google-chrome-stable"),
    )
    .expect("link");
    assert!(host_has(
        host.path(),
        Path::new("/usr/bin/google-chrome-stable")
    ));
    assert!(!host_has(host.path(), Path::new("/usr/bin/chromium")));
}
