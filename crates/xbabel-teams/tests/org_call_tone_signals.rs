//! What the Teams Org call mapping tells the **Hub** for its call sounds (ADR-0034):
//! a network blip stays a connected **Call**, and a network ringback is no `Ringing`.
//! Drives the real engine and the real mapping.

use std::time::Instant;

use serde_json::json;
use xbabel_core::{CallEvent, CallProgress, CallState};
use xbabel_teams::org_call::map_call_update;
use xbabel_teams::teams_engine::calling::trouter_events::{self, MediaAnswer};
use xbabel_teams::teams_engine::calling::{CallSignal, CallState as EngineState, CallUpdate};

#[test]
fn an_engine_reconnecting_on_a_connected_call_maps_to_connected_and_no_end() {
    let now = Instant::now();
    let connected = EngineState::Connecting.next(CallSignal::MediaConnected, now);
    let reconnecting = connected.next(CallSignal::MediaDisconnected, now);
    assert!(matches!(reconnecting, EngineState::Reconnecting { .. }));
    assert_eq!(
        map_call_update(CallUpdate::State(reconnecting)),
        vec![CallEvent::State(CallState::Connected)]
    );
}

/// The engine reads a provisional `mediaAnswer` callback of an outgoing **Call**.
fn provisional_answer(answer: serde_json::Value) -> MediaAnswer {
    let (_, event) = trouter_events::classify("callAgent/abc/1/call/mediaAnswer/", answer)
        .expect("provisional answer parses");
    let trouter_events::CallEvent::MediaAnswer(answer) = event else {
        panic!("not a media answer");
    };
    answer
}

/// What the Teams Org call mapping sends the **Hub** for that provisional answer.
fn hub_events_for(answer: &MediaAnswer) -> Vec<CallEvent> {
    answer
        .ring_progress()
        .map(CallUpdate::Progress)
        .into_iter()
        .flat_map(map_call_update)
        .collect()
}

/// Characterization: the engine already withholds `Ringing` here, so this is green on arrival.
#[test]
fn an_engine_provisional_answer_with_no_ring_back_yields_no_ringing() {
    let answer = provisional_answer(json!({"mediaAnswer": {
        "mediaContent": {"blob": "v=0\r\n"},
        "noRingBack": true
    }}));
    assert!(!hub_events_for(&answer).contains(&CallEvent::Progress(CallProgress::Ringing)));
}

#[test]
fn an_engine_provisional_answer_without_no_ring_back_yields_ringing() {
    let answer = provisional_answer(json!({"mediaAnswer": {
        "mediaContent": {"blob": "v=0\r\n"}
    }}));
    assert_eq!(
        hub_events_for(&answer),
        vec![CallEvent::Progress(CallProgress::Ringing)]
    );
}
