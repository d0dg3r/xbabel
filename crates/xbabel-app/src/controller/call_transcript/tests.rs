//! **Transcript** of a native **Call** at the `HubController` seam, with a stand-in microphone
//! tap and a stand-in transcriber. No model is loaded.

use super::*;
use std::sync::mpsc;
use xbabel_store::SqliteHubStore;
use xbabel_transcribe::{ProgressSink, TranscriptModel};

/// The engine tap as the test sees it: whether it runs and what it holds.
#[derive(Default)]
struct TapLog {
    on: bool,
    samples: Vec<i16>,
}

struct StandInTap(Arc<Mutex<TapLog>>);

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
struct StandInTranscriber {
    gate: Option<Mutex<mpsc::Receiver<()>>>,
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

struct LiveCall {
    account_id: AccountId,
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
struct DigestInFile;

impl xbabel_transcribe::FileHasher for DigestInFile {
    fn sha256_hex(&self, path: &std::path::Path) -> std::io::Result<String> {
        Ok(std::fs::read_to_string(path)?.trim().to_string())
    }
}

struct InCall {
    hub: HubController,
    tap: Arc<Mutex<TapLog>>,
    account_id: AccountId,
    _models: tempfile::TempDir,
}

fn work() -> AccountId {
    AccountId("work".into())
}

/// A German **Hub** with transcription on, «Schnell» ready, in a connected **Call** of the
/// **Conversation** `19:ada`.
fn in_call(transcriber: StandInTranscriber) -> InCall {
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

fn ungated() -> StandInTranscriber {
    StandInTranscriber { gate: None }
}

#[test]
fn a_connected_call_offers_transkript_when_transcription_is_on_and_the_model_is_ready() {
    let call = in_call(ungated());
    let control = call.hub.call_transcript_control().expect("control");
    assert_eq!(control.label, "Transkript");
}

#[test]
fn choosing_transkript_starts_the_microphone_tap_and_shows_transkript_laeuft() {
    let mut call = in_call(ungated());
    call.hub.toggle_call_transcript();
    assert!(call.tap.lock().unwrap().on);
    assert_eq!(
        call.hub
            .call_transcript_control()
            .map(|control| control.label),
        Some("Transkript läuft".to_string())
    );
}

/// Polls like the **Hub** tick until the **Conversation** lists a **Transcript**.
fn wait_for_cards(hub: &mut HubController, conversation_id: &str) -> Vec<TranscriptCard> {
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
fn speak_and_hang_up(call: &mut InCall) {
    call.hub.toggle_call_transcript();
    call.tap.lock().unwrap().samples = vec![100; 16_000];
    call.hub.hangup_call(&call.account_id).expect("hangup");
}

#[test]
fn after_the_call_the_stored_transcript_lists_ich_lines_at_the_conversation() {
    let mut call = in_call(ungated());
    speak_and_hang_up(&mut call);
    let cards = wait_for_cards(&mut call.hub, "19:ada");
    assert_eq!(
        cards[0].lines,
        vec!["00:00 Ich: Hallo Ada", "01:05 Ich: Bis morgen"]
    );
    assert_eq!(call.hub.store.list_transcripts().expect("list").len(), 1);
}

#[test]
fn while_the_speech_run_goes_the_conversation_shows_its_progress() {
    let (release, gate) = mpsc::channel();
    let mut call = in_call(StandInTranscriber {
        gate: Some(Mutex::new(gate)),
    });
    speak_and_hang_up(&mut call);
    let mut progress = None;
    for _ in 0..500 {
        call.hub.poll_call_transcripts();
        progress = call.hub.conversation_transcripts("19:ada").progress;
        if progress.as_deref() == Some("Transkript wird geschrieben … 40 %") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    release.send(()).expect("release the run");
    assert_eq!(
        progress.as_deref(),
        Some("Transkript wird geschrieben … 40 %")
    );
}

/// Starts capture, hears one second, then turns transcription off in **Settings**.
fn speak_then_turn_off(call: &mut InCall) {
    call.hub.toggle_call_transcript();
    call.tap.lock().unwrap().samples = vec![100; 16_000];
    call.hub
        .set_transcription_enabled(false)
        .expect("turn transcription off");
}

#[test]
fn turning_transcription_off_mid_call_drops_the_captured_audio() {
    let mut call = in_call(ungated());
    speak_then_turn_off(&mut call);
    let tap = call.tap.lock().unwrap();
    assert!(!tap.on && tap.samples.is_empty());
}

#[test]
fn turning_transcription_off_mid_call_writes_no_transcript() {
    let mut call = in_call(ungated());
    speak_then_turn_off(&mut call);
    call.hub.hangup_call(&call.account_id).expect("hangup");
    call.hub.poll_call_transcripts();
    assert_eq!(
        call.hub.conversation_transcripts("19:ada"),
        ConversationTranscripts::default()
    );
}

#[test]
fn deleting_a_transcript_removes_it_from_the_store_and_the_conversation() {
    let mut call = in_call(ungated());
    speak_and_hang_up(&mut call);
    let id = wait_for_cards(&mut call.hub, "19:ada")[0].id;
    call.hub.delete_transcript(id).expect("delete");
    assert!(call.hub.conversation_transcripts("19:ada").cards.is_empty());
    assert!(call.hub.store.list_transcripts().expect("list").is_empty());
}

#[test]
fn copying_a_transcript_gives_its_lines_as_plain_text() {
    let mut call = in_call(ungated());
    speak_and_hang_up(&mut call);
    let id = wait_for_cards(&mut call.hub, "19:ada")[0].id;
    assert_eq!(
        call.hub.transcript_copy_text(id).as_deref(),
        Some("00:00 Ich: Hallo Ada\n01:05 Ich: Bis morgen")
    );
}
