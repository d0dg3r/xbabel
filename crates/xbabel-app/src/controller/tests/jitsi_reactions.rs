//! Reactions others send in a Jitsi meeting, shown next to the sender for a short time
//! (ticket jitsi-native-call 09). The **Hub** never sends one.

use super::jitsi_participants::{connected_jitsi_call, report_tiles};
use super::*;
use xbabel_core::{CallEvent, CallReaction};

fn react(hub: &mut HubController, participant_id: &str, reactions: Vec<CallReaction>) {
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::Reactions {
            participant_id: participant_id.into(),
            reactions,
        },
    );
}

fn row_reactions(hub: &HubController) -> Vec<(String, Option<CallReaction>)> {
    hub.active_call_participant_rows()
        .into_iter()
        .map(|row| (row.participant.display_name, row.reaction))
        .collect()
}

#[test]
fn a_reaction_shows_next_to_the_participant_who_sent_it() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser"), ("c9d8e7f6", "Grace")]);

    react(&mut hub, "c9d8e7f6", vec![CallReaction::Clap]);

    assert_eq!(
        row_reactions(&hub),
        vec![
            ("Browser".to_string(), None),
            ("Grace".to_string(), Some(CallReaction::Clap)),
        ]
    );
}

#[test]
fn a_shown_reaction_clears_a_few_seconds_after_it_arrived() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser")]);
    react(&mut hub, "b7c41d02", vec![CallReaction::RaisedHand]);

    hub.expire_call_reactions(1_000);
    hub.expire_call_reactions(1_003);
    let shown = row_reactions(&hub);
    hub.expire_call_reactions(1_004);

    assert_eq!(
        (shown, row_reactions(&hub)),
        (
            vec![("Browser".to_string(), Some(CallReaction::RaisedHand))],
            vec![("Browser".to_string(), None)],
        )
    );
}

#[test]
fn the_call_stage_tile_carries_the_reaction_of_its_participant() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser"), ("c9d8e7f6", "Grace")]);

    react(
        &mut hub,
        "b7c41d02",
        vec![CallReaction::Like, CallReaction::Love],
    );

    let tiles: Vec<(String, Option<CallReaction>)> = hub
        .call_stage_view_model()
        .expect("stage")
        .remote_tiles
        .into_iter()
        .map(|t| (t.participant_id, t.reaction))
        .collect();
    assert_eq!(
        tiles,
        vec![
            ("b7c41d02".to_string(), Some(CallReaction::Love)),
            ("c9d8e7f6".to_string(), None),
        ]
    );
}

#[test]
fn the_next_jitsi_call_starts_without_the_last_calls_reactions() {
    let mut hub = connected_jitsi_call();
    report_tiles(&mut hub, &[("b7c41d02", "Browser")]);
    react(&mut hub, "b7c41d02", vec![CallReaction::RaisedHand]);
    hub.apply_call_event(jitsi_hub_account_id(), CallEvent::State(CallState::Ended));
    hub.join_event_meeting("standup", 12)
        .expect("second Jitsi Call");
    hub.apply_call_event(
        jitsi_hub_account_id(),
        CallEvent::State(CallState::Connected),
    );

    report_tiles(&mut hub, &[("b7c41d02", "Browser")]);

    assert_eq!(row_reactions(&hub), vec![("Browser".to_string(), None)]);
}
