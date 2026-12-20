//! **Hold** on a connected Teams Org 1:1 **Call** (teams-org-call-surfaces 01).

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallCommand, CallEvent, CallProvider};
use xbabel_teams::org_call::{
    FakeOrgCallTransport, TeamsOrgLibraryCall, map_call_update, to_calling_command,
};
use xbabel_teams::teams_engine::calling::{self, CallUpdate};

#[test]
fn hold_on_maps_to_the_engine_hold_command() {
    assert_eq!(
        to_calling_command(&CallCommand::Hold(true)),
        Some(calling::CallCommand::Hold(true))
    );
}

#[test]
fn hold_off_maps_to_the_engine_resume_command() {
    assert_eq!(
        to_calling_command(&CallCommand::Hold(false)),
        Some(calling::CallCommand::Hold(false))
    );
}

#[test]
fn the_library_call_hands_hold_on_to_its_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    call.place_call("19:ada").expect("place");

    call.dispatch_call_command(CallCommand::Hold(true))
        .expect("hold");

    assert!(
        log.borrow().iter().any(|line| line == "hold:true"),
        "{:?}",
        log.borrow()
    );
}

#[test]
fn the_library_call_hands_hold_off_to_its_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    call.place_call("19:ada").expect("place");
    call.dispatch_call_command(CallCommand::Hold(true))
        .expect("hold");

    call.dispatch_call_command(CallCommand::Hold(false))
        .expect("resume");

    assert_eq!(log.borrow().last().map(String::as_str), Some("hold:false"));
}

#[test]
fn a_local_engine_hold_becomes_a_hub_hold_event() {
    assert_eq!(
        map_call_update(CallUpdate::Hold(calling::HoldState::Local)),
        vec![CallEvent::Hold(xbabel_core::CallHoldState::Local)]
    );
}

#[test]
fn a_remote_engine_hold_becomes_a_hub_hold_event() {
    assert_eq!(
        map_call_update(CallUpdate::Hold(calling::HoldState::Remote)),
        vec![CallEvent::Hold(xbabel_core::CallHoldState::Remote)]
    );
}

#[test]
fn an_active_engine_hold_becomes_a_hub_hold_event() {
    assert_eq!(
        map_call_update(CallUpdate::Hold(calling::HoldState::Active)),
        vec![CallEvent::Hold(xbabel_core::CallHoldState::Active)]
    );
}
