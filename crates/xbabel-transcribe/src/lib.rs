//! Local speech models for a **Transcript** (ADR-0036).
//!
//! This crate owns the model list, the fixed SHA-256 of each model file and the
//! status of a model file on disk. The status is read from the file each time,
//! never from a stored flag. The hasher sits behind [`FileHasher`] so that
//! **Hub** tests never read a real model.

mod model;
mod shelf;

pub use model::TranscriptModel;
pub use shelf::{FileHasher, ModelShelf, ModelStatus, Sha256FileHasher};
