//! «Rechenwerk», «CPU-Kerne» and «Sprache» at the `HubController` seam, with a stand-in
//! computer and a stand-in transcriber. No model is loaded.

use super::*;
use crate::controller::call_transcript::fixture::{InCall, in_call, speak_and_hang_up, ungated};
use std::sync::{Arc, Mutex};
use xbabel_store::SqliteHubStore;
use xbabel_transcribe::{
    ModelComputer, ProgressSink, SpeechSegment, TranscribeRequest, Transcriber, TranscriptModel,
};

/// The computer as the test sets it: a CUDA build or not, an NVIDIA GPU or none, its cores.
struct StandInComputer {
    cuda: bool,
    gpu: Option<&'static str>,
    cores: usize,
}

impl ModelComputer for StandInComputer {
    fn gpu_name(&self) -> Option<String> {
        self.gpu.map(String::from)
    }

    fn cuda_build(&self) -> bool {
        self.cuda
    }

    fn cpu_cores(&self) -> usize {
        self.cores
    }
}

/// A CUDA build on a computer with an RTX 3080 and 8 cores.
fn cuda_with_gpu() -> StandInComputer {
    StandInComputer {
        cuda: true,
        gpu: Some("NVIDIA GeForce RTX 3080"),
        cores: 8,
    }
}

fn hub_on(computer: StandInComputer) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.use_transcript_computer(Arc::new(computer));
    hub
}

fn compute_labels(hub: &HubController) -> Vec<String> {
    hub.transcript_compute_choices()
        .into_iter()
        .map(|(_, label)| label)
        .collect()
}

#[test]
fn a_cuda_build_with_an_nvidia_gpu_offers_gpu() {
    let hub = hub_on(cuda_with_gpu());
    assert_eq!(compute_labels(&hub), vec!["Automatisch", "GPU", "CPU"]);
}

#[test]
fn a_build_without_cuda_does_not_offer_gpu() {
    let hub = hub_on(StandInComputer {
        cuda: false,
        ..cuda_with_gpu()
    });
    assert_eq!(compute_labels(&hub), vec!["Automatisch", "CPU"]);
}

#[test]
fn a_computer_without_an_nvidia_gpu_does_not_offer_gpu() {
    let hub = hub_on(StandInComputer {
        gpu: None,
        ..cuda_with_gpu()
    });
    assert_eq!(compute_labels(&hub), vec!["Automatisch", "CPU"]);
}

#[test]
fn settings_name_the_gpu_the_hub_found() {
    let hub = hub_on(cuda_with_gpu());
    assert_eq!(hub.transcript_gpu_line(), "GPU: NVIDIA GeForce RTX 3080");
}

#[test]
fn a_cuda_build_without_a_gpu_says_keine_gpu() {
    let hub = hub_on(StandInComputer {
        gpu: None,
        ..cuda_with_gpu()
    });
    assert_eq!(hub.transcript_gpu_line(), "keine GPU");
}

#[test]
fn a_build_without_cuda_says_ohne_gpu_gebaut_in_german() {
    let hub = hub_on(StandInComputer {
        cuda: false,
        ..cuda_with_gpu()
    });
    assert_eq!(hub.transcript_gpu_line(), "Ohne GPU-Unterstützung gebaut");
}

#[test]
fn a_stored_gpu_choice_without_an_offered_gpu_reads_automatisch() {
    let mut hub = hub_on(cuda_with_gpu());
    hub.set_transcript_compute(TranscriptCompute::Gpu)
        .expect("choose GPU");
    hub.use_transcript_computer(Arc::new(StandInComputer {
        cuda: false,
        ..cuda_with_gpu()
    }));
    assert_eq!(hub.transcript_compute(), TranscriptCompute::Automatic);
}

#[test]
fn cpu_kerne_offers_automatisch_then_one_to_all_cores() {
    let hub = hub_on(StandInComputer {
        cores: 4,
        ..cuda_with_gpu()
    });
    let labels: Vec<String> = hub
        .transcript_cpu_core_choices()
        .into_iter()
        .map(|(_, label)| label)
        .collect();
    assert_eq!(labels, vec!["Automatisch", "1", "2", "3", "4"]);
}

