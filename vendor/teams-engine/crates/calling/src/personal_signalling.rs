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

/// One link of the **Call** that a `cpconv` answer names (`leave`, `mute`,
/// `updateEndpointState`), routed through Skype flightproxy. The answer's `links` name the
/// **Call**'s own `conv` id; the chat's `19:` id is not one. `None` when the answer has no such
/// link or it points somewhere other than a Skype `conv` host.
pub fn call_link(answer: &serde_json::Value, name: &str) -> Option<String> {
    find_link(answer, name, 0).and_then(|url| routed_url(&url))
}

fn find_link(value: &serde_json::Value, name: &str, depth: usize) -> Option<String> {
    if depth > 4 {
        return None;
    }
    let object = value.as_object()?;
    if let Some(url) = object
        .get("links")
        .and_then(|links| links.get(name))
        .and_then(serde_json::Value::as_str)
    {
        return Some(url.to_owned());
    }
    object
        .values()
        .find_map(|child| find_link(child, name, depth + 1))
}

/// A Skype `conv` backend link (`https://conv-….conv.skype.com/conv/…`) goes through
/// flightproxy, as the page reaches it; a link already on flightproxy stays as it is.
pub fn routed_url(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok().filter(|parsed| {
        parsed.scheme() == "https"
            && parsed.username().is_empty()
            && parsed.password().is_none()
            && parsed.port().is_none()
    })?;
    let host = parsed.host_str()?;
    let path = &parsed[url::Position::BeforePath..];
    if host == "api.flightproxy.skype.com" {
        let rest = path.strip_prefix("/api/v2/cp/")?;
        let backend = rest.split('/').next()?;
        return (is_conv_host(backend) && rest[backend.len()..].starts_with("/conv/"))
            .then(|| url.to_owned());
    }
    (is_conv_host(host) && path.starts_with("/conv/"))
        .then(|| format!("{PERSONAL_FLIGHTPROXY_CP}/{host}{path}"))
}

/// `conv.skype.com` or one of its regional backends such as `conv-euno-06-prod-aks.conv.skype.com`.
pub fn is_conv_host(host: &str) -> bool {
    let plain = host.bytes().all(|byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'.' || byte == b'-'
    });
    plain
        && !host.starts_with('.')
        && !host.contains("..")
        && (host == "conv.skype.com" || host.ends_with(".conv.skype.com"))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cpconv_answer_names_the_calls_own_leave_through_flightproxy() {
        let answer = serde_json::json!({
            "state": {"isMultiParty": false},
            "links": {"leave": "https://conv-euno-06-prod-aks.conv.skype.com/conv/CALL-1/leave"}
        });
        assert_eq!(
            call_link(&answer, "leave").as_deref(),
            Some(
                "https://api.flightproxy.skype.com/api/v2/cp/conv-euno-06-prod-aks.conv.skype.com/conv/CALL-1/leave"
            )
        );
        let nested = serde_json::json!({"conversation": {"links": {"leave":
            "https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/CALL-2/leave"}}});
        assert_eq!(
            call_link(&nested, "leave").as_deref(),
            Some("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/CALL-2/leave")
        );
        assert_eq!(call_link(&serde_json::json!({}), "leave"), None);
    }

    #[test]
    fn only_skype_conv_links_are_routed() {
        for refused in [
            "https://evil.example/conv/1/leave",
            "https://conv.skype.com.evil.example/conv/1/leave",
            "http://conv.skype.com/conv/1/leave",
            "https://a@conv.skype.com/conv/1/leave",
            "https://cc.skype.com/cc/v1/1/leave",
            "https://api.flightproxy.skype.com/api/v2/cp/evil.example/conv/1/leave",
            "https://api.flightproxy.teams.microsoft.com/api/v2/epconv",
        ] {
            assert_eq!(routed_url(refused), None, "{refused}");
        }
    }
}
