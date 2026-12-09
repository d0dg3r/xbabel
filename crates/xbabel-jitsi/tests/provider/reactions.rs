//! The raised hand from MUC presence (ticket jitsi-native-call 09).

use xbabel_core::{CallEvent, CallProvider, CallReaction};

use crate::support::{DOCKER_CONFIG_JS, Harness, MEETING_URL, ROOM_JID};

const BROWSER: &str = "b7c41d02";

/// A browser **Participant**'s presence, with `jitsi_participant_raisedHand` when the hand is up.
fn browser_presence(hand: Option<&str>) -> String {
    let hand = hand
        .map(|ts| format!("<jitsi_participant_raisedHand>{ts}</jitsi_participant_raisedHand>"))
        .unwrap_or_default();
    format!(
        r#"<presence xmlns="jabber:client" from="{ROOM_JID}/{BROWSER}">{hand}<nick xmlns="http://jabber.org/protocol/nick">Browser</nick></presence>"#
    )
}

#[test]
fn a_raised_hand_in_presence_yields_a_raised_hand_reaction_from_that_participant() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);
    link.send(&browser_presence(None));

    link.send(&browser_presence(Some("1765300000000")));

    let events = h.events_until(|e| matches!(e, CallEvent::Reactions { .. }));
    assert_eq!(
        events
            .iter()
            .find(|e| matches!(e, CallEvent::Reactions { .. })),
        Some(&CallEvent::Reactions {
            participant_id: BROWSER.into(),
            reactions: vec![CallReaction::RaisedHand],
        })
    );
}
