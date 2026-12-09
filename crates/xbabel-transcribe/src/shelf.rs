//! Status of a model file: missing, ready, file missing, or wrong hash.

use crate::TranscriptModel;
use std::path::Path;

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
}

/// Checks model files against the fixed hash list.
pub struct ModelShelf {
    hasher: Box<dyn FileHasher>,
}

impl ModelShelf {
    pub fn new(hasher: Box<dyn FileHasher>) -> Self {
        Self { hasher }
    }

    /// The status of `model` whose file is at `file` (`None`: no file known).
    pub fn status(&self, model: TranscriptModel, file: Option<&Path>) -> ModelStatus {
        let Some(file) = file else {
            return ModelStatus::Missing;
        };
        if !file.is_file() {
            return ModelStatus::FileMissing;
        }
        match self.hasher.sha256_hex(file) {
            Ok(digest) if digest == model.sha256() => ModelStatus::Ready,
            Ok(_) => ModelStatus::WrongHash,
            Err(_) => ModelStatus::Missing,
        }
    }
}
