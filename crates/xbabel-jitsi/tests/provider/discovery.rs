use xbabel_core::{CallEvent, CallProvider, CallState, MeetingRefusal};

use crate::support::Harness;

#[test]
fn a_url_whose_origin_serves_no_jitsi_config_is_refused_as_unavailable_without_opening_xmpp() {
    let mut h = Harness::new(None);

    h.provider
        .join_meeting("https://example.org/weekly")
        .unwrap();

    let events = h.events_until(|e| matches!(e, CallEvent::State(CallState::Ended)));
    assert!(events.contains(&CallEvent::Refused(MeetingRefusal::Unavailable)));
    assert_eq!(h.provider.call_state(), Some(CallState::Ended));
    assert_eq!(h.xmpp_opens(), 0);
}
