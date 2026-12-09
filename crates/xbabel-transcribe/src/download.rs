//! Download of a model file: into a `.part` file, hash check, then the rename. Runs off the
//! **Hub** tick. **Hub** tests use a stand-in [`ModelDownloader`] and never touch the network.

use crate::{FileHasher, ProgressSink, TranscriptModel};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Fetches one URL into a file. Stops early when `cancel` is set.
pub trait ModelDownloader: Send + Sync {
    /// Writes the body of `url` to `to` and reports progress in percent.
    fn download(
        &self,
        url: &str,
        to: &Path,
        progress: ProgressSink,
        cancel: &AtomicBool,
    ) -> Result<(), String>;
}

/// How a download ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadEnd {
    /// The file is in place, with this SHA-256.
    Ready { file: PathBuf, sha256: String },
    /// The downloaded bytes were not the model. Nothing is left on disk.
    WrongHash,
    /// The user cancelled. Nothing is left on disk.
    Cancelled,
    /// The download failed. Nothing is left on disk.
    Failed(String),
}

/// Where `model` is downloaded from: the whisper.cpp repository on Hugging Face.
pub fn model_url(model: TranscriptModel) -> String {
    format!(
        "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
        model.file_name()
    )
}

/// The `.part` file of `model` in `folder` while it downloads.
pub fn part_file(folder: &Path, model: TranscriptModel) -> PathBuf {
    folder.join(format!("{}.part", model.file_name()))
}

/// Downloads `model` into `folder`: `.part` file, hash check, rename. Cancel, failure and a
/// wrong hash delete the `.part` file.
pub fn fetch_model(
    downloader: &dyn ModelDownloader,
    hasher: &dyn FileHasher,
    model: TranscriptModel,
    folder: &Path,
    progress: ProgressSink,
    cancel: &AtomicBool,
) -> DownloadEnd {
    let part = part_file(folder, model);
    let end = fetch_part(downloader, hasher, model, &part, progress, cancel);
    if !matches!(end, DownloadEnd::Ready { .. }) {
        let _ = std::fs::remove_file(&part);
        return end;
    }
    let file = folder.join(model.file_name());
    match std::fs::rename(&part, &file) {
        Ok(()) => DownloadEnd::Ready {
            file,
            sha256: model.sha256().into(),
        },
        Err(err) => {
            let _ = std::fs::remove_file(&part);
            DownloadEnd::Failed(err.to_string())
        }
    }
}

fn fetch_part(
    downloader: &dyn ModelDownloader,
    hasher: &dyn FileHasher,
    model: TranscriptModel,
    part: &Path,
    progress: ProgressSink,
    cancel: &AtomicBool,
) -> DownloadEnd {
    let fetched = downloader.download(&model_url(model), part, progress, cancel);
    if cancel.load(Ordering::Relaxed) {
        return DownloadEnd::Cancelled;
    }
    if let Err(err) = fetched {
        return DownloadEnd::Failed(err);
    }
    match hasher.sha256_hex(part) {
        Ok(digest) if digest == model.sha256() => DownloadEnd::Ready {
            file: part.to_path_buf(),
            sha256: digest,
        },
        Ok(_) => DownloadEnd::WrongHash,
        Err(err) => DownloadEnd::Failed(err.to_string()),
    }
}

/// The real downloader: HTTPS with `reqwest`, streamed to the file.
pub struct HttpModelDownloader;

impl ModelDownloader for HttpModelDownloader {
    fn download(
        &self,
        url: &str,
        to: &Path,
        progress: ProgressSink,
        cancel: &AtomicBool,
    ) -> Result<(), String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(None)
            .connect_timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|err| err.to_string())?;
        let mut response = client
            .get(url)
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .map_err(|err| err.to_string())?;
        let total = response.content_length().unwrap_or(0);
        let mut file = std::fs::File::create(to).map_err(|err| err.to_string())?;
        let mut buffer = vec![0u8; 1 << 16];
        let (mut written, mut shown) = (0u64, 0u8);
        while !cancel.load(Ordering::Relaxed) {
            let read = response.read(&mut buffer).map_err(|err| err.to_string())?;
            if read == 0 {
                return file.flush().map_err(|err| err.to_string());
            }
            file.write_all(&buffer[..read])
                .map_err(|err| err.to_string())?;
            written += read as u64;
            let percent = (written * 100).checked_div(total).unwrap_or(0).min(99) as u8;
            if percent != shown {
                shown = percent;
                progress(percent);
            }
        }
        Err("cancelled".into())
    }
}
