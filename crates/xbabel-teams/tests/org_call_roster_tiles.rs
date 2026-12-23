//! Which roster members the **Hub** shows as **Participant** tiles of a Teams Org **Call**.
//! Drives the real engine roster and the real mapping.

use serde_json::json;
use xbabel_core::CallEvent;
use xbabel_teams::org_call::map_call_update;
use xbabel_teams::teams_engine::calling::CallUpdate;
use xbabel_teams::teams_engine::calling::roster::Roster;

fn in_call(name: &str) -> serde_json::Value {
    json!({"version": 1, "state": "active", "details": {"displayName": name},
        "endpoints": {"ep": {"call": {"mediaStreams": []}}}})
}

/// A 1:1 **Call** whose mixer also lists a nameless service bot (`28:` MRI) shows two tiles,
/// not a third tile with a "?" monogram.
#[test]
fn a_one_to_one_call_shows_no_tile_for_a_nameless_bot_in_the_roster() {
    let mut roster = Roster::default();
    roster.apply(&json!({"sequenceNumber": 1, "participants": {
        "8:orgid:00000000-0000-0000-0000-00000000000a": in_call("Ana"),
        "8:orgid:00000000-0000-0000-0000-00000000000b": in_call("Bo"),
        "28:00000000-0000-0000-0000-00000000000c": {"version": 1, "state": "active",
            "details": {}, "endpoints": {"ep": {"call": {"mediaStreams": []}}}},
    }}));
    assert_eq!(roster.entries().len(), 3, "the engine keeps the bot");

    let events = map_call_update(CallUpdate::Roster(roster.entries()));
    let [CallEvent::Media(surface), CallEvent::Lobby(waiting)] = events.as_slice() else {
        panic!("the media surface and the lobby, got {events:?}");
    };
    let names: Vec<&str> = surface
        .tiles
        .iter()
        .map(|tile| tile.participant.display_name.as_str())
        .collect();
    assert_eq!(names, ["Ana", "Bo"]);
    assert!(waiting.is_empty(), "nobody waits: {waiting:?}");
}
