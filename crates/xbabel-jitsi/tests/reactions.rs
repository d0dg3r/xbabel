//! Reactions other **Participant**s send on the bridge channel (ticket jitsi-native-call 09).
//! The bridge needs live DTLS, so its messages are fed in directly.

use xbabel_core::{CallEvent, CallReaction};
use xbabel_jitsi::reactions::from_bridge;

#[test]
fn a_reactions_endpoint_message_yields_the_sender_and_its_reactions() {
    let event = from_bridge(&serde_json::json!({
        "colibriClass": "EndpointMessage",
        "from": "b7c41d02",
        "to": "",
        "msgPayload": { "name": "reactions", "reactions": ["clap", "like"], "timestamp": 1 },
    }));

    assert_eq!(
        event,
        Some(CallEvent::Reactions {
            participant_id: "b7c41d02".into(),
            reactions: vec![CallReaction::Clap, CallReaction::Like],
        })
    );
}

#[test]
fn other_endpoint_messages_and_unknown_reaction_ids_are_ignored() {
    let message = |payload: serde_json::Value| {
        from_bridge(&serde_json::json!({
            "colibriClass": "EndpointMessage",
            "from": "b7c41d02",
            "msgPayload": payload,
        }))
    };

    assert_eq!(
        message(serde_json::json!({ "name": "polls", "reactions": ["clap"] })),
        None
    );
    assert_eq!(
        message(serde_json::json!({ "name": "reactions", "reactions": ["confetti"] })),
        None
    );
    assert_eq!(message(serde_json::json!("not an object")), None);
}
