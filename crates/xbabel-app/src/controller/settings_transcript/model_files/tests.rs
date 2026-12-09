//! Model download, model folder and the default model, with a stand-in computer and a
//! stand-in downloader. No network, no real model.

use super::*;
use xbabel_store::SqliteHubStore;

/// The computer as the test sets it: a GPU or none, free space, a writable or locked folder.
struct StandInComputer {
    gpu: Option<String>,
}

impl xbabel_transcribe::ModelComputer for StandInComputer {
    fn gpu_name(&self) -> Option<String> {
        self.gpu.clone()
    }
}

fn fresh_hub() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub
}

#[test]
fn a_computer_with_a_gpu_defaults_to_genau() {
    let mut hub = fresh_hub();
    hub.use_transcript_computer(Arc::new(StandInComputer {
        gpu: Some("NVIDIA GeForce RTX 4070".into()),
    }));
    assert_eq!(hub.transcript_model(), TranscriptModel::Accurate);
}

#[test]
fn a_computer_without_a_gpu_defaults_to_schnell() {
    let mut hub = fresh_hub();
    hub.use_transcript_computer(Arc::new(StandInComputer { gpu: None }));
    assert_eq!(hub.transcript_model(), TranscriptModel::Fast);
}
