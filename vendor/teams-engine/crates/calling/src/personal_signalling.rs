//! Personal 1:1 signalling on the Skype flightproxy `conv` and `cc` routes.
//! Org calling stays on [`crate::signaling::EPCONV_URL`]. This module does not post there.

/// Skype flightproxy prefix captured for Personal call setup.
pub const PERSONAL_FLIGHTPROXY_CP: &str = "https://api.flightproxy.skype.com/api/v2/cp";

/// Outbound Personal signalling URLs for one Conversation: endpoint state, then call-control.
pub fn outbound_signalling_urls(conversation_id: &str) -> [String; 3] {
    let conversation = encode_path_segment(conversation_id);
    [
        format!("{PERSONAL_FLIGHTPROXY_CP}/conv.skype.com/conv/{conversation}/updateEndpointState"),
        format!("{PERSONAL_FLIGHTPROXY_CP}/cc.skype.com/cc/v1/incoming"),
        format!("{PERSONAL_FLIGHTPROXY_CP}/cc.skype.com/cc/v1/forked"),
    ]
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
