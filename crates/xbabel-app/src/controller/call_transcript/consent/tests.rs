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

#[test]
fn another_chat_members_ok_does_not_start_the_remote_capture() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    chat_member_writes(&mut call, "m-1", Some("8:orgid:bob"), "ok");
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn nein_after_the_request_does_not_start_the_remote_capture() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    ada_writes(&mut call, "m-1", "nein");
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn an_unrelated_reply_does_not_start_the_remote_capture() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    ada_writes(&mut call, "m-1", "ja, aber erst nach der Pause");
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn a_ja_before_the_request_is_ignored() {
    let mut call = one_to_one(ungated());
    call.hub.start_whole_call_transcript();
    ada_writes(&mut call, "m-1", "ja");
    call.hub.send_transcript_consent_request().expect("send");
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn nein_after_ja_withdraws_and_stops_the_remote_capture() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    ada_writes(&mut call, "m-1", "ok");
    ada_writes(&mut call, "m-2", "Stopp");
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn the_muendlich_mark_counts_as_consent() {
    let mut call = one_to_one(ungated());
    call.hub.start_whole_call_transcript();
    call.hub
        .mark_transcript_consent_spoken("8:orgid:ada", 1_765_300_100);
    assert!(call.remote.lock().unwrap().on);
}

#[test]
fn after_the_call_the_transcript_has_ich_and_gegenseite_lines_in_time_order() {
    let mut call = one_to_one(SampleEcho);
    asked(&mut call);
    ada_writes(&mut call, "m-1", "ja");
    call.tap.lock().unwrap().samples = vec![100; 16_000];
    call.remote.lock().unwrap().samples = vec![50; 16_000];
    call.hub.hangup_call(&call.account_id).expect("hangup");
    assert_eq!(
        wait_for_cards(&mut call.hub, ADA_CHAT)[0].lines,
        vec!["00:05 Gegenseite: Ton 50", "00:10 Ich: Ton 100"]
    );
}

/// Ada agrees in `agree`, both sides speak, the **Call** ends; the stored **Transcript**.
fn stored_after(agree: impl FnOnce(&mut InCall)) -> Transcript {
    let mut call = one_to_one(SampleEcho);
    agree(&mut call);
    call.tap.lock().unwrap().samples = vec![100; 16_000];
    call.remote.lock().unwrap().samples = vec![50; 16_000];
    call.hub.hangup_call(&call.account_id).expect("hangup");
    wait_for_cards(&mut call.hub, ADA_CHAT);
    call.hub.store.list_transcripts().expect("list").remove(0)
}

#[test]
fn the_muendlich_mark_is_stored_as_spoken_consent_with_the_transcript() {
    let stored = stored_after(|call| {
        call.hub.start_whole_call_transcript();
        call.hub
            .mark_transcript_consent_spoken("8:orgid:ada", 1_765_300_100);
    });
    assert_eq!(
        stored.consents,
        vec![TranscriptConsent {
            participant_id: "8:orgid:ada".into(),
            display_name: "Ada".into(),
            answer: TranscriptConsentAnswer::Agreed,
            way: Some(TranscriptConsentWay::Spoken),
            answered_epoch_secs: Some(1_765_300_100),
        }]
    );
}

#[test]
fn a_reply_is_stored_as_the_transcript_consent_record() {
    let stored = stored_after(|call| {
        asked(call);
        ada_writes(call, "m-1", "einverstanden");
    });
    assert_eq!(
        stored.consents,
        vec![TranscriptConsent {
            participant_id: "8:orgid:ada".into(),
            display_name: "Ada".into(),
            answer: TranscriptConsentAnswer::Agreed,
            way: Some(TranscriptConsentWay::Reply),
            answered_epoch_secs: Some(1_765_300_000),
        }]
    );
}

#[test]
fn a_one_to_one_call_offers_ganzer_call_beside_transkript() {
    let call = one_to_one(ungated());
    let control = call.hub.call_transcript_control().expect("control");
    assert_eq!(control.whole_call_label.as_deref(), Some("Ganzer Call"));
}

#[test]
fn a_call_whose_provider_lists_no_participants_offers_no_ganzer_call() {
    let call = in_call(ungated());
    let control = call.hub.call_transcript_control().expect("control");
    assert_eq!(control.whole_call_label, None);
}

#[test]
fn turning_transcription_off_during_whole_call_drops_the_remote_audio() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    ada_writes(&mut call, "m-1", "ja");
    call.remote.lock().unwrap().samples = vec![50; 16_000];
    call.hub
        .set_transcription_enabled(false)
        .expect("turn transcription off");
    let remote = call.remote.lock().unwrap();
    assert!(!remote.on && remote.samples.is_empty());
}

#[test]
fn a_thumbs_up_reaction_on_the_request_starts_the_remote_capture() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    ada_reacts_on_the_request(&mut call, "like");
    assert!(call.remote.lock().unwrap().on);
}

#[test]
fn a_heart_reaction_on_the_request_is_no_answer() {
    let mut call = one_to_one(ungated());
    asked(&mut call);
    ada_reacts_on_the_request(&mut call, "heart");
    assert!(!call.remote.lock().unwrap().on);
}

#[test]
fn start_mode_ganzer_call_prepares_the_request_without_sending_it() {
    let mut call = one_to_one(ungated());
    call.hub
        .set_transcript_start_mode(TranscriptStartMode::WholeCall)
        .expect("start mode");
    call.hub.poll_call_transcripts();
    let preview = call
        .hub
        .transcript_consent_view()
        .and_then(|view| view.preview);
    assert!(preview.is_some() && sent_lines(&call).is_empty());
}

#[test]
fn without_the_own_voice_fallback_a_call_nobody_agreed_to_writes_no_transcript() {
    let mut call = one_to_one(SampleEcho);
    call.hub
        .set_transcript_own_voice_fallback(false)
        .expect("fallback off");
    asked(&mut call);
    call.tap.lock().unwrap().samples = vec![7; 16_000];
    call.hub.hangup_call(&call.account_id).expect("hangup");
    assert_eq!(
        call.hub.conversation_transcripts(ADA_CHAT),
        ConversationTranscripts::default()
    );
}

#[test]
fn request_language_deutsch_sends_only_the_german_request() {
    let mut call = one_to_one(ungated());
    call.hub
        .set_transcript_request_language(TranscriptRequestLanguage::German)
        .expect("request language");
    asked(&mut call);
    assert_eq!(
        sent_lines(&call),
        vec![
            "Arbeit möchte diesen Call lokal auf diesem Computer transkribieren (keine Cloud). \
             Bitte antworte mit «ja» / «yes», um zuzustimmen, oder «nein» / «no», um abzulehnen."
        ]
    );
}
