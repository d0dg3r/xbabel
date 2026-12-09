//! **TranscriptConsent** in a meeting at the `HubController` seam: a Jitsi **Call** with
//! several **Participant**s, its **MeetingChat**, newcomers, withdrawal, and the labels.

use super::super::fixture::*;
use super::*;

const GRACE: (&str, &str) = ("c9d8e7f6", "Grace");
const LINUS: (&str, &str) = ("b7c41d02", "Linus");

/// *Whole call* in the meeting, with the request sent through the **MeetingChat**.
fn asked(call: &mut InCall) {
    call.hub.start_whole_call_transcript();
    call.hub.send_transcript_consent_request().expect("send");
}

#[test]
fn stopp_after_ja_in_the_meeting_chat_withdraws_and_stops_the_remote_capture() {
    let mut call = jitsi_meeting(ungated(), &[GRACE, LINUS]);
    asked(&mut call);
    meeting_writes(&mut call, GRACE.0, "ja");
    meeting_writes(&mut call, LINUS.0, "yes");
    assert!(call.remote.lock().unwrap().on, "both agreed first");
    meeting_writes(&mut call, LINUS.0, "stopp");
    assert!(!call.remote.lock().unwrap().on);
}

const ALAN: (&str, &str) = ("a1b2c3d4", "Alan");

/// Grace and Linus agreed; then Alan joins, and the **Hub** ticks.
fn alan_joins_after_everyone_agreed(call: &mut InCall) {
    asked(call);
    meeting_writes(call, GRACE.0, "ja");
    meeting_writes(call, LINUS.0, "ja");
    assert!(call.remote.lock().unwrap().on, "both agreed first");
    report_tiles(call, &[GRACE, LINUS, ALAN]);
    call.hub.poll_call_transcripts();
}

#[test]
fn a_newcomer_without_consent_pauses_the_remote_capture() {
    let mut call = jitsi_meeting(ungated(), &[GRACE, LINUS]);
    alan_joins_after_everyone_agreed(&mut call);
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn a_waiting_newcomer_who_leaves_again_resumes_the_remote_capture() {
    let mut call = jitsi_meeting(ungated(), &[GRACE, LINUS]);
    alan_joins_after_everyone_agreed(&mut call);
    report_tiles(&mut call, &[GRACE, LINUS]);
    call.hub.poll_call_transcripts();
    assert!(call.remote.lock().unwrap().on);
}

#[test]
fn erneut_anfragen_sends_the_request_to_a_newcomer_only_on_the_click() {
    let mut call = jitsi_meeting(ungated(), &[GRACE, LINUS]);
    alan_joins_after_everyone_agreed(&mut call);
    let before_click = call.meeting_chat.lock().unwrap().len();
    call.hub.ask_transcript_consent_again().expect("ask again");
    assert_eq!(
        (before_click, call.meeting_chat.lock().unwrap().len()),
        (1, 2)
    );
}

#[test]
fn a_newcomers_ja_before_erneut_anfragen_does_not_count() {
    let mut call = jitsi_meeting(ungated(), &[GRACE, LINUS]);
    alan_joins_after_everyone_agreed(&mut call);
    meeting_writes(&mut call, ALAN.0, "ja");
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn a_newcomers_ja_after_erneut_anfragen_resumes_the_remote_capture() {
    let mut call = jitsi_meeting(ungated(), &[GRACE, LINUS]);
    alan_joins_after_everyone_agreed(&mut call);
    call.hub.ask_transcript_consent_again().expect("ask again");
    meeting_writes(&mut call, ALAN.0, "ja");
    assert!(call.remote.lock().unwrap().on);
}

#[test]
fn a_meeting_whose_provider_reports_no_participants_offers_only_own_voice() {
    let call = jitsi_meeting(ungated(), &[]);
    let control = call.hub.call_transcript_control().expect("control");
    assert_eq!(
        (control.label.as_str(), control.whole_call_label),
        ("Transkript", None)
    );
}

/// The **Provider** reports `endpoint` as the dominant speaker now.
fn speaks(call: &mut InCall, endpoint: &str) {
    call.hub.apply_call_event(
        call.account_id.clone(),
        xbabel_core::CallEvent::ParticipantMarks(xbabel_core::CallParticipantMarks {
            states: Vec::new(),
            dominant_speaker: Some(endpoint.into()),
        }),
    );
}

#[test]
fn remote_segments_carry_the_dominant_speaker_at_their_start() {
    let mut call = jitsi_meeting(SampleEcho, &[GRACE, LINUS]);
    asked(&mut call);
    meeting_writes(&mut call, GRACE.0, "ja");
    meeting_writes(&mut call, LINUS.0, "ja");
    speaks(&mut call, GRACE.0);
    call.tap.lock().unwrap().samples = vec![100; 64_000];
    speaks(&mut call, LINUS.0);
    call.remote.lock().unwrap().samples = vec![50; 16_000];
    let chat = call
        .hub
        .active_call_meeting_chat()
        .expect("chat")
        .conversation_id;
    call.hub.hangup_call(&call.account_id).expect("hangup");
    assert_eq!(
        wait_for_cards(&mut call.hub, &chat)[0].lines,
        vec!["00:05 Linus: Ton 50", "00:10 Ich: Ton 100"]
    );
}

#[test]
fn the_request_in_a_jitsi_meeting_goes_out_through_its_meeting_chat() {
    let mut call = jitsi_meeting(ungated(), &[GRACE, LINUS]);
    asked(&mut call);
    let posted = call.meeting_chat.lock().unwrap().clone();
    assert!(
        posted.len() == 1 && posted[0].contains("möchte diesen Call lokal"),
        "{posted:?}"
    );
}

#[test]
fn start_mode_ganzer_call_prepares_the_request_once_tiles_arrive_after_connected() {
    let mut call = jitsi_meeting(ungated(), &[]);
    call.hub
        .set_transcript_start_mode(TranscriptStartMode::WholeCall)
        .expect("start mode");
    call.hub.poll_call_transcripts();
    report_tiles(&mut call, &[GRACE]);
    call.hub.poll_call_transcripts();
    let preview = call
        .hub
        .transcript_consent_view()
        .and_then(|view| view.preview);
    assert!(preview.is_some() && call.meeting_chat.lock().unwrap().is_empty());
}
