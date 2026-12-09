//! Refusal classification: each stanza the spike captured maps to its outcome (pure function).

use xbabel_core::MeetingRefusal;
use xbabel_jitsi::refusal::{classify, classify_conference_reply};
use xbabel_jitsi::xml::Elem;

fn outcome(stanza: &str) -> Option<MeetingRefusal> {
    classify(&Elem::parse(stanza).expect("stanza parses"))
}

#[test]
fn a_muc_not_authorized_presence_error_asks_for_the_password() {
    let stanza = r#"<presence xmlns="jabber:client" type="error" from="room@muc.meet.jitsi/abcd1234"><x xmlns="http://jabber.org/protocol/muc"/><error type="auth"><not-authorized xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/></error></presence>"#;

    assert_eq!(outcome(stanza), Some(MeetingRefusal::PasswordRequired));
}

#[test]
fn a_registration_required_error_with_a_lobby_room_is_a_lobby() {
    let stanza = r#"<presence xmlns="jabber:client" type="error" from="room@muc.meet.jitsi/abcd1234"><error type="auth" code="407"><registration-required xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/><lobbyroom xmlns="http://jitsi.org/jitmeet">room@lobby.meet.jitsi</lobbyroom></error></presence>"#;

    assert_eq!(outcome(stanza), Some(MeetingRefusal::Lobby));
}

#[test]
fn a_registration_required_error_with_waiting_for_host_waits_for_the_host() {
    let stanza = r#"<presence xmlns="jabber:client" type="error" from="room@conference.meet.jit.si/abcd1234"><error type="auth" code="407"><registration-required xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/><waiting-for-host xmlns="http://jitsi.org/jitmeet"/><lobbyroom xmlns="http://jitsi.org/jitmeet">room@lobby.meet.jit.si</lobbyroom></error></presence>"#;

    assert_eq!(outcome(stanza), Some(MeetingRefusal::WaitingForHost));
}

#[test]
fn a_client_requirements_reject_names_the_hard_missing_features() {
    let stanza = r#"<iq xmlns="jabber:client" type="set" from="room@muc.meet.jitsi/focus" id="req-1"><client-requirements xmlns="http://jitsi.org/protocol/focus" action="reject"><missing-feature name="SSRC_REWRITING_V1" var="http://jitsi.org/ssrc-rewriting-1" level="hard" details="Needed" url="https://jitsi.org"/><missing-feature name="VISITORS_V1" var="http://jitsi.org/visitors-1" level="soft"/></client-requirements></iq>"#;

    assert_eq!(
        outcome(stanza),
        Some(MeetingRefusal::ClientRefused(vec![
            "SSRC_REWRITING_V1".into()
        ]))
    );
}

#[test]
fn a_conference_request_not_authorized_requires_sign_in() {
    let stanza = r#"<iq xmlns="jabber:client" type="error" from="focus.meet.jitsi" id="focus-1"><conference xmlns="http://jitsi.org/protocol/focus" room="room@muc.meet.jitsi"/><error type="auth"><not-authorized xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/></error></iq>"#;

    let reply = Elem::parse(stanza).expect("stanza parses");
    assert_eq!(
        classify_conference_reply(&reply),
        Some(MeetingRefusal::SignInRequired)
    );
}

#[test]
fn a_conference_result_with_authentication_true_requires_sign_in() {
    let stanza = r#"<iq xmlns="jabber:client" type="result" from="focus.meet.jitsi" id="focus-1"><conference xmlns="http://jitsi.org/protocol/focus" ready="false" room="room@muc.meet.jitsi"><property name="authentication" value="true"/><property name="externalAuth" value="true"/></conference></iq>"#;

    assert_eq!(outcome(stanza), Some(MeetingRefusal::SignInRequired));
}

#[test]
fn a_visitor_redirect_vnode_is_unsupported() {
    let stanza = r#"<iq xmlns="jabber:client" type="result" from="focus.meet.jitsi" id="focus-1"><conference xmlns="http://jitsi.org/protocol/focus" ready="true" room="room@muc.meet.jitsi" vnode="v1" focusjid="focus.meet.jitsi"/></iq>"#;

    assert_eq!(outcome(stanza), Some(MeetingRefusal::Unsupported));
}

#[test]
fn a_participant_presence_with_e2ee_enabled_is_e2ee() {
    let stanza = r#"<presence xmlns="jabber:client" from="room@muc.meet.jitsi/f00dcafe"><nick xmlns="http://jabber.org/protocol/nick">Ada</nick><jitsi_participant_e2ee.enabled>true</jitsi_participant_e2ee.enabled></presence>"#;

    assert_eq!(outcome(stanza), Some(MeetingRefusal::E2ee));
}

#[test]
fn a_participant_presence_with_the_e2ee_feature_is_e2ee() {
    let stanza = r#"<presence xmlns="jabber:client" from="room@muc.meet.jitsi/f00dcafe"><nick xmlns="http://jabber.org/protocol/nick">Ada</nick><features><feature var="https://jitsi.org/meet/e2ee"/></features></presence>"#;

    assert_eq!(outcome(stanza), Some(MeetingRefusal::E2ee));
}

#[test]
fn an_ordinary_participant_presence_and_a_ready_conference_are_no_refusal() {
    let presence = r#"<presence xmlns="jabber:client" from="room@muc.meet.jitsi/f00dcafe"><nick xmlns="http://jabber.org/protocol/nick">Ada</nick><features><feature var="https://jitsi.org/meet/lip-sync"/></features></presence>"#;
    let ready = r#"<iq xmlns="jabber:client" type="result" from="focus.meet.jitsi" id="focus-1"><conference xmlns="http://jitsi.org/protocol/focus" ready="true" room="room@muc.meet.jitsi"><property name="authentication" value="false"/></conference></iq>"#;

    assert_eq!(outcome(presence), None);
    assert_eq!(outcome(ready), None);
}
