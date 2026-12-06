//! Personal 1:1 signalling on the Skype flightproxy `conv` and `cc` routes.
//! Org calling stays on [`crate::signaling::EPCONV_URL`]. This module does not post there.

/// Skype flightproxy prefix captured for Personal call setup.
pub const PERSONAL_FLIGHTPROXY_CP: &str = "https://api.flightproxy.skype.com/api/v2/cp";

/// Personal audio invitation. SDP stays in the page; this body has no blob.
pub const PERSONAL_CPCONV_URL: &str = "https://api.flightproxy.skype.com/api/v2/cpconv";

/// Non-secret keys from the 2026-12-06 `teams.live.com` audio capture.
pub fn audio_invitation() -> serde_json::Value {
    serde_json::json!({
        "callInvitation": {
            "callModalities": ["Audio"],
            "mediaContent": {
                "contentType": "application/sdp-ngc-1.0"
            }
        },
        "conversationRequest": {
            "applicationType": "TFL",
            "suppressDialout": false
        }
    })
}

/// Endpoint state for one Personal conversation, including mute.
pub fn update_endpoint_state_url(conversation_id: &str) -> String {
    let conversation = encode_path_segment(conversation_id);
    format!("{PERSONAL_FLIGHTPROXY_CP}/conv.skype.com/conv/{conversation}/updateEndpointState")
}

/// Outbound Personal signalling URLs for one Conversation: endpoint state, then call-control.
pub fn outbound_signalling_urls(conversation_id: &str) -> [String; 3] {
    [
        update_endpoint_state_url(conversation_id),
        format!("{PERSONAL_FLIGHTPROXY_CP}/cc.skype.com/cc/v1/incoming"),
        format!("{PERSONAL_FLIGHTPROXY_CP}/cc.skype.com/cc/v1/forked"),
    ]
}

/// Answer updates conversation endpoint metadata on Skype flightproxy. Not Org `epconv`.
pub fn update_endpoint_metadata_url(conversation_id: &str) -> String {
    let conversation = encode_path_segment(conversation_id);
    format!("{PERSONAL_FLIGHTPROXY_CP}/conv.skype.com/conv/{conversation}/updateEndpointMetadata")
}

/// Hang-up leaves the Personal conversation on Skype flightproxy. Not Org `epconv`.
pub fn leave_url(conversation_id: &str) -> String {
    let conversation = encode_path_segment(conversation_id);
    format!("{PERSONAL_FLIGHTPROXY_CP}/conv.skype.com/conv/{conversation}/leave")
}

fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}
