//! Folders and files only their owner may read: the **Hub**'s data, config and
//! **HubBackup** files hold previews, transcripts and contacts (audit B3).

use std::io;
use std::path::Path;

/// Creates `dir` and its parents, and makes `dir` itself 0700, also when it existed.
pub fn private_dir_all(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    restrict(dir, 0o700)
}

/// Makes an existing file 0600.
pub fn private_file(path: &Path) -> io::Result<()> {
    restrict(path, 0o600)
}

/// Writes `bytes` to a new or truncated file that is 0600 from the start.
pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut file = create_private(path)?;
    file.write_all(bytes)?;
    private_file(path)
}

/// Creates or truncates `path` as a 0600 file.
pub fn create_private(path: &Path) -> io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

#[cfg(unix)]
fn restrict(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn restrict(_path: &Path, _mode: u32) -> io::Result<()> {
    Ok(())
}
