//! Model files of «Transkription»: the default model from the computer, the model folder,
//! download, cancel and delete. Hashing, downloading and moving run off the **Hub** tick.

use super::*;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use xbabel_transcribe::{DownloadEnd, ModelComputer, ModelDownloader, ModelShelf};

/// The button next to a model in **Settings**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptModelAction {
    /// «Herunterladen»
    Download,
    /// «Abbrechen»
    Cancel,
    /// «Löschen»
    Delete,
}

/// What the file chooser portal picks for «Transkription».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptPick {
    /// «Vorhandene Datei wählen…» for a model.
    ModelFile(TranscriptModel),
    /// «Ordner wählen…» for the model folder.
    Folder,
}

impl TranscriptPick {
    /// Whether the portal asks for a folder rather than a file.
    pub fn is_folder(self) -> bool {
        self == Self::Folder
    }
}

/// Why the last «Herunterladen» did not start. The sentence is drawn in the
/// **InterfaceLanguage** of the moment it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DownloadRefusal {
    /// The **Hub** cannot write to the model folder.
    FolderLocked,
    /// Not enough room in the model folder.
    NoRoom { free_mb: u64, needed_mb: u64 },
}

/// Model files a move put in place, with their digests; `None` until the move is done.
type MovedModels = Arc<Mutex<Option<Vec<(PathBuf, String)>>>>;

/// One download on its own thread.
struct Download {
    progress: Arc<AtomicU8>,
    cancel: Arc<AtomicBool>,
    end: Arc<Mutex<Option<DownloadEnd>>>,
}

/// What the **Hub** knows about model files besides the configuration.
pub(crate) struct TranscriptModels {
    pub(super) shelf: ModelShelf,
    /// A picked file whose hash matched no model: shown, never stored.
    pub(super) refused_picks: HashMap<TranscriptModel, PathBuf>,
    /// A picked file whose hash is still being read.
    pub(super) pending_picks: HashMap<TranscriptModel, PathBuf>,
    computer: Arc<dyn ModelComputer>,
    /// The GPU the computer reported, asked once.
    gpu: OnceLock<Option<String>>,
    downloader: Arc<dyn ModelDownloader>,
    /// The model folder when the configuration names none.
    default_folder: PathBuf,
    downloads: HashMap<TranscriptModel, Download>,
    /// Why the last download did not start.
    notice: Option<DownloadRefusal>,
    /// The former model folder while «Modelle mitnehmen» is offered.
    move_from: Option<PathBuf>,
    /// Model files moved off the **Hub** tick, with their digests, once the move is done.
    moving: Option<MovedModels>,
}

impl TranscriptModels {
    pub(crate) fn new() -> Self {
        Self {
            shelf: ModelShelf::new(Box::new(xbabel_transcribe::Sha256FileHasher)),
            refused_picks: HashMap::new(),
            pending_picks: HashMap::new(),
            computer: Arc::new(xbabel_transcribe::LocalComputer),
            gpu: OnceLock::new(),
            downloader: Arc::new(xbabel_transcribe::HttpModelDownloader),
            default_folder: default_folder(),
            downloads: HashMap::new(),
            notice: None,
            move_from: None,
            moving: None,
        }
    }

    /// The NVIDIA GPU the computer reported, whether or not this build can use it.
    pub(super) fn gpu_name(&self) -> Option<&str> {
        self.gpu.get_or_init(|| self.computer.gpu_name()).as_deref()
    }

    /// Whether this build runs whisper.cpp on an NVIDIA GPU.
    pub(super) fn cuda_build(&self) -> bool {
        self.computer.cuda_build()
    }

    /// The GPU the speech run can use: a CUDA build and an NVIDIA GPU, both.
    pub(super) fn usable_gpu(&self) -> Option<&str> {
        self.gpu_name().filter(|_| self.cuda_build())
    }

    /// CPU cores the speech run may use at most, at least one.
    pub(super) fn cpu_cores(&self) -> usize {
        self.computer.cpu_cores().max(1)
    }
}

/// The user data directory of the **Hub**, subfolder `models`. Tests never look there.
fn default_folder() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join("xbabel-tests-without-a-model-folder");
    }
    xbabel_store::default_model_folder().unwrap_or_else(|| PathBuf::from("models"))
}

