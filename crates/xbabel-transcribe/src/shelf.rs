//! Status of a model file: missing, ready, file missing, or wrong hash.

use crate::TranscriptModel;
use std::collections::{HashMap, HashSet};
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
    /// The file is there and its hash is being read.
    Checking,
}

/// Size and modification time of a file when its digest was read.
type FileStamp = (u64, Option<SystemTime>);

/// Digests by file: `None` when the file could not be read.
type Digests = HashMap<PathBuf, (FileStamp, Option<String>)>;

/// Runs one hash job: on its own thread, or at once in tests.
type Spawner = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

/// Checks model files against the fixed hash list.
///
/// A model file is hundreds of MB. Its digest is read off the caller's thread, so a **Settings**
/// repaint never waits for it; until then the status is [`ModelStatus::Checking`]. The digest
/// stays in memory while the size and modification time of the file stay the same.
pub struct ModelShelf {
    hasher: Arc<dyn FileHasher>,
    digests: Arc<Mutex<Digests>>,
    pending: Arc<Mutex<HashSet<PathBuf>>>,
    spawn: Spawner,
}

impl ModelShelf {
    /// Hashes each file on a thread of its own.
    pub fn new(hasher: Box<dyn FileHasher>) -> Self {
        Self::with_spawner(
            hasher,
            Arc::new(|job| {
                let _ = std::thread::Builder::new()
                    .name("transcript-model-hash".into())
                    .spawn(job);
            }),
        )
    }

    /// Hashes at once on the caller's thread. For tests with a stand-in hasher.
    pub fn inline(hasher: Box<dyn FileHasher>) -> Self {
        Self::with_spawner(hasher, Arc::new(|job| job()))
    }

    fn with_spawner(hasher: Box<dyn FileHasher>, spawn: Spawner) -> Self {
        Self {
            hasher: Arc::from(hasher),
            digests: Arc::default(),
            pending: Arc::default(),
            spawn,
        }
    }

    /// The hasher, for a download that checks its `.part` file off the **Hub** tick.
    pub fn hasher(&self) -> Arc<dyn FileHasher> {
        Arc::clone(&self.hasher)
    }

    /// Whether a digest is still being read.
    pub fn is_checking(&self) -> bool {
        !lock(&self.pending).is_empty()
    }

    /// Records the digest of a file the **Hub** already checked, so it is not read again.
    pub fn remember(&self, file: &Path, sha256: &str) {
        let Some(stamp) = stamp_of(file) else {
            return;
        };
        lock(&self.digests).insert(file.to_path_buf(), (stamp, Some(sha256.to_string())));
    }

    /// The digest of `file` when it is known for its current stamp; else starts reading it.
    fn digest(&self, file: &Path) -> Option<Option<String>> {
        let stamp = stamp_of(file)?;
        if let Some((seen, digest)) = lock(&self.digests).get(file)
            && *seen == stamp
        {
            return Some(digest.clone());
        }
        if lock(&self.pending).insert(file.to_path_buf()) {
            let (hasher, digests, pending) = (
                Arc::clone(&self.hasher),
                Arc::clone(&self.digests),
                Arc::clone(&self.pending),
            );
            let file = file.to_path_buf();
            (self.spawn)(Box::new(move || {
                let digest = hasher.sha256_hex(&file).ok();
                lock(&digests).insert(file.clone(), (stamp, digest));
                lock(&pending).remove(&file);
            }));
        }
        let digests = lock(&self.digests);
        let (seen, digest) = digests.get(file)?;
        (*seen == stamp).then(|| digest.clone())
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
            None => ModelStatus::Checking,
            Some(Some(digest)) if digest == model.sha256() => ModelStatus::Ready,
            Some(Some(_)) => ModelStatus::WrongHash,
            Some(None) => ModelStatus::Missing,
        }
    }
}

fn stamp_of(file: &Path) -> Option<FileStamp> {
    let meta = std::fs::metadata(file).ok()?;
    Some((meta.len(), meta.modified().ok()))
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|err| err.into_inner())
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
        let shelf = ModelShelf::inline(Box::new(CountingHasher(Arc::clone(&reads))));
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
