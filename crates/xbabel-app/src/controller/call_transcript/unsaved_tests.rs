//! A **Transcript** whose save fails stays in the **Hub**, marked unsaved, and the tick saves it
//! once the store takes writes again (hub-store-resilience). A failed speech run leaves an error
//! **DiagnosticEvent**.

use super::fixture::*;
use super::*;
use crate::controller::tests::write_refusing_store::WriteRefusingStore;
use std::sync::atomic::Ordering;

/// Fails every speech run.
struct FailingTranscriber;

impl Transcriber for FailingTranscriber {
    fn transcribe(
        &self,
        _request: TranscribeRequest,
        _progress: xbabel_transcribe::ProgressSink,
    ) -> Result<Vec<SpeechSegment>, String> {
        Err("model broke".into())
    }
}

#[test]
fn a_transcript_whose_save_fails_stays_listed_unsaved_with_an_error_event() {
    let mut call = in_call(ungated());
    let (store, refuse) = WriteRefusingStore::new();
    call.hub.store = Box::new(store);
    refuse.store(true, Ordering::SeqCst);
    let capture = xbabel_core::diagnostics::install_capture();

    speak_and_hang_up(&mut call);
    let cards = wait_for_cards(&mut call.hub, "19:ada");

    assert_eq!(
        cards[0].lines,
        vec!["00:00 Ich: Hallo Ada", "01:05 Ich: Bis morgen"]
    );
    assert!(cards[0].unsaved);
    assert!(
        cards[0].heading.ends_with(" · nicht gespeichert"),
        "{}",
        cards[0].heading
    );
    let lines = capture.lines();
    assert!(
        lines
            .iter()
            .any(|line| line.contains("error") && line.contains("save_transcript")),
        "{lines:?}"
    );
}

#[test]
fn the_next_tick_after_the_store_takes_writes_saves_the_unsaved_transcript() {
    let mut call = in_call(ungated());
    let (store, refuse) = WriteRefusingStore::new();
    call.hub.store = Box::new(store);
    refuse.store(true, Ordering::SeqCst);
    speak_and_hang_up(&mut call);
    wait_for_cards(&mut call.hub, "19:ada");

    refuse.store(false, Ordering::SeqCst);
    call.hub.poll_call_transcripts();

    let cards = call.hub.conversation_transcripts("19:ada").cards;
    assert_eq!(cards.len(), 1);
    assert!(!cards[0].unsaved);
    assert!(!cards[0].heading.contains("nicht gespeichert"));
    assert!(cards[0].id > 0);
    assert_eq!(call.hub.store.list_transcripts().expect("list").len(), 1);
    call.hub.poll_call_transcripts();
    assert_eq!(call.hub.store.list_transcripts().expect("list").len(), 1);
}

#[test]
fn a_speech_run_that_fails_leaves_an_error_event() {
    let mut call = in_call(ungated());
    call.hub.use_transcriber(Arc::new(FailingTranscriber));
    let capture = xbabel_core::diagnostics::install_capture();

    speak_and_hang_up(&mut call);
    for _ in 0..500 {
        call.hub.poll_call_transcripts();
        if capture
            .lines()
            .iter()
            .any(|line| line.contains("transcribe"))
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    let lines = capture.lines();
    assert!(
        lines
            .iter()
            .any(|line| line.contains("error") && line.contains("code=transcribe")),
        "{lines:?}"
    );
    assert!(!lines.iter().any(|line| line.contains("model broke")));
}
