//! A calling Trouter drop or reconnect is diagnostics, not a **Hub** **Call** event.

use xbabel_teams::org_call::hub_call_event;
use xbabel_teams::teams_engine::calling::EngineEvent;
use xbabel_teams::teams_engine::chatsvc::{StatusEvent, StatusKind};

#[test]
fn a_callback_socket_drop_is_not_forwarded_as_a_hub_call_event() {
    let event = EngineEvent::CallbackSocket(StatusEvent {
        kind: StatusKind::Disconnected,
        detail: "closed".into(),
    });
    assert_eq!(hub_call_event(event), None);
}
