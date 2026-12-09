//! «Pro Account» at the `HubController` seam, in a connected **Call** with stand-in taps.

use super::*;
use crate::controller::call_transcript::fixture::{in_call, ungated};

#[test]
fn a_forbidden_account_gets_no_transkript_control() {
    let mut call = in_call(ungated());
    call.hub
        .set_transcript_account_allowed(&call.account_id, false)
        .expect("forbid");
    assert_eq!(call.hub.call_transcript_control(), None);
}

#[test]
fn forbidding_the_account_of_a_running_capture_stops_the_microphone_tap() {
    let mut call = in_call(ungated());
    call.hub.toggle_call_transcript();
    call.hub
        .set_transcript_account_allowed(&call.account_id, false)
        .expect("forbid");
    assert!(!call.tap.lock().unwrap().on);
}

#[test]
fn pro_account_lists_each_account_with_its_permission() {
    let mut call = in_call(ungated());
    call.hub
        .set_transcript_account_allowed(&call.account_id, false)
        .expect("forbid");
    assert_eq!(
        call.hub.transcript_account_rows(),
        vec![(call.account_id.clone(), "Arbeit".to_string(), false)]
    );
}