#[test]
fn english_sprache_choices_name_like_the_interface_and_detect() {
    let mut hub = hub_on(cuda_with_gpu());
    hub.resolve_interface_language("en");
    let labels: Vec<String> = hub
        .transcript_language_choices()
        .into_iter()
        .map(|(_, label)| label)
        .collect();
    assert_eq!(
        labels,
        vec![
            "Like the interface",
            "Deutsch",
            "English",
            "Detect automatically"
        ]
    );
}

#[test]
fn the_chosen_sprache_stays_after_a_restart() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let boot = |config| {
        HubController::boot_with_secrets(
            config,
            Some(path.clone()),
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot")
    };
    let mut hub = boot(HubConfig::default());
    hub.set_transcript_language(TranscriptLanguage::Detect)
        .expect("choose detect");
    let hub = boot(xbabel_store::load_config(&path).expect("reload"));
    assert_eq!(hub.transcript_language(), TranscriptLanguage::Detect);
}

/// What the stand-in transcriber was asked, without the samples.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RunAsked {
    gpu: bool,
    threads: u16,
    language: Option<String>,
}

/// Notes each request and returns no segment.
struct RecordingTranscriber(Arc<Mutex<Vec<RunAsked>>>);

impl Transcriber for RecordingTranscriber {
    fn transcribe(
        &self,
        request: TranscribeRequest,
        _progress: ProgressSink,
    ) -> Result<Vec<SpeechSegment>, String> {
        self.0.lock().unwrap().push(RunAsked {
            gpu: request.gpu,
            threads: request.threads,
            language: request.language,
        });
        Ok(Vec::new())
    }
}

/// A German **Hub** in a **Call** on `computer`, with «Schnell» ready.
fn call_on(computer: StandInComputer) -> InCall {
    let mut call = in_call(ungated());
    call.hub.use_transcript_computer(Arc::new(computer));
    call.hub
        .set_transcript_model(TranscriptModel::Fast)
        .expect("choose Schnell");
    call
}

/// Ends the **Call** and returns what the speech run was asked.
fn run_asked(call: &mut InCall) -> RunAsked {
    let asked = Arc::new(Mutex::new(Vec::new()));
    call.hub
        .use_transcriber(Arc::new(RecordingTranscriber(Arc::clone(&asked))));
    speak_and_hang_up(call);
    for _ in 0..500 {
        call.hub.poll_call_transcripts();
        if let Some(first) = asked.lock().unwrap().first() {
            return first.clone();
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the speech run never asked the transcriber");
}

#[test]
fn automatisch_runs_on_the_offered_gpu() {
    let mut call = call_on(cuda_with_gpu());
    assert!(run_asked(&mut call).gpu);
}

#[test]
fn choosing_cpu_keeps_the_run_off_the_gpu() {
    let mut call = call_on(cuda_with_gpu());
    call.hub
        .set_transcript_compute(TranscriptCompute::Cpu)
        .expect("choose CPU");
    assert!(!run_asked(&mut call).gpu);
}

#[test]
fn automatisch_gives_the_run_half_the_cores() {
    let mut call = call_on(cuda_with_gpu());
    assert_eq!(run_asked(&mut call).threads, 4);
}

#[test]
fn the_run_gets_the_chosen_core_count() {
    let mut call = call_on(cuda_with_gpu());
    call.hub
        .set_transcript_cpu_cores(Some(3))
        .expect("choose 3 cores");
    assert_eq!(run_asked(&mut call).threads, 3);
}

#[test]
fn the_run_follows_the_interface_language_by_default() {
    let mut call = call_on(cuda_with_gpu());
    assert_eq!(run_asked(&mut call).language.as_deref(), Some("de"));
}

#[test]
fn the_run_gets_english_when_english_is_chosen() {
    let mut call = call_on(cuda_with_gpu());
    call.hub
        .set_transcript_language(TranscriptLanguage::English)
        .expect("choose English");
    assert_eq!(run_asked(&mut call).language.as_deref(), Some("en"));
}

#[test]
fn automatisch_erkennen_sends_no_language_to_the_run() {
    let mut call = call_on(cuda_with_gpu());
    call.hub
        .set_transcript_language(TranscriptLanguage::Detect)
        .expect("choose detect");
    assert_eq!(run_asked(&mut call).language, None);
}
