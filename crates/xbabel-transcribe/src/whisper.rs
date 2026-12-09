//! The real transcriber: whisper.cpp through `whisper-rs` (ADR-0036).
//!
//! The model is loaded for each run, because a run happens once after a **Call**.
//! With the `cuda` feature whisper.cpp uses the GPU when the request asks for it; otherwise the CPU.

use crate::transcriber::{ProgressSink, SpeechSegment, TranscribeRequest, Transcriber};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

/// whisper.cpp on this computer.
pub struct WhisperTranscriber;

impl Transcriber for WhisperTranscriber {
    fn transcribe(
        &self,
        request: TranscribeRequest,
        progress: ProgressSink,
    ) -> Result<Vec<SpeechSegment>, String> {
        let model = request
            .model_file
            .to_str()
            .ok_or_else(|| "model path is not UTF-8".to_string())?;
        let mut context_params = WhisperContextParameters::default();
        context_params.use_gpu(cfg!(feature = "cuda") && request.gpu);
        let context = WhisperContext::new_with_params(model, context_params)
            .map_err(|err| format!("load model: {err}"))?;
        let mut state = context
            .create_state()
            .map_err(|err| format!("whisper state: {err}"))?;
        let mut params = FullParams::new(SamplingStrategy::BeamSearch {
            beam_size: 5,
            patience: -1.0,
        });
        params.set_language(Some(request.language.as_deref().unwrap_or("auto")));
        params.set_n_threads(i32::from(request.threads.max(1)));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_progress_callback_safe(move |percent: i32| {
            progress(percent.clamp(0, 100) as u8);
        });
        let samples: Vec<f32> = request
            .samples
            .iter()
            .map(|sample| f32::from(*sample) / 32768.0)
            .collect();
        state
            .full(params, &samples)
            .map_err(|err| format!("whisper run: {err}"))?;
        let mut segments = Vec::new();
        for segment in state.as_iter() {
            let text = segment
                .to_str_lossy()
                .map_err(|err| format!("segment text: {err}"))?
                .trim()
                .to_string();
            if text.is_empty() {
                continue;
            }
            // whisper.cpp counts time in centiseconds.
            segments.push(SpeechSegment {
                start_ms: segment.start_timestamp().max(0) as u64 * 10,
                end_ms: segment.end_timestamp().max(0) as u64 * 10,
                text,
            });
        }
        Ok(segments)
    }
}
