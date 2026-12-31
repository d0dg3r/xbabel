//! The mark Teams puts on a message a rule stopped or warns about (`properties.policyViolation`,
//! an object or its JSON text).

use serde_json::Value;
use xbabel_core::{PolicyMark, PolicyRule};

const BLOCKED: u64 = 1;
const WARNING: u64 = 2;

/// The mark of `message`, for its sender (`own`) or for somebody else.
pub(super) fn policy_mark(message: &Value, own: bool) -> Option<PolicyMark> {
    let found = &message["properties"]["policyViolation"];
    let found = match found.as_str() {
        Some(text) => serde_json::from_str(text).ok()?,
        None => found.clone(),
    };
    let blocked = match found["state"].as_u64()? {
        BLOCKED => true,
        WARNING => false,
        _ => return None,
    };
    let kind = found["violationType"].as_str().map(str::to_lowercase);
    let rule = match (kind.as_deref(), blocked) {
        (Some("zap"), true) => PolicyRule::HarmfulContent,
        (Some("wft"), true) => PolicyRule::FileType,
        (Some("mu"), false) => PolicyRule::HarmfulLink,
        (Some("pd"), false) => PolicyRule::Phishing,
        (None | Some("zap" | "dlp" | "cc" | "wft" | "mu" | "pd"), _) => PolicyRule::Organization,
        _ => return None,
    };
    // Teams tells only the sender that the organisation flagged a message without blocking it.
    let shown = own || blocked || rule != PolicyRule::Organization;
    shown.then_some(PolicyMark { rule, blocked })
}
