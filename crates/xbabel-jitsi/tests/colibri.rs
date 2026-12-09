//! What the Provider asks of the bridge channel (ticket jitsi-native-call 07).

use xbabel_jitsi::colibri::receiver_video_constraints;

#[test]
fn receiver_video_constraints_ask_for_every_camera_at_tile_size() {
    let message: serde_json::Value = serde_json::from_str(&receiver_video_constraints()).unwrap();

    assert_eq!(
        message,
        serde_json::json!({
            "colibriClass": "ReceiverVideoConstraints",
            "lastN": -1,
            "defaultConstraints": { "maxHeight": 360 },
        })
    );
}
