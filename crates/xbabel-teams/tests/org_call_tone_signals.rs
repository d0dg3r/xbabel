//! What the Teams Org call mapping tells the **Hub** for its call sounds (ADR-0035):
//! a network blip stays a connected **Call**, a provisional answer rings even with `noRingBack`,
//! and an ended **Call** says how it ended.
//! Drives the real engine and the real mapping.

use std::time::Instant;

use serde_json::json;
use xbabel_core::{CallEndKind, CallEvent, CallProgress, CallState};
use xbabel_teams::org_call::map_call_update;
use xbabel_teams::teams_engine::calling::callee_gate::CalleeGate;
use xbabel_teams::teams_engine::calling::trouter_events::{self, MediaAnswer};
use xbabel_teams::teams_engine::calling::{
    CallSignal, CallState as EngineState, CallUpdate, EndKind, EndReason,
};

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

/// `noRingBack` says the network would play the ringback as early media. The engine never
/// applies a provisional answer's SDP, so no early media reaches the user and the **Hub**
/// plays its own ringback (bug 2026-12-10: a federated callee rang in silence).
#[test]
fn an_engine_provisional_answer_with_no_ring_back_yields_ringing() {
    let answer = provisional_answer(json!({"mediaAnswer": {
        "mediaContent": {"blob": "v=0\r\n"},
        "noRingBack": true
    }}));
    assert_eq!(
        hub_events_for(&answer),
        vec![CallEvent::Progress(CallProgress::Ringing)]
    );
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

/// The engine reads a `progress` callback of an outgoing **Call**.
fn progress_callback(status: &str) -> trouter_events::ProgressStatus {
    let (_, event) = trouter_events::classify(
        "callAgent/abc/1/call/progress/",
        json!({"callProgress": {"status": status}}),
    )
    .expect("progress parses");
    let trouter_events::CallEvent::Progress(status) = event else {
        panic!("not a progress callback");
    };
    status
}

#[test]
fn a_ringing_progress_after_a_no_ring_back_answer_yields_ringing() {
    let answer = provisional_answer(json!({"mediaAnswer": {
        "mediaContent": {"blob": "v=0\r\n"},
        "noRingBack": true
    }}));
    let progress = [
        answer.ring_progress(),
        trouter_events::outgoing_progress(&progress_callback("ringing")),
    ];
    let events: Vec<CallEvent> = progress
        .into_iter()
        .flatten()
        .map(CallUpdate::Progress)
        .flat_map(map_call_update)
        .collect();
    assert_eq!(
        events,
        vec![
            CallEvent::Progress(CallProgress::Ringing),
            CallEvent::Progress(CallProgress::Ringing)
        ]
    );
}

/// An Org call to a consumer (`8:live:`) callee: Teams answers from a mixer at once and
/// only then invites the callee, who rings until joining the roster (live 2026-12-10).
#[test]
fn a_mixer_acceptance_while_the_callee_is_still_invited_yields_ringing() {
    let mut gate = CalleeGate::new(1);
    let events: Vec<CallEvent> = gate
        .mixer_accepted()
        .map(CallUpdate::Progress)
        .into_iter()
        .flat_map(map_call_update)
        .collect();
    assert_eq!(events, vec![CallEvent::Progress(CallProgress::Ringing)]);
}

/// What the Teams Org call mapping sends the **Hub** when the engine ends a **Call** for `reason`.
fn hub_events_for_end(reason: EndReason) -> Vec<CallEvent> {
    map_call_update(CallUpdate::State(EngineState::Ended { reason }))
}

#[test]
fn each_remote_engine_end_kind_reaches_the_hub_as_its_call_end_kind() {
    let kinds = [
        (EndKind::Normal, CallEndKind::Normal),
        (EndKind::Cancelled, CallEndKind::Cancelled),
        (EndKind::Declined, CallEndKind::Declined),
        (EndKind::NoAnswer, CallEndKind::NoAnswer),
        (EndKind::Unavailable, CallEndKind::Unavailable),
        (EndKind::AnsweredElsewhere, CallEndKind::AnsweredElsewhere),
        (EndKind::Forwarded, CallEndKind::Forwarded),
        (EndKind::MediaError, CallEndKind::MediaError),
        (EndKind::RoomClosed, CallEndKind::RoomClosed),
        (EndKind::Removed, CallEndKind::Removed),
        (EndKind::Other, CallEndKind::Other),
    ];
    for (engine, hub) in kinds {
        assert_eq!(
            hub_events_for_end(EndReason::Remote(engine)),
            vec![CallEvent::EndKind(hub), CallEvent::State(CallState::Ended)],
            "engine {engine:?}"
        );
    }
}

#[test]
fn a_join_that_fails_at_the_door_reaches_the_hub_with_its_reason() {
    use xbabel_core::call_messages as codes;
    let doors = [
        (
            EndKind::DeniedFromLobby,
            codes::DENIED_FROM_LOBBY,
            CallEndKind::Declined,
        ),
        (
            EndKind::LobbyTimedOut,
            codes::LOBBY_TIMED_OUT,
            CallEndKind::NoAnswer,
        ),
        (
            EndKind::MeetingFull,
            codes::MEETING_FULL,
            CallEndKind::Unavailable,
        ),
        (
            EndKind::LobbyFull,
            codes::LOBBY_FULL,
            CallEndKind::Unavailable,
        ),
    ];
    for (engine, code, hub) in doors {
        assert_eq!(
            hub_events_for_end(EndReason::Remote(engine)),
            vec![
                CallEvent::Failed(code.into()),
                CallEvent::EndKind(hub),
                CallEvent::State(CallState::Ended)
            ],
            "engine {engine:?}"
        );
    }
}

#[test]
fn an_engine_local_hangup_reaches_the_hub_as_a_normal_end() {
    assert_eq!(
        hub_events_for_end(EndReason::LocalHangup),
        vec![
            CallEvent::EndKind(CallEndKind::Normal),
            CallEvent::State(CallState::Ended)
        ]
    );
}

#[test]
fn an_engine_cancel_before_connecting_reaches_the_hub_as_cancelled() {
    let cancelled = EngineState::Connecting.next(CallSignal::LocalLeave, Instant::now());
    assert_eq!(
        map_call_update(CallUpdate::State(cancelled)),
        vec![
            CallEvent::EndKind(CallEndKind::Cancelled),
            CallEvent::State(CallState::Ended)
        ]
    );
}

#[test]
fn an_engine_drop_of_a_connected_call_reaches_the_hub_as_a_media_error() {
    let now = Instant::now();
    let connected = EngineState::Connecting.next(CallSignal::MediaConnected, now);
    let dropped = connected.next(CallSignal::MediaFailed, now);
    assert_eq!(
        map_call_update(CallUpdate::State(dropped)),
        vec![
            CallEvent::EndKind(CallEndKind::MediaError),
            CallEvent::State(CallState::Ended)
        ]
    );
}

#[test]
fn an_engine_failure_keeps_its_message_and_reaches_the_hub_as_other() {
    assert_eq!(
        hub_events_for_end(EndReason::Failed("boom".into())),
        vec![
            CallEvent::Failed("boom".into()),
            CallEvent::EndKind(CallEndKind::Other),
            CallEvent::State(CallState::Ended)
        ]
    );
}
