//! How a placed or connected Teams Org **Call** ends, as the **Hub** hears it (ADR-0034).
//! The **Hub** picks the busy tone or the end tone from the `CallEndKind`.

use super::*;

/// The events an engine `CallState` adds before the **Hub** sees `State(CallState::Ended)`:
/// the failure message of a failed **Call**, then its `CallEndKind`. Any other state adds none.
pub(super) fn end_events(state: &calling::CallState) -> Vec<CallEvent> {
    let calling::CallState::Ended { reason } = state else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let calling::EndReason::Failed(message) = reason {
        out.push(CallEvent::Failed(message.clone()));
    }
    out.push(CallEvent::EndKind(end_kind(reason)));
    out
}

/// The `CallEndKind` of an engine end reason.
fn end_kind(reason: &calling::EndReason) -> CallEndKind {
    match reason {
        calling::EndReason::Remote(kind) => map_end_kind(*kind),
        // The user hung up a connected **Call**.
        calling::EndReason::LocalHangup => CallEndKind::Normal,
        // The user left before the **Call** connected.
        calling::EndReason::Cancelled => CallEndKind::Cancelled,
        // Media failed on a connected **Call**, or it did not come back from reconnecting.
        calling::EndReason::Dropped => CallEndKind::MediaError,
        calling::EndReason::Failed(_) => CallEndKind::Other,
    }
}
