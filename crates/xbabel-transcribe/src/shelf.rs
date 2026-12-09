//! Status of a model file: missing, ready, file missing, or wrong hash.

use crate::TranscriptModel;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// Reads the SHA-256 of a file. Tests use a stand-in that reads no model.
pub trait FileHasher: Send + Sync {
    /// Lower-case hex SHA-256 of the file at `path`.
    fn sha256_hex(&self, path: &Path) -> std::io::Result<String>;
}

/// The real hasher: streams the file through SHA-256.
pub struct Sha256FileHasher;

impl FileHasher for Sha256FileHasher {
    fn sha256_hex(&self, path: &Path) -> std::io::Result<String> {
        use sha2::{Digest, Sha256};
        use std::io::Read;
        let mut file = std::fs::File::open(path)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 1 << 20];
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        Ok(hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect())
    }
}

/// One state per model, derived from the file each time it is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelStatus {
    /// No file is known for this model.
    Missing,
    /// The file is there and its hash matches.
    Ready,
    /// A file was known, but it is no longer there.
    FileMissing,
    /// The file is there, but its hash is not the model's.
    WrongHash,
    /// The file is being downloaded.
    Downloading { percent: u8 },
}

/// Size and modification time of a file when its digest was read.
type FileStamp = (u64, Option<SystemTime>);

/// Checks model files against the fixed hash list.
///
/// A model file is hundreds of MB. The digest of a file is kept in memory while its
/// size and modification time stay the same, so a **Settings** repaint does not hash again.
pub struct ModelShelf {
    hasher: Arc<dyn FileHasher>,
    digests: Mutex<HashMap<PathBuf, (FileStamp, String)>>,
}

impl ModelShelf {
    pub fn new(hasher: Box<dyn FileHasher>) -> Self {
        Self {
            hasher: Arc::from(hasher),
            digests: Mutex::new(HashMap::new()),
        }
    }

    /// The hasher, for a download that checks its `.part` file off the **Hub** tick.
    pub fn hasher(&self) -> Arc<dyn FileHasher> {
        Arc::clone(&self.hasher)
    }

    /// Records the digest of a file the **Hub** already checked, so it is not read again.
    pub fn remember(&self, file: &Path, sha256: &str) {
        let Ok(meta) = std::fs::metadata(file) else {
            return;
        };
        let stamp = (meta.len(), meta.modified().ok());
        let mut digests = self.digests.lock().unwrap_or_else(|err| err.into_inner());
        digests.insert(file.to_path_buf(), (stamp, sha256.to_string()));
    }

    fn digest(&self, file: &Path) -> std::io::Result<String> {
        let meta = std::fs::metadata(file)?;
        let stamp = (meta.len(), meta.modified().ok());
        let mut digests = self.digests.lock().unwrap_or_else(|err| err.into_inner());
        if let Some((seen, digest)) = digests.get(file)
            && *seen == stamp
        {
            return Ok(digest.clone());
        }
        let digest = self.hasher.sha256_hex(file)?;
        digests.insert(file.to_path_buf(), (stamp, digest.clone()));
        Ok(digest)
    }

    /// The status of `model` whose file is at `file` (`None`: no file known).
    pub fn status(&self, model: TranscriptModel, file: Option<&Path>) -> ModelStatus {
        let Some(file) = file else {
            return ModelStatus::Missing;
        };
        if !file.is_file() {
            return ModelStatus::FileMissing;
        }
        match self.digest(file) {
            Ok(digest) if digest == model.sha256() => ModelStatus::Ready,
            Ok(_) => ModelStatus::WrongHash,
            Err(_) => ModelStatus::Missing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct CountingHasher(Arc<AtomicUsize>);

    impl FileHasher for CountingHasher {
        fn sha256_hex(&self, path: &Path) -> std::io::Result<String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(std::fs::read_to_string(path)?.trim().to_string())
        }
    }

    #[test]
    fn an_unchanged_model_file_is_hashed_once() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("ggml-small-q5_1.bin");
        std::fs::write(&file, TranscriptModel::Fast.sha256()).expect("write");
        let reads = Arc::new(AtomicUsize::new(0));
        let shelf = ModelShelf::new(Box::new(CountingHasher(Arc::clone(&reads))));
        shelf.status(TranscriptModel::Fast, Some(&file));
        shelf.status(TranscriptModel::Fast, Some(&file));
        assert_eq!(reads.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_real_hasher_reads_the_sha256_of_a_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("abc.bin");
        std::fs::write(&file, "abc").expect("write");
        assert_eq!(
            Sha256FileHasher.sha256_hex(&file).expect("hash"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