/// Moves one file: a rename on the same disk, else a copy and a delete.
fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to)?;
    std::fs::remove_file(from)
}

impl HubController {
    /// The model without a choice: «Genau» when the computer has a usable GPU.
    pub(super) fn transcript_default_model(&self) -> TranscriptModel {
        match self.transcript_models.usable_gpu() {
            Some(_) => TranscriptModel::Accurate,
            None => TranscriptModel::Fast,
        }
    }

    /// The folder models are downloaded to.
    pub fn transcript_model_folder(&self) -> PathBuf {
        self.config
            .transcription
            .model_folder
            .clone()
            .unwrap_or_else(|| self.transcript_models.default_folder.clone())
    }

    /// Stores a new model folder. When the former folder holds model files, «Modelle
    /// mitnehmen» is offered.
    pub fn set_transcript_model_folder(&mut self, folder: &Path) -> Result<(), StoreError> {
        let former = self.transcript_model_folder();
        let holds_models = TranscriptModel::ALL
            .into_iter()
            .any(|model| former.join(model.file_name()).is_file());
        self.transcript_models.move_from = (former != folder && holds_models).then_some(former);
        self.config.transcription.model_folder = Some(folder.to_path_buf());
        self.persist_config()
    }

    /// A path the file chooser portal returned for `pick`.
    pub fn take_transcript_path(
        &mut self,
        pick: TranscriptPick,
        path: &Path,
    ) -> Result<(), StoreError> {
        match pick {
            TranscriptPick::ModelFile(model) => {
                self.pick_transcript_model_file(model, path).map(drop)
            }
            TranscriptPick::Folder => self.set_transcript_model_folder(path),
        }
    }

    /// The model folder and its free space, as **Settings** shows it.
    pub fn transcript_model_folder_line(&self) -> String {
        let folder = self.transcript_model_folder();
        let shown = folder.display().to_string();
        match self.transcript_models.computer.free_bytes(&folder) {
            Some(free) => {
                let free_mb = free / 1_000_000;
                match self.interface_language {
                    InterfaceLanguage::German => format!("{shown} · {free_mb} MB frei"),
                    InterfaceLanguage::English => format!("{shown} · {free_mb} MB free"),
                }
            }
            None => shown,
        }
    }

    /// The label of the folder button and of «Modelle mitnehmen».
    pub fn transcript_folder_labels(&self) -> (String, String) {
        let (choose, take) = match self.interface_language {
            InterfaceLanguage::German => ("Ordner wählen…", "Modelle mitnehmen"),
            InterfaceLanguage::English => ("Choose folder…", "Bring the models along"),
        };
        (choose.into(), take.into())
    }

    /// Whether «Modelle mitnehmen» is offered.
    pub fn transcript_model_move_offered(&self) -> bool {
        self.transcript_models.move_from.is_some()
    }

    /// «Modelle mitnehmen»: moves the ready models of the former folder into the model folder,
    /// off the **Hub** tick. A model picked from elsewhere stays where it is.
    pub fn move_transcript_models(&mut self) {
        let Some(former) = self.transcript_models.move_from.take() else {
            return;
        };
        let folder = self.transcript_model_folder();
        let ready: Vec<(PathBuf, PathBuf, String)> = TranscriptModel::ALL
            .into_iter()
            .map(|model| (model, former.join(model.file_name())))
            .filter(|(model, file)| {
                self.transcript_models.shelf.status(*model, Some(file)) == ModelStatus::Ready
            })
            .map(|(model, file)| {
                let to = folder.join(model.file_name());
                (file, to, model.sha256().to_string())
            })
            .collect();
        let moved = Arc::new(Mutex::new(None));
        let done = Arc::clone(&moved);
        let spawned = std::thread::Builder::new()
            .name("transcript-model-move".into())
            .spawn(move || {
                let _ = std::fs::create_dir_all(&folder);
                let files = ready
                    .into_iter()
                    .filter(|(from, to, _)| move_file(from, to).is_ok())
                    .map(|(_, to, sha256)| (to, sha256))
                    .collect();
                *done.lock().unwrap_or_else(|err| err.into_inner()) = Some(files);
            });
        if spawned.is_ok() {
            self.transcript_models.moving = Some(moved);
        }
    }

