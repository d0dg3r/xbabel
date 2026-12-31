use std::collections::HashMap;

use crate::controller::call_volume::tests::hub_in_org_1_1;
use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant};

fn people(ids: &[&str]) -> CallEvent {
    let tile = |id: &&str| CallTile {
        participant: Participant {
            id: (*id).into(),
            display_name: (*id).into(),
            email: None,
        },
    };
    CallEvent::Media(CallMediaSurface {
        tiles: ids.iter().map(tile).collect(),
        shared_screen: None,
    })
}

fn drawn(tiles: &[(&str, u32)]) -> HashMap<String, u32> {
    let tiles = tiles.iter();
    tiles.map(|(id, width)| ((*id).into(), *width)).collect()
}

#[test]
fn everybody_is_named_with_the_width_drawn_and_only_when_it_changed() {
    let (mut hub, org, log) = hub_in_org_1_1();
    let sent = || {
        let log = log.borrow();
        let widths = log.iter().filter(|line| line.starts_with("tile-widths:"));
        widths.cloned().collect::<Vec<_>>()
    };
    hub.apply_call_event(org.clone(), people(&["bea", "ada"]));
    hub.report_drawn_call_tiles(&drawn(&[("ada", 1200), ("bea", 630)]));
    assert_eq!(sent(), ["tile-widths:ada=1200,bea=640"]);

    // A window that moves by a few pixels asks nothing.
    hub.report_drawn_call_tiles(&drawn(&[("ada", 1196), ("bea", 636)]));
    assert_eq!(sent().len(), 1);

    // The strip is collapsed: nobody is drawn, everybody has a width.
    hub.report_drawn_call_tiles(&HashMap::new());
    assert_eq!(sent()[1], "tile-widths:ada=176,bea=176");

    // Ada left; the screen still remembers her tile.
    hub.apply_call_event(org.clone(), people(&["bea"]));
    hub.report_drawn_call_tiles(&drawn(&[("ada", 1200), ("bea", 640)]));
    assert_eq!(sent()[2], "tile-widths:bea=640");

    hub.hangup_call(&org).expect("hang up");
    hub.report_drawn_call_tiles(&drawn(&[("bea", 640)]));
    assert_eq!(sent().len(), 3);

    // The next **Call** starts without what the last one asked for.
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    hub.apply_call_event(org, people(&["bea"]));
    hub.report_drawn_call_tiles(&drawn(&[("bea", 640)]));
    assert_eq!(sent().len(), 4);
}
