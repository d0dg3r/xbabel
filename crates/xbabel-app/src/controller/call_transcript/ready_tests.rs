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

#[test]
fn notifications_off_raise_no_transkript_bereit() {
    let mut call = in_call(ungated());
    call.hub
        .set_hub_notification_sound(false)
        .expect("notifications off");
    written(&mut call);
    assert_eq!(call.hub.take_transcript_ready_notice(12), None);
}

#[test]
fn work_quiet_hours_silence_transkript_bereit() {
    let mut call = in_call(ungated());
    written(&mut call);
    assert_eq!(call.hub.take_transcript_ready_notice(22), None);
}

#[test]
fn the_hub_tick_shows_transkript_bereit_as_a_desktop_notice() {
    let tick = include_str!("../../hub_tick.rs");
    assert!(tick.contains("self.hub.take_transcript_ready_notice(now.hour() as u8)"));
}
