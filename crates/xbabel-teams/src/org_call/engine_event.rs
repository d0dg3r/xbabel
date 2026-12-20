//! How a Teams Org engine event reaches the **Hub** as a **Call** event.

use super::*;

/// The **Hub** `CallEvent` of an engine event. A callback-socket status is diagnostics only.
pub fn hub_call_event(event: calling::EngineEvent) -> Option<CallEvent> {
    match event {
        calling::EngineEvent::Incoming(ring) => Some(CallEvent::IncomingRing(IncomingCallOffer {
            ring_id: ring.ring_id,
            caller: Participant {
                id: ring.caller.mri,
                display_name: ring.caller.display_name,
                email: None,
            },
            conversation_id: ring.thread_id,
            video: ring.video,
            is_group: ring.is_group,
            subject: ring.subject,
        })),
        calling::EngineEvent::RingEnded {
            ring_id,
            kind,
            answered_by,
        } => Some(CallEvent::RingEnded {
            ring_id,
            kind: map_end_kind(kind),
            answered_by,
        }),
        calling::EngineEvent::CallbackSocket(_) => None,
    }
}

/// Map `calling::EngineEvent` into a framework-free `CallEvent`.
pub fn map_engine_event(event: calling::EngineEvent) -> CallEvent {
    hub_call_event(event).expect("Incoming and RingEnded map to Hub events")
}

/// Engine **Hold**, self-**Lobby**, and other updates `map_call_update` does not already name.
pub fn map_remaining_call_update(update: calling::CallUpdate) -> Vec<CallEvent> {
    match update {
        calling::CallUpdate::Hold(state) => vec![CallEvent::Hold(match state {
            calling::HoldState::Active => CallHoldState::Active,
            calling::HoldState::Local => CallHoldState::Local,
            calling::HoldState::Remote => CallHoldState::Remote,
        })],
        calling::CallUpdate::Lobby(waiting) => vec![CallEvent::LobbyWait(waiting)],
        _ => Vec::new(),
    }
}
