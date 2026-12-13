//! One interactive **Hub** per data directory: an exclusive lock on `hub.lock`.

use crate::StoreError;
use std::path::Path;

/// Held for as long as the interactive **Hub** runs; dropping it (or the process ending)
/// releases the lock. `--check` and `--mcp` do not take it.
#[derive(Debug)]
pub struct HubInstanceLock {
    _file: std::fs::File,
}

impl HubInstanceLock {
    /// Takes the lock on `<data_dir>/hub.lock`, creating the directory and the file when
    /// needed. Fails when another **Hub** holds it.
    pub fn acquire(data_dir: &Path) -> Result<Self, StoreError> {
        std::fs::create_dir_all(data_dir)
            .map_err(|err| StoreError::new(format!("create data dir failed: {err}")))?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(data_dir.join("hub.lock"))
            .map_err(|err| StoreError::new(format!("open hub.lock failed: {err}")))?;
        file.try_lock()
            .map_err(|err| StoreError::new(format!("another Hub holds hub.lock: {err}")))?;
        Ok(Self { _file: file })
    }
}
