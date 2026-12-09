//! The bridge channel's dominant speaker on the meeting's **Participant**s (ticket
//! jitsi-native-call 07). The bridge needs live DTLS, so its messages are fed in directly.

use xbabel_jitsi::roster::Roster;
use xbabel_jitsi::xml::Elem;

const ROOM: &str = "xbabeltest@muc.meet.jitsi";

fn roster_with_browser() -> Roster {
    let mut roster = Roster::new(ROOM, "5f3a9c1e");
    let presence = Elem::parse(&format!(
        r#"<presence xmlns="jabber:client" from="{ROOM}/b7c41d02"><nick xmlns="http://jabber.org/protocol/nick">Browser</nick></presence>"#
    ))
    .unwrap();
    roster.on_presence(&presence);
    roster
}

#[test]
fn the_dominant_speaker_event_marks_that_participant() {
    let mut roster = roster_with_browser();

    let changed = roster.on_bridge(&serde_json::json!({
        "colibriClass": "DominantSpeakerEndpointChangeEvent",
        "dominantSpeakerEndpoint": "b7c41d02",
        "previousSpeakers": [],
    }));

    assert!(changed);
    assert_eq!(roster.marks().dominant_speaker.as_deref(), Some("b7c41d02"));
}
