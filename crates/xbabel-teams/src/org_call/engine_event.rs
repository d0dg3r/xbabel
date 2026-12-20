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
