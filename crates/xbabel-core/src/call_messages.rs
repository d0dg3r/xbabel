//! Language-neutral codes for Call failures raised by transports.
//!
//! Transports carry a code; the InterfaceLanguage catalog owns the visible sentence.

pub const RING_INACTIVE: &str = "call.ring_inactive";
pub const ALREADY_ACTIVE: &str = "call.already_active";
pub const NO_INCOMING_TO_ANSWER: &str = "call.no_incoming_to_answer";
pub const NO_INCOMING_TO_DECLINE: &str = "call.no_incoming_to_decline";
pub const TRANSPORT_NOT_CONNECTED: &str = "call.transport_not_connected";
