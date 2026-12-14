//! The XDG autostart entry that starts the **Hub** at login (claims-match-code 02).

use std::io;
use std::path::{Path, PathBuf};

/// The file name of the **Hub**'s entry in the autostart folder.
pub const AUTOSTART_FILE: &str = "xbabel.desktop";

/// The autostart folder: `$XDG_CONFIG_HOME/autostart`, else `~/.config/autostart`.
pub fn autostart_dir(xdg_config_home: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    match xdg_config_home.filter(|dir| !dir.is_empty()) {
        Some(config) => Some(Path::new(config).join("autostart")),
        None => home
            .filter(|dir| !dir.is_empty())
            .map(|home| Path::new(home).join(".config").join("autostart")),
    }
}

/// The desktop entry text that runs `exec`. A path with a space is quoted, as the
/// Desktop Entry spec asks.
pub fn autostart_entry(exec: &Path) -> String {
    let path = exec.to_string_lossy();
    let exec_line = if path.contains(' ') {
        format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        path.into_owned()
    };
    format!(
        "[Desktop Entry]\nType=Application\nName=xbabel\nComment=xbabel Hub\nExec={exec_line}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    )
}

/// Write the entry into `dir`, creating the folder.
pub fn write_autostart_entry(dir: &Path, exec: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join(AUTOSTART_FILE), autostart_entry(exec))
}

/// Remove the entry from `dir`; an entry that is not there is fine.
pub fn remove_autostart_entry(dir: &Path) -> io::Result<()> {
    match std::fs::remove_file(dir.join(AUTOSTART_FILE)) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
