//! Messages the Provider sends on the bridge channel (Colibri over SCTP).

/// Cockpit tiles are at most 640 px wide (`calling::video_frame::PERSON_MAX_WIDTH`): 16:9 at 360.
const TILE_MAX_HEIGHT: u32 = 360;

/// Receive every **Participant**'s camera (`lastN` -1), no larger than a cockpit tile.
pub fn receiver_video_constraints() -> String {
    serde_json::json!({
        "colibriClass": "ReceiverVideoConstraints",
        "lastN": -1,
        "defaultConstraints": { "maxHeight": TILE_MAX_HEIGHT },
    })
    .to_string()
}
