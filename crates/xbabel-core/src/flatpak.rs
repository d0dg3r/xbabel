//! The **Hub** as a Flatpak: its Chromium browser runs on the computer, not in the sandbox
//! (ADR-0042).

use std::path::Path;

use crate::cdp::CHROMIUM_BINARIES;
use crate::platform::ProcessCommand;

/// Where the sandbox shows the computer's `/usr` (`--filesystem=host-os:ro`).
pub const HOST_ROOT: &str = "/run/host";

/// Whether this process runs inside a Flatpak.
pub fn is_sandboxed() -> bool {
    Path::new("/.flatpak-info").exists()
}

/// Whether the computer, mounted at `host_root`, has a file at `path`. A link counts without
/// its target: Chrome's leads into `/opt`, which the sandbox does not show.
pub fn host_has(host_root: &Path, path: &Path) -> bool {
    path.strip_prefix("/")
        .is_ok_and(|inside| host_root.join(inside).symlink_metadata().is_ok())
}

/// `command` started on the computer when it is a browser the **Hub** looks for; anything else
/// stays in the sandbox. The browser ends when the **Hub** or its helper process ends.
pub fn browser_on_host(command: &ProcessCommand) -> ProcessCommand {
    if !CHROMIUM_BINARIES.contains(&command.program.as_str()) {
        return command.clone();
    }
    let mut args = vec!["--host".to_string(), "--watch-bus".to_string()];
    if command.devtools.is_some() {
        // Chromium's DevTools pipe, see `cdp_pipe::spawn_on_pipe`.
        args.extend(["--forward-fd=3".to_string(), "--forward-fd=4".to_string()]);
    }
    args.push(command.program.clone());
    args.extend(command.args.iter().cloned());
    ProcessCommand {
        program: "flatpak-spawn".to_string(),
        args,
        devtools: command.devtools,
    }
}
