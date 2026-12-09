//! Local speech models for a **Transcript** (ADR-0036).
//!
//! This crate owns the model list, the fixed SHA-256 of each model file and the
//! status of a model file on disk. The status is read from the file each time,
//! never from a stored flag. The hasher sits behind [`FileHasher`] so that
//! **Hub** tests never read a real model. The speech run sits behind
//! [`Transcriber`] so that **Hub** tests never load a model either.

mod computer;
mod download;
mod model;
mod shelf;
mod transcriber;
mod whisper;

pub use computer::{CUDA_BUILD, LocalComputer, ModelComputer};
pub use download::{
    DownloadEnd, HttpModelDownloader, ModelDownloader, fetch_model, model_url, part_file,
};
pub use model::TranscriptModel;
pub use shelf::{FileHasher, ModelShelf, ModelStatus, Sha256FileHasher};
pub use transcriber::{
    ProgressSink, SpeechSegment, TRANSCRIPT_SAMPLE_RATE, TranscribeRequest, Transcriber,
};
pub use whisper::WhisperTranscriber;
