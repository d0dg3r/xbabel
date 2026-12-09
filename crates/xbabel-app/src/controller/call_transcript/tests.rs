//! **Transcript** of a native **Call** at the `HubController` seam, with a stand-in microphone
//! tap and a stand-in transcriber. No model is loaded.

use super::fixture::*;
use super::*;
use std::sync::mpsc;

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

#[test]
fn at_the_four_hour_cap_the_control_shows_the_cap_instead_of_transkript_laeuft() {
    let mut call = in_call(ungated());
    call.hub.toggle_call_transcript();
    call.tap.lock().unwrap().full = true;
    assert_eq!(
        call.hub
            .call_transcript_control()
            .map(|control| control.label),
        Some("Transkript: 4-Stunden-Grenze erreicht".to_string())
    );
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
fn turning_transcription_off_during_the_speech_run_stores_no_transcript() {
    let (release, gate) = mpsc::channel();
    let mut call = in_call(StandInTranscriber {
        gate: Some(Mutex::new(gate)),
    });
    speak_and_hang_up(&mut call);
    call.hub
        .set_transcription_enabled(false)
        .expect("turn transcription off");
    release.send(()).expect("release the run");
    for _ in 0..50 {
        call.hub.poll_call_transcripts();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(call.hub.store.list_transcripts().expect("list").is_empty());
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

#[test]
fn start_mode_eigene_stimme_starts_the_microphone_tap_when_the_call_starts() {
    let mut call = in_call(ungated());
    call.hub
        .set_transcript_start_mode(TranscriptStartMode::OwnVoice)
        .expect("start mode");
    call.hub.poll_call_transcripts();
    assert!(call.tap.lock().unwrap().on);
}

#[test]
fn start_mode_aus_leaves_the_microphone_tap_off_when_the_call_starts() {
    let mut call = in_call(ungated());
    call.hub.poll_call_transcripts();
    assert!(!call.tap.lock().unwrap().on);
}

/// «Transkript schreiben»: «Nur auf Klick».
fn on_click(call: &mut InCall) {
    call.hub
        .set_transcript_write_mode(TranscriptWriteMode::OnClick)
        .expect("write mode");
}

#[test]
fn nur_auf_klick_keeps_the_call_waiting_with_jetzt_schreiben() {
    let mut call = in_call(ungated());
    on_click(&mut call);
    speak_and_hang_up(&mut call);
    call.hub.poll_call_transcripts();
    let view = call.hub.conversation_transcripts("19:ada");
    assert_eq!(
        (view.write_now.as_deref(), view.progress),
        (Some("Jetzt schreiben"), None)
    );
}

#[test]
fn nur_auf_klick_says_beside_jetzt_schreiben_that_the_audio_is_lost_when_xbabel_quits() {
    let mut call = in_call(ungated());
    on_click(&mut call);
    speak_and_hang_up(&mut call);
    assert_eq!(
        call.hub
            .conversation_transcripts("19:ada")
            .write_now_hint
            .as_deref(),
        Some("Der Ton geht verloren, wenn xbabel beendet wird.")
    );
}

#[test]
fn jetzt_schreiben_writes_the_waiting_transcript() {
    let mut call = in_call(ungated());
    on_click(&mut call);
    speak_and_hang_up(&mut call);
    call.hub.write_transcript_now("19:ada");
    let cards = wait_for_cards(&mut call.hub, "19:ada");
    assert_eq!(cards[0].lines[0], "00:00 Ich: Hallo Ada");
}

#[test]
fn turning_transcription_off_drops_a_call_waiting_for_jetzt_schreiben() {
    let mut call = in_call(ungated());
    on_click(&mut call);
    speak_and_hang_up(&mut call);
    call.hub
        .set_transcription_enabled(false)
        .expect("turn transcription off");
    assert_eq!(call.hub.conversation_transcripts("19:ada").write_now, None);
}
