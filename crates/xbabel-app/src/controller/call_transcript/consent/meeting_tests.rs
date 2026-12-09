//! **TranscriptConsent** in a meeting at the `HubController` seam: a Jitsi **Call** with
//! several **Participant**s, its **MeetingChat**, newcomers, withdrawal, and the labels.

use super::super::fixture::*;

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
