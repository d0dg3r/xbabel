use crate::support::{DOCKER_CONFIG_JS, Harness, MEETING_URL, ROOM_JID};
use xbabel_core::CallProvider;

#[test]
fn the_xmpp_websocket_from_config_js_is_opened_for_the_room_of_the_url() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));

    h.provider.join_meeting(MEETING_URL).unwrap();

    let link = h.accept_link();
    assert_eq!(
        link.url,
        "wss://meet.example/xmpp-websocket?room=xbabeltest"
    );
}

#[test]
fn the_conference_request_is_retried_while_focus_answers_not_ready() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.login(&h);

    let first = link.conference(&h, false);
    let second = link.conference(&h, true);

    let room = |iq: &xbabel_jitsi::xml::Elem| {
        (
            iq.a("to").to_string(),
            iq.child("conference").unwrap().a("room").to_string(),
        )
    };
    let expected = ("focus.meet.jitsi".to_string(), ROOM_JID.to_string());
    assert_eq!((room(&first), room(&second)), (expected.clone(), expected));
    assert_ne!(first.a("id"), second.a("id"));
}
