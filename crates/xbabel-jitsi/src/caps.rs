//! The client capabilities the Provider advertises (disco#info and XEP-0115 caps).
//!
//! The set follows the spike and the lib-jitsi-meet set. `json-encoded-sources` is required:
//! without it Jicofo offers no SCTP bridge channel. Not advertised: `rtp-mid-demux` and E2EE.

use base64::Engine;
use sha1::Digest;

pub const IDENTITY_NAME: &str = "xbabel";
pub const CAPS_NODE: &str = "https://github.com/d0dg3r/xbabel";

pub const FEATURES: &[&str] = &[
    "http://jabber.org/protocol/disco#info",
    "urn:xmpp:jingle:1",
    "urn:xmpp:jingle:apps:rtp:1",
    "urn:xmpp:jingle:transports:ice-udp:1",
    "urn:xmpp:jingle:apps:dtls:0",
    "urn:xmpp:jingle:transports:dtls-sctp:1",
    "urn:xmpp:jingle:apps:rtp:audio",
    "urn:xmpp:jingle:apps:rtp:video",
    "urn:ietf:rfc:4588",
    "http://jitsi.org/tcc",
    "http://jitsi.org/remb",
    "http://jitsi.org/source-name",
    "http://jitsi.org/receive-multiple-video-streams",
    "http://jitsi.org/json-encoded-sources",
    "http://jitsi.org/ssrc-rewriting-1",
    "http://jitsi.org/visitors-1",
    "http://jitsi.org/start-muted-room-metadata",
    "http://jitsi.org/client-requirements-1",
];

/// XEP-0115 `ver`: base64 SHA-1 over identity and sorted features.
pub fn caps_ver() -> String {
    let mut features: Vec<&str> = FEATURES.to_vec();
    features.sort_unstable();
    let mut s = format!("client/web//{IDENTITY_NAME}<");
    for f in features {
        s += f;
        s += "<";
    }
    base64::engine::general_purpose::STANDARD.encode(sha1::Sha1::digest(s.as_bytes()))
}
