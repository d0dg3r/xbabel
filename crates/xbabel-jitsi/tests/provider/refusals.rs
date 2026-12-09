//! The Provider reports each refusal it reads from the wire as a `CallEvent`, and the **Call** ends.

use xbabel_core::{CallEvent, CallProvider, CallState, MeetingRefusal};

use crate::support::{BOUND_JID, DOCKER_CONFIG_JS, ENDPOINT, Harness, MEETING_URL, ROOM_JID};

fn refused(h: &mut Harness) -> Vec<MeetingRefusal> {
    h.events_until(|e| matches!(e, CallEvent::State(CallState::Ended)))
        .into_iter()
        .filter_map(|e| match e {
            CallEvent::Refused(refusal) => Some(refusal),
            _ => None,
        })
        .collect()
}

#[test]
fn a_lobby_error_on_the_muc_join_is_refused_as_lobby_and_ends_the_call() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.login(&h);
    link.conference(&h, true);
    link.expect_where(&h, "presence", |e| e.a("type").is_empty());

    link.send(&format!(
        r#"<presence xmlns="jabber:client" type="error" from="{ROOM_JID}/{ENDPOINT}" to="{BOUND_JID}"><error type="auth" code="407"><registration-required xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/><lobbyroom xmlns="http://jitsi.org/jitmeet">xbabeltest@lobby.meet.jitsi</lobbyroom></error></presence>"#
    ));

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Lobby]);
    assert_eq!(h.provider.call_state(), Some(CallState::Ended));
}

#[test]
fn a_not_authorized_conference_request_is_refused_as_sign_in_required() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.login(&h);
    let request = link.expect_where(&h, "iq", |e| e.child("conference").is_some());

    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="error" from="focus.meet.jitsi" to="{BOUND_JID}" id="{}"><error type="auth"><not-authorized xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/></error></iq>"#,
        request.a("id")
    ));

    assert_eq!(refused(&mut h), vec![MeetingRefusal::SignInRequired]);
}

#[test]
fn a_websocket_that_closes_during_login_is_refused_as_unavailable() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let link = h.accept_link();

    drop(link);

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Unavailable]);
}

#[test]
fn a_session_terminate_before_media_is_refused_as_unavailable() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);

    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="set" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="st-1"><jingle xmlns="urn:xmpp:jingle:1" action="session-terminate" sid="s1"><reason><gone/></reason></jingle></iq>"#
    ));

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Unavailable]);
}

#[test]
fn a_websocket_that_closes_after_the_muc_join_is_refused_as_unavailable() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);

    drop(link);

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Unavailable]);
}

#[test]
fn a_session_terminate_before_the_focus_acknowledges_session_accept_is_refused_as_unavailable() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);
    let accept = link.session_initiate(&h);

    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="set" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="st-1"><jingle xmlns="urn:xmpp:jingle:1" action="session-terminate" sid="{}"><reason><gone/></reason></jingle></iq>"#,
        accept.a("sid")
    ));

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Unavailable]);
}

#[test]
fn an_offer_the_media_side_cannot_answer_is_refused_as_unavailable() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);

    // An audio content without transport: no ICE credentials and no DTLS fingerprint.
    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="set" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="si-bad"><jingle xmlns="urn:xmpp:jingle:1" action="session-initiate" initiator="{ROOM_JID}/focus" sid="badsid"><content name="audio" creator="initiator" senders="both"><description xmlns="urn:xmpp:jingle:apps:rtp:1" media="audio"><payload-type id="111" name="opus" clockrate="48000" channels="2"/></description></content></jingle></iq>"#
    ));

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Unavailable]);
}

#[test]
fn a_session_terminate_after_media_ends_the_call_without_a_refusal() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    let accept = link.connected(&mut h);

    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="set" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="st-1"><jingle xmlns="urn:xmpp:jingle:1" action="session-terminate" sid="{}"><reason><success/></reason></jingle></iq>"#,
        accept.child("jingle").map(|j| j.a("sid")).unwrap_or_default()
    ));

    assert_eq!(refused(&mut h), Vec::<MeetingRefusal>::new());
}

#[test]
fn a_not_authorized_iq_error_during_a_live_call_is_no_refusal() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.connected(&mut h);

    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="error" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="mute-1"><error type="auth"><not-authorized xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/></error></iq>"#
    ));
    h.provider.hangup().unwrap();

    assert_eq!(refused(&mut h), Vec::<MeetingRefusal>::new());
}

#[test]
fn an_e2ee_participant_presence_after_connect_is_refused_as_e2ee_and_leaves_the_room() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.connected(&mut h);

    link.send(&format!(
        r#"<presence xmlns="jabber:client" from="{ROOM_JID}/f00dcafe" to="{BOUND_JID}"><nick xmlns="http://jabber.org/protocol/nick">Ada</nick><jitsi_participant_e2ee.enabled>true</jitsi_participant_e2ee.enabled></presence>"#
    ));

    assert_eq!(refused(&mut h), vec![MeetingRefusal::E2ee]);
    link.expect_where(&h, "presence", |e| e.a("type") == "unavailable");
}
