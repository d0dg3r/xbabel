//! Reactions other **Participant**s send on the bridge channel. The **Hub** never sends one.

use xbabel_core::{CallEvent, CallReaction};

/// The bridge `EndpointMessage` payload jitsi-meet sends reactions in.
const REACTIONS: &str = "reactions";

/// A `reactions` `EndpointMessage` as a reaction event for its sender. Any other message, and
/// any reaction id jitsi-meet does not define, is ignored.
pub fn from_bridge(message: &serde_json::Value) -> Option<CallEvent> {
    if message["colibriClass"] != "EndpointMessage" || message["msgPayload"]["name"] != REACTIONS {
        return None;
    }
    let participant_id = message["from"].as_str().filter(|s| !s.is_empty())?;
    let reactions: Vec<CallReaction> = message["msgPayload"]["reactions"]
        .as_array()?
        .iter()
        .filter_map(|id| reaction(id.as_str()?))
        .collect();
    (!reactions.is_empty()).then(|| CallEvent::Reactions {
        participant_id: participant_id.to_string(),
        reactions,
    })
}

fn reaction(id: &str) -> Option<CallReaction> {
    Some(match id {
        "like" => CallReaction::Like,
        "love" => CallReaction::Love,
        "clap" => CallReaction::Clap,
        "laugh" => CallReaction::Laugh,
        "surprised" => CallReaction::Surprised,
        "boo" => CallReaction::Boo,
        "silence" => CallReaction::Silence,
        _ => return None,
    })
}
