//! Seam: the **Hub** process started with the engine's VA-API probe flag runs only the probe.
//!
//! The probe child is the **Hub** binary itself (`/proc/self/exe --probe-vaapi-drm <node>`). It
//! must exit with the probe result before any window, tray, single-instance lock or **Provider**
//! starts. The tests run it without a display and with an empty XDG home, so a child that wrongly
//! starts the **Hub** fails or hangs instead of answering.
#![cfg(target_os = "linux")]

use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const ANSWER_LIMIT: Duration = Duration::from_secs(10);

/// Run the **Hub** binary as a probe child for `render_node`; `None` when it did not exit in time.
fn run_probe_child(render_node: &str) -> Option<ExitStatus> {
    let xdg = tempfile::tempdir().expect("tempdir");
    let mut child = Command::new(env!("CARGO_BIN_EXE_xbabel-app"))
        .arg(calling::vaapi_probe::PROBE_FLAG)
        .arg(render_node)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env("XDG_CONFIG_HOME", xdg.path())
        .env("XDG_DATA_HOME", xdg.path().join("data"))
        .env("XDG_RUNTIME_DIR", xdg.path().join("run"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn xbabel-app as probe child");
    let started = Instant::now();
    while started.elapsed() < ANSWER_LIMIT {
        if let Some(status) = child.try_wait().expect("wait for probe child") {
            return Some(status);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

#[test]
fn a_probe_child_for_a_path_that_is_no_render_node_exits_one_without_starting_the_hub() {
    let status = run_probe_child("/etc/passwd").expect("probe child answers within 10 s");

    assert_eq!(status.code(), Some(1));
}
