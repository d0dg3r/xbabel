//! A join that cannot connect gives up: the XMPP WebSocket open and the login each have a time
//! limit (call-end-and-signaling 04, audit A16).

use crate::support::*;
use xbabel_core::{CallEvent, CallProvider, CallState, MeetingRefusal};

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
fn a_websocket_that_never_opens_is_refused_as_unavailable() {
    let mut h = Harness::hanging_open(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Unavailable]);
}

#[test]
fn a_login_the_server_never_answers_is_refused_as_unavailable() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let _link = h.accept_link();

    assert_eq!(refused(&mut h), vec![MeetingRefusal::Unavailable]);
}
