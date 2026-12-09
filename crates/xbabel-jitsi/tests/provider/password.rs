//! A password-locked room: the password goes into the MUC join, and a wrong one is refused again.

use xbabel_core::{CallEvent, CallProvider, CallState, MeetingRefusal};

use crate::support::{BOUND_JID, DOCKER_CONFIG_JS, ENDPOINT, Harness, MEETING_URL, ROOM_JID};

#[test]
fn a_join_with_a_password_sends_it_in_the_muc_join_presence() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider
        .join_meeting_with_password(MEETING_URL, "s3cret")
        .unwrap();
    let mut link = h.accept_link();

    let presence = link.up_to_muc_join(&h);

    let password = presence
        .child("x")
        .and_then(|x| x.child("password"))
        .map(|p| p.text.as_str());
    assert_eq!(password, Some("s3cret"));
}

/// The locked room as Prosody guards it: the right password joins, any other is `not-authorized`.
fn answer_locked_room(link: &mut crate::support::ServerLink, h: &Harness, room_password: &str) {
    link.login(h);
    link.conference(h, true);
    let join = link.expect_where(h, "presence", |e| e.a("type").is_empty());
    let sent = join
        .child("x")
        .and_then(|x| x.child("password"))
        .map(|p| p.text.clone());
    if sent.as_deref() == Some(room_password) {
        link.send(&format!(
            r#"<presence xmlns="jabber:client" from="{ROOM_JID}/{ENDPOINT}" to="{BOUND_JID}"><x xmlns="http://jabber.org/protocol/muc#user"><item affiliation="none" role="participant"/><status code="110"/></x></presence>"#
        ));
    } else {
        link.send(&format!(
            r#"<presence xmlns="jabber:client" type="error" from="{ROOM_JID}/{ENDPOINT}" to="{BOUND_JID}"><error type="auth"><not-authorized xmlns="urn:ietf:params:xml:ns:xmpp-stanzas"/></error></presence>"#
        ));
    }
}

fn refusals_until_ended(h: &mut Harness) -> Vec<MeetingRefusal> {
    h.events_until(|e| matches!(e, CallEvent::State(CallState::Ended)))
        .into_iter()
        .filter_map(|e| match e {
            CallEvent::Refused(refusal) => Some(refusal),
            _ => None,
        })
        .collect()
}

#[test]
fn the_right_password_joins_a_locked_room_and_the_call_connects() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider
        .join_meeting_with_password(MEETING_URL, "s3cret")
        .unwrap();
    let mut link = h.accept_link();
    answer_locked_room(&mut link, &h, "s3cret");

    link.send(crate::support::SESSION_INITIATE);
    let accept = link.expect_where(&h, "iq", |e| {
        e.child("jingle")
            .is_some_and(|j| j.a("action") == "session-accept")
    });
    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="result" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="{}"/>"#,
        accept.a("id")
    ));

    h.events_until(|e| matches!(e, CallEvent::State(CallState::Connected)));
    assert_eq!(h.provider.call_state(), Some(CallState::Connected));
}

#[test]
fn a_wrong_password_is_refused_as_password_required_again() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    answer_locked_room(&mut link, &h, "s3cret");
    assert_eq!(
        refusals_until_ended(&mut h),
        vec![MeetingRefusal::PasswordRequired]
    );

    h.provider
        .join_meeting_with_password(MEETING_URL, "typo")
        .unwrap();
    let mut link = h.accept_link();
    answer_locked_room(&mut link, &h, "s3cret");

    assert_eq!(
        refusals_until_ended(&mut h),
        vec![MeetingRefusal::PasswordRequired]
    );
}
