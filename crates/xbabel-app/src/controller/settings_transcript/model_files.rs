//! Model files of «Transkription»: the default model from the computer, the model folder,
//! download, cancel and delete. Hashing, downloading and moving run off the **Hub** tick.

use super::*;
use std::sync::{Arc, OnceLock};
use xbabel_transcribe::{ModelComputer, ModelShelf};

/// What the **Hub** knows about model files besides the configuration.
pub(crate) struct TranscriptModels {
    pub(super) shelf: ModelShelf,
    /// A picked file whose hash matched no model: shown, never stored.
    pub(super) refused_picks: HashMap<TranscriptModel, PathBuf>,
    computer: Arc<dyn ModelComputer>,
    /// The GPU the computer reported, asked once.
    gpu: OnceLock<Option<String>>,
}

impl TranscriptModels {
    pub(crate) fn new() -> Self {
        Self {
            shelf: ModelShelf::new(Box::new(xbabel_transcribe::Sha256FileHasher)),
            refused_picks: HashMap::new(),
            computer: Arc::new(xbabel_transcribe::LocalComputer),
            gpu: OnceLock::new(),
        }
    }

    fn gpu_name(&self) -> Option<&str> {
        self.gpu
            .get_or_init(|| self.computer.gpu_name())
            .as_deref()
    }
}

impl HubController {
    /// The model without a choice: «Genau» when the computer has a usable GPU.
    pub(super) fn transcript_default_model(&self) -> TranscriptModel {
        match self.transcript_models.gpu_name() {
            Some(_) => TranscriptModel::Accurate,
            None => TranscriptModel::Fast,
        }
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
