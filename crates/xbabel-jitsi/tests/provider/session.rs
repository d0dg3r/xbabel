use xbabel_core::{CallProvider, CallState};
use xbabel_jitsi::xml::Elem;

use crate::support::{DOCKER_CONFIG_JS, ENDPOINT, Harness, MEETING_URL};

fn accepted() -> (Harness, Elem) {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);
    let accept = link.session_initiate(&h);
    (h, accept)
}

fn content<'a>(jingle: &'a Elem, name: &str) -> &'a Elem {
    jingle
        .all("content")
        .find(|c| c.a("name") == name)
        .unwrap_or_else(|| panic!("no {name} content in session-accept"))
}

#[test]
fn session_accept_carries_audio_video_and_data_contents() {
    let (_h, accept) = accepted();

    let names: Vec<&str> = accept.all("content").map(|c| c.a("name")).collect();

    assert_eq!(names, vec!["audio", "video", "data"]);
}

#[test]
fn session_accept_names_the_local_audio_source_after_the_endpoint() {
    let (_h, accept) = accepted();

    let audio = content(&accept, "audio").child("description").unwrap();
    let names: Vec<&str> = audio.all("source").map(|s| s.a("name")).collect();

    assert_eq!(names, vec![format!("{ENDPOINT}-a0").as_str()]);
}

#[test]
fn session_accept_carries_the_dtls_and_ice_transport() {
    let (_h, accept) = accepted();

    let transport = content(&accept, "audio").child("transport").unwrap();
    let fingerprint = transport.child("fingerprint").unwrap();

    assert!(!transport.a("ufrag").is_empty());
    assert!(!transport.a("pwd").is_empty());
    assert_eq!(fingerprint.a("hash"), "sha-256");
    assert_eq!(fingerprint.a("setup"), "active");
}

#[test]
fn session_accept_carries_the_sctp_bridge_channel() {
    let (_h, accept) = accepted();

    let sctp = content(&accept, "data")
        .child("transport")
        .and_then(|t| t.child("sctpmap"));

    assert_eq!(sctp.map(|s| s.a("number")), Some("5000"));
}

#[test]
fn the_call_is_connected_once_the_focus_acknowledges_session_accept() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();

    link.connected(&mut h);

    assert_eq!(h.provider.call_state(), Some(CallState::Connected));
}