    /// Remembers the digests of models that a finished move put in place.
    fn take_moved_transcript_models(&mut self) {
        let Some(moving) = &self.transcript_models.moving else {
            return;
        };
        let moved = moving.lock().unwrap_or_else(|err| err.into_inner()).take();
        let Some(moved) = moved else {
            return;
        };
        self.transcript_models.moving = None;
        for (file, sha256) in moved {
            self.transcript_models.shelf.remember(&file, &sha256);
        }
    }

    /// «Herunterladen»: fetches `model` into the model folder off the **Hub** tick.
    pub fn start_transcript_model_download(&mut self, model: TranscriptModel) {
        if self.transcript_models.downloads.contains_key(&model) {
            return;
        }
        let folder = self.transcript_model_folder();
        self.transcript_models.notice = self.transcript_download_refusal(model, &folder);
        if self.transcript_models.notice.is_some() {
            return;
        }
        let download = Download {
            progress: Arc::default(),
            cancel: Arc::default(),
            end: Arc::default(),
        };
        let downloader = Arc::clone(&self.transcript_models.downloader);
        let hasher = self.transcript_models.shelf.hasher();
        let (progress, cancel, end) = (
            Arc::clone(&download.progress),
            Arc::clone(&download.cancel),
            Arc::clone(&download.end),
        );
        let spawned = std::thread::Builder::new()
            .name("transcript-model-download".into())
            .spawn(move || {
                let sink: xbabel_transcribe::ProgressSink =
                    Arc::new(move |percent| progress.store(percent, Ordering::Relaxed));
                let finished = xbabel_transcribe::fetch_model(
                    &*downloader,
                    &*hasher,
                    model,
                    &folder,
                    sink,
                    &cancel,
                );
                *end.lock().unwrap_or_else(|err| err.into_inner()) = Some(finished);
            });
        if spawned.is_ok() {
            self.transcript_models.downloads.insert(model, download);
        }
    }

    /// Why a download of `model` into `folder` would fail before it starts: a folder the
    /// **Hub** cannot write to, or no room.
    fn transcript_download_refusal(
        &self,
        model: TranscriptModel,
        folder: &Path,
    ) -> Option<DownloadRefusal> {
        if !self.transcript_models.computer.folder_writable(folder) {
            return Some(DownloadRefusal::FolderLocked);
        }
        let free = self.transcript_models.computer.free_bytes(folder)?;
        let needed_mb = u64::from(model.size_mb());
        (free < needed_mb * 1_000_000).then_some(DownloadRefusal::NoRoom {
            free_mb: free / 1_000_000,
            needed_mb,
        })
    }

    /// «Löschen»: deletes the downloaded file of `model` and forgets a picked one. A file
    /// picked from elsewhere stays on disk.
    pub fn delete_transcript_model(&mut self, model: TranscriptModel) -> Result<(), StoreError> {
        if let Some(file) = self.transcript_folder_file(model) {
            std::fs::remove_file(&file).map_err(|err| StoreError::new(err.to_string()))?;
        }
        self.transcript_models.refused_picks.remove(&model);
        let files = &mut self.config.transcription.model_files;
        let before = files.len();
        files.retain(|file| file.model != model.id());
        if files.len() == before {
            return Ok(());
        }
        self.persist_config()
    }

    /// The button next to `model`, with its label. None while the file is being checked.
    pub fn transcript_model_action(
        &self,
        model: TranscriptModel,
    ) -> Option<(TranscriptModelAction, String)> {
        let action = match self.transcript_model_status(model) {
            ModelStatus::Checking => return None,
            ModelStatus::Downloading { .. } => TranscriptModelAction::Cancel,
            ModelStatus::Ready => TranscriptModelAction::Delete,
            ModelStatus::Missing | ModelStatus::FileMissing | ModelStatus::WrongHash => {
                TranscriptModelAction::Download
            }
        };
        let (german, english) = match action {
            TranscriptModelAction::Download => ("Herunterladen", "Download"),
            TranscriptModelAction::Cancel => ("Abbrechen", "Cancel"),
            TranscriptModelAction::Delete => ("Löschen", "Delete"),
        };
        let label = match self.interface_language {
            InterfaceLanguage::German => german,
            InterfaceLanguage::English => english,
        };
        Some((action, label.into()))
    }

