//! **TranscriptConsent** in a 1:1 **Call** at the `HubController` seam: the request, the replies
//! in the **Conversation** of the **Call**, the «mündlich» mark, and the remote capture.

use super::super::fixture::*;
use super::*;

/// The lines the **Hub** sent into the **Conversation** of the **Call**.
fn sent_lines(call: &InCall) -> Vec<String> {
    call.hub
        .call_chat_lines()
        .into_iter()
        .filter(|line| line.from_self)
        .map(|line| line.body)
        .collect()
}

#[test]
fn choosing_whole_call_sends_nothing_by_itself() {
    let mut call = one_to_one(ungated());
    call.hub.start_whole_call_transcript();
    assert!(sent_lines(&call).is_empty());
}

#[test]
fn clicking_send_puts_the_bilingual_request_into_the_conversation_of_the_call() {
    let mut call = one_to_one(ungated());
    call.hub.start_whole_call_transcript();
    call.hub.send_transcript_consent_request().expect("send");
    assert_eq!(
        sent_lines(&call),
        vec![
            "Arbeit möchte diesen Call lokal auf diesem Computer transkribieren (keine Cloud). \
             Bitte antworte mit «ja» / «yes», um zuzustimmen, oder «nein» / «no», um abzulehnen.\n\
             Arbeit would like to transcribe this call locally on this computer (no cloud). \
             Please reply «ja» / «yes» to agree, or «nein» / «no» to decline."
        ]
    );
}

/// *Whole call* with the request already sent.
fn asked(call: &mut InCall) {
    call.hub.start_whole_call_transcript();
    call.hub.send_transcript_consent_request().expect("send");
}

#[test]
fn ja_after_the_request_starts_the_remote_capture() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    ada_writes(&mut call, "m-1", "Ja");
    assert!(call.remote.lock().unwrap().on);
}
