use xbabel_core::{
    CallCommand, CallEvent, CallProvider, CallState, DeviceChoice, MicSettings, NoiseSuppression,
};

use crate::support::{
    BOUND_JID, DOCKER_CONFIG_JS, ENDPOINT, Harness, MEETING_URL, ROOM_JID, ServerLink,
    platform_devices,
};

fn connected() -> (Harness, ServerLink) {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.connected(&mut h);
    (h, link)
}

#[test]
fn set_muted_publishes_the_muted_source_info() {
    let (mut h, mut link) = connected();

    h.provider.set_muted(true).unwrap();

    let presence = link.expect_where(&h, "presence", |e| {
        e.child("SourceInfo")
            .is_some_and(|s| s.text.contains("true"))
    });
    let info: serde_json::Value =
        serde_json::from_str(&presence.child("SourceInfo").unwrap().text).unwrap();
    assert_eq!(info[format!("{ENDPOINT}-a0")]["muted"], true);
    assert!(h.provider.is_muted());
}

#[test]
fn hangup_sends_session_terminate_to_the_focus() {
    let (mut h, mut link) = connected();

    h.provider.hangup().unwrap();

    let iq = link.expect_where(&h, "iq", |e| {
        e.child("jingle")
            .is_some_and(|j| j.a("action") == "session-terminate")
    });
    assert_eq!(iq.a("to"), format!("{ROOM_JID}/focus"));
    assert_eq!(iq.child("jingle").unwrap().a("sid"), "7ttpb1b9d1ndo");
}

#[test]
fn hangup_leaves_the_muc() {
    let (mut h, mut link) = connected();

    h.provider.hangup().unwrap();

    let presence = link.expect_where(&h, "presence", |e| e.a("type") == "unavailable");
    assert_eq!(presence.a("to"), format!("{ROOM_JID}/{ENDPOINT}"));
}

#[test]
fn hangup_ends_the_call_state() {
    let (mut h, _link) = connected();

    h.provider.hangup().unwrap();

    h.events_until(|e| matches!(e, CallEvent::State(CallState::Ended)));
    assert_eq!(h.provider.call_state(), Some(CallState::Ended));
}

#[test]
fn a_session_initiate_from_a_non_focus_occupant_is_declined() {
    let (h, mut link) = connected();

    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="set" from="{ROOM_JID}/b1c2d3e4" to="{BOUND_JID}" id="p2p-1"><jingle xmlns="urn:xmpp:jingle:1" action="session-initiate" initiator="{ROOM_JID}/b1c2d3e4" sid="p2psid"><content name="audio" creator="initiator" senders="both"><description xmlns="urn:xmpp:jingle:apps:rtp:1" media="audio"><payload-type id="111" name="opus" clockrate="48000" channels="2"/></description></content></jingle></iq>"#
    ));

    let iq = link.expect_where(&h, "iq", |e| {
        e.child("jingle")
            .is_some_and(|j| j.a("action") == "session-terminate")
    });
    let jingle = iq.child("jingle").unwrap();
    assert_eq!(iq.a("to"), format!("{ROOM_JID}/b1c2d3e4"));
    assert_eq!(jingle.a("sid"), "p2psid");
    assert!(
        jingle
            .child("reason")
            .and_then(|r| r.child("decline"))
            .is_some()
    );
}

#[test]
fn a_session_terminate_from_the_focus_ends_the_call() {
    let (mut h, link) = connected();

    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="set" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="term-1"><jingle xmlns="urn:xmpp:jingle:1" action="session-terminate" sid="7ttpb1b9d1ndo"><reason><success/></reason></jingle></iq>"#
    ));

    h.events_until(|e| matches!(e, CallEvent::State(CallState::Ended)));
    assert_eq!(h.provider.call_state(), Some(CallState::Ended));
}

#[test]
fn select_input_and_select_output_switch_the_call_audio_devices() {
    let (mut h, _link) = connected();

    h.provider
        .dispatch_call_command(CallCommand::SelectInput(DeviceChoice::Device(
            "usb-mic".into(),
        )))
        .unwrap();
    h.provider
        .dispatch_call_command(CallCommand::SelectOutput(DeviceChoice::Device(
            "headset".into(),
        )))
        .unwrap();

    assert!(h.devices_switched(&["input:usb-mic", "output:headset"]));
}

#[test]
fn refresh_devices_reports_the_platform_input_and_output_lists() {
    let (mut h, _link) = connected();

    h.provider
        .dispatch_call_command(CallCommand::RefreshDevices)
        .unwrap();

    let events = h.events_until(|e| matches!(e, CallEvent::Devices(_)));
    assert_eq!(events.last(), Some(&CallEvent::Devices(platform_devices())));
}

#[test]
fn refresh_devices_lists_the_platform_devices_off_the_tokio_worker() {
    let (mut h, _link) = connected();

    h.provider
        .dispatch_call_command(CallCommand::RefreshDevices)
        .unwrap();

    h.events_until(|e| matches!(e, CallEvent::Devices(_)));
    assert_eq!(h.device_place("list").as_deref(), Some("off-worker"));
}

#[test]
fn select_input_switches_the_microphone_off_the_tokio_worker() {
    let (mut h, _link) = connected();

    h.provider
        .dispatch_call_command(CallCommand::SelectInput(DeviceChoice::SystemDefault))
        .unwrap();

    assert!(h.devices_switched(&["input:default"]));
    assert_eq!(
        h.device_place("select_input").as_deref(),
        Some("off-worker")
    );
}

#[test]
fn select_output_switches_the_speaker_off_the_tokio_worker() {
    let (mut h, _link) = connected();

    h.provider
        .dispatch_call_command(CallCommand::SelectOutput(DeviceChoice::SystemDefault))
        .unwrap();

    assert!(h.devices_switched(&["output:default"]));
    assert_eq!(
        h.device_place("select_output").as_deref(),
        Some("off-worker")
    );
}

#[test]
fn answering_the_focus_opens_the_audio_devices_off_the_tokio_worker() {
    let (h, _link) = connected();

    assert_eq!(h.device_place("open").as_deref(), Some("off-worker"));
}

#[test]
fn set_mic_settings_switches_the_microphone_processing() {
    let (mut h, _link) = connected();

    h.provider
        .dispatch_call_command(CallCommand::SetMicSettings(MicSettings {
            noise_suppression: NoiseSuppression::Off,
            music_mode: true,
        }))
        .unwrap();

    assert!(h.devices_switched(&["mic:Off:true"]));
}

#[test]
fn set_mic_settings_reports_the_applied_settings() {
    let (mut h, _link) = connected();
    let settings = MicSettings {
        noise_suppression: NoiseSuppression::Off,
        music_mode: true,
    };

    h.provider
        .dispatch_call_command(CallCommand::SetMicSettings(settings))
        .unwrap();

    let events = h.events_until(|e| matches!(e, CallEvent::MicSettings(_)));
    assert_eq!(events.last(), Some(&CallEvent::MicSettings(settings)));
}
