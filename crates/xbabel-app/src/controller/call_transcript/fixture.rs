//! A **Hub** in a connected native **Call** with a stand-in microphone tap and a stand-in
//! transcriber, for the controller tests and the `ui_*.rs` wiring tests. No model is loaded.

use super::*;
use std::sync::mpsc;
use xbabel_store::SqliteHubStore;
use xbabel_transcribe::{ProgressSink, TranscriptModel};

/// The engine tap as the test sees it: whether it runs and what it holds.
#[derive(Default)]
pub(crate) struct TapLog {
    pub(crate) on: bool,
    pub(crate) samples: Vec<i16>,
}

pub(crate) struct StandInTap(Arc<Mutex<TapLog>>);

impl CallAudioTap for StandInTap {
    fn start(&mut self) {
        self.0.lock().unwrap().on = true;
    }

    fn stop(&mut self) {
        self.0.lock().unwrap().on = false;
    }

    fn take(&mut self) -> Vec<i16> {
        std::mem::take(&mut self.0.lock().unwrap().samples)
    }
}

/// Returns two fixed segments. With a gate it reports 40 % and waits for the test.
pub(crate) struct StandInTranscriber {
    pub(crate) gate: Option<Mutex<mpsc::Receiver<()>>>,
}

impl Transcriber for StandInTranscriber {
    fn transcribe(
        &self,
        request: TranscribeRequest,
        progress: ProgressSink,
    ) -> Result<Vec<SpeechSegment>, String> {
        assert!(!request.samples.is_empty(), "the run got no audio");
        if let Some(gate) = &self.gate {
            progress(40);
            let _ = gate.lock().unwrap().recv();
        }
        Ok(vec![
            SpeechSegment {
                start_ms: 0,
                end_ms: 1_200,
                text: "Hallo Ada".into(),
            },
            SpeechSegment {
                start_ms: 65_000,
                end_ms: 66_000,
                text: "Bis morgen".into(),
            },
        ])
    }
}

pub(crate) struct LiveCall {
    pub(crate) account_id: AccountId,
}

impl CallProvider for LiveCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        Some(CallState::Connected)
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// Stand-in hasher: the file holds its own digest as text.
pub(crate) struct DigestInFile;

impl xbabel_transcribe::FileHasher for DigestInFile {
    fn sha256_hex(&self, path: &std::path::Path) -> std::io::Result<String> {
        Ok(std::fs::read_to_string(path)?.trim().to_string())
    }
}

pub(crate) struct InCall {
    pub(crate) hub: HubController,
    pub(crate) tap: Arc<Mutex<TapLog>>,
    pub(crate) account_id: AccountId,
    pub(crate) _models: tempfile::TempDir,
}

pub(crate) fn work() -> AccountId {
    AccountId("work".into())
}

/// A German **Hub** with transcription on, «Schnell» ready, in a connected **Call** of the
/// **Conversation** `19:ada`.
pub(crate) fn in_call(transcriber: StandInTranscriber) -> InCall {
    let account_id = work();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    let models = tempfile::tempdir().expect("tempdir");
    let file = models.path().join("ggml-small-q5_1.bin");
    std::fs::write(&file, TranscriptModel::Fast.sha256()).expect("stand-in model");
    hub.use_transcript_file_hasher(Box::new(DigestInFile));
    hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
        .expect("pick");
    hub.set_transcription_enabled(true).expect("turn on");
    let tap = Arc::new(Mutex::new(TapLog::default()));
    hub.use_call_audio_tap(Box::new(StandInTap(Arc::clone(&tap))));
    hub.use_transcriber(Arc::new(transcriber));
    hub.attach_call_provider(Box::new(LiveCall {
        account_id: account_id.clone(),
    }));
    hub.call.active_call_conversation_id = Some("19:ada".into());
    hub.apply_reported_call(account_id.clone(), Some(CallState::Connected));
    InCall {
        hub,
        tap,
        account_id,
        _models: models,
    }
}

pub(crate) fn ungated() -> StandInTranscriber {
    StandInTranscriber { gate: None }
}

/// Polls like the **Hub** tick until the **Conversation** lists a **Transcript**.
pub(crate) fn wait_for_cards(
    hub: &mut HubController,
    conversation_id: &str,
) -> Vec<TranscriptCard> {
    for _ in 0..500 {
        hub.poll_call_transcripts();
        let cards = hub.conversation_transcripts(conversation_id).cards;
        if !cards.is_empty() {
            return cards;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("no Transcript at {conversation_id}");
}

/// Captures one second of microphone and ends the **Call**.
pub(crate) fn speak_and_hang_up(call: &mut InCall) {
    call.hub.toggle_call_transcript();
    call.tap.lock().unwrap().samples = vec![100; 16_000];
    call.hub.hangup_call(&call.account_id).expect("hangup");
}
