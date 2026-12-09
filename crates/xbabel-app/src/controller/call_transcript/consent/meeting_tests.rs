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
