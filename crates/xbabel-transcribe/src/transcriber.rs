//! The transcriber seam: 16 kHz mono PCM and a language in, timed segments out.
//!
//! **Hub** tests use a stand-in. The real one is [`crate::WhisperTranscriber`].

use std::path::PathBuf;
use std::sync::Arc;

/// Sample rate the transcriber expects: 16 kHz mono, as the `calling` capture tap delivers it.
pub const TRANSCRIPT_SAMPLE_RATE: u32 = 16_000;

/// One timed piece of text from one side of a **Call**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechSegment {
    /// Start, in milliseconds from the first sample.
    pub start_ms: u64,
    /// End, in milliseconds from the first sample.
    pub end_ms: u64,
    pub text: String,
}

/// What one run needs: the model file, the language, the compute unit, the cores and the samples.
#[derive(Debug, Clone)]
pub struct TranscribeRequest {
    pub model_file: PathBuf,
    /// Whisper language code (`de`, `en`). `None` detects the language.
    pub language: Option<String>,
    /// Run on the GPU. Only a `cuda` build honours it; otherwise the run stays on the CPU.
    pub gpu: bool,
    /// CPU threads for the run.
    pub threads: u16,
    /// 16 kHz mono samples.
    pub samples: Vec<i16>,
}

/// Progress of a run in percent, 0 to 100.
pub type ProgressSink = Arc<dyn Fn(u8) + Send + Sync>;

/// Turns speech into timed text on this computer. Runs off the **Hub** tick.
pub trait Transcriber: Send + Sync {
    fn transcribe(
        &self,
        request: TranscribeRequest,
        progress: ProgressSink,
    ) -> Result<Vec<SpeechSegment>, String>;
}
