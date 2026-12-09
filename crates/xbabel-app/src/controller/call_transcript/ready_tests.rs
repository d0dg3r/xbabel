//! «Transkript bereit» at the `HubController` seam: the desktop notice follows the **Hub**
//! notification switch and **QuietHours**.

use super::fixture::*;
use super::*;

/// The **Call** is over and its **Transcript** stored.
fn written(call: &mut InCall) {
    speak_and_hang_up(call);
    wait_for_cards(&mut call.hub, "19:ada");
}

#[test]
fn a_stored_transcript_raises_transkript_bereit_outside_quiet_hours() {
    let mut call = in_call(ungated());
    written(&mut call);
    let notice = call.hub.take_transcript_ready_notice(12);
    assert_eq!(
        notice.map(|notice| notice.summary).as_deref(),
        Some("Transkript bereit")
    );
}
