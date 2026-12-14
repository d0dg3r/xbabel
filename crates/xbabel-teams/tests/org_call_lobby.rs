//! Lobby on the chip, admit from the **Hub** (call-end-and-signaling 06).

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallCommand, CallEvent, CallProvider, Participant};
use xbabel_teams::org_call::{
    FakeOrgCallTransport, TeamsOrgLibraryCall, map_call_update, to_calling_command,
};
use xbabel_teams::teams_engine::calling::{self, CallUpdate, RosterEntry};

fn member(mri: &str, name: &str, in_lobby: bool) -> RosterEntry {
    RosterEntry {
        mri: mri.into(),
        display_name: name.into(),
        in_lobby,
        ..RosterEntry::default()
    }
}

fn person(mri: &str, name: &str) -> Participant {
    Participant {
        id: mri.into(),
        display_name: name.into(),
        email: None,
    }
}

#[test]
fn a_roster_member_in_the_lobby_waits_and_gets_no_tile() {
    let events = map_call_update(CallUpdate::Roster(vec![
        member("8:orgid:ada", "Ada", false),
        member("8:orgid:bo", "Bo", true),
    ]));

    let Some(CallEvent::Media(surface)) = events.first() else {
        panic!("first event is the media surface: {events:?}");
    };
    let tiles: Vec<&str> = surface
        .tiles
        .iter()
        .map(|tile| tile.participant.id.as_str())
        .collect();
    assert_eq!(tiles, ["8:orgid:ada"]);
    assert_eq!(
        events.get(1),
        Some(&CallEvent::Lobby(vec![person("8:orgid:bo", "Bo")]))
    );
}

#[test]
fn an_empty_lobby_is_reported_so_the_hub_clears_its_waiting_marks() {
    let events = map_call_update(CallUpdate::Roster(vec![member(
        "8:orgid:ada",
        "Ada",
        false,
    )]));

    assert_eq!(events.get(1), Some(&CallEvent::Lobby(Vec::new())));
}

#[test]
fn admit_and_admit_all_map_to_the_engine_commands() {
    assert_eq!(
        to_calling_command(&CallCommand::Admit {
            participant_id: "8:orgid:bo".into()
        }),
        Some(calling::CallCommand::Admit {
            mri: "8:orgid:bo".into()
        })
    );
    assert_eq!(
        to_calling_command(&CallCommand::AdmitAll),
        Some(calling::CallCommand::AdmitAll)
    );
}

#[test]
fn the_library_call_hands_admit_to_its_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);

    call.dispatch_call_command(CallCommand::Admit {
        participant_id: "8:orgid:bo".into(),
    })
    .expect("admit one");
    call.dispatch_call_command(CallCommand::AdmitAll)
        .expect("admit all");

    assert_eq!(*log.borrow(), ["admit:8:orgid:bo", "admit-all"]);
}