    /// Presses the button next to `model`.
    pub fn press_transcript_model_action(&mut self, model: TranscriptModel) {
        match self.transcript_model_action(model) {
            Some((TranscriptModelAction::Download, _)) => {
                self.start_transcript_model_download(model)
            }
            Some((TranscriptModelAction::Cancel, _)) => {
                self.cancel_transcript_model_download(model)
            }
            Some((TranscriptModelAction::Delete, _)) => {
                let _ = self.delete_transcript_model(model);
            }
            None => {}
        }
    }

    /// Why the last «Herunterladen» did not start.
    pub fn transcript_model_notice(&self) -> Option<String> {
        let refusal = self.transcript_models.notice?;
        Some(match (refusal, self.interface_language) {
            (DownloadRefusal::FolderLocked, InterfaceLanguage::German) => {
                "In den Modellordner kann der Hub nicht schreiben.".into()
            }
            (DownloadRefusal::FolderLocked, InterfaceLanguage::English) => {
                "The Hub cannot write to the model folder.".into()
            }
            (DownloadRefusal::NoRoom { free_mb, needed_mb }, InterfaceLanguage::German) => {
                format!("Zu wenig Platz im Modellordner: {free_mb} MB frei, {needed_mb} MB nötig.")
            }
            (DownloadRefusal::NoRoom { free_mb, needed_mb }, InterfaceLanguage::English) => {
                format!(
                    "Not enough room in the model folder: {free_mb} MB free, {needed_mb} MB needed."
                )
            }
        })
    }

    /// «Abbrechen»: stops the download of `model`; its thread deletes the `.part` file.
    pub fn cancel_transcript_model_download(&mut self, model: TranscriptModel) {
        if let Some(download) = self.transcript_models.downloads.get(&model) {
            download.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// The download of `model` in percent, while it runs.
    pub(super) fn transcript_download_percent(&self, model: TranscriptModel) -> Option<u8> {
        let download = self.transcript_models.downloads.get(&model)?;
        Some(download.progress.load(Ordering::Relaxed))
    }

    /// Applies finished hashes, downloads and moves on the **Hub** tick. `true` while something
    /// ran since the last call, so the shell repaints.
    pub fn poll_transcript_models(&mut self) -> bool {
        let models = &self.transcript_models;
        let running = !models.downloads.is_empty()
            || models.moving.is_some()
            || !models.pending_picks.is_empty()
            || models.shelf.is_checking();
        let _ = self.settle_transcript_picks();
        self.take_moved_transcript_models();
        let models: Vec<TranscriptModel> =
            self.transcript_models.downloads.keys().copied().collect();
        for model in models {
            let end = self.transcript_models.downloads[&model]
                .end
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .take();
            let Some(end) = end else {
                continue;
            };
            self.transcript_models.downloads.remove(&model);
            if let DownloadEnd::Ready { file, sha256 } = end {
                self.transcript_models.shelf.remember(&file, &sha256);
            }
        }
        running
    }

    /// The file of `model` in the model folder, when it is there.
    pub(super) fn transcript_folder_file(&self, model: TranscriptModel) -> Option<PathBuf> {
        let file = self.transcript_model_folder().join(model.file_name());
        file.is_file().then_some(file)
    }

    /// Tests swap the downloader for a stand-in that never touches the network.
    #[cfg(test)]
    pub(crate) fn use_transcript_downloader(&mut self, downloader: Arc<dyn ModelDownloader>) {
        self.transcript_models.downloader = downloader;
    }

    /// Tests swap the real hasher for a stand-in that hashes on a thread, as the **Hub** does.
    #[cfg(test)]
    pub(crate) fn use_background_transcript_hasher(
        &mut self,
        hasher: Box<dyn xbabel_transcribe::FileHasher>,
    ) {
        self.transcript_models.shelf = ModelShelf::new(hasher);
    }

    /// Tests swap the computer for a stand-in.
    #[cfg(test)]
    pub(crate) fn use_transcript_computer(&mut self, computer: Arc<dyn ModelComputer>) {
        self.transcript_models.computer = computer;
        self.transcript_models.gpu = OnceLock::new();
    }
}

#[cfg(test)]
mod tests;
