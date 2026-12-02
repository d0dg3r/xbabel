//! Org Call from Conversation via library CallProvider + fake calling transport.
//! No browser, no real media, no tokens on disk.

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{AccountId, CallProvider, CallState, ProviderError};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

#[test]
fn places_one_to_one_org_call_from_conversation_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);

    call.place_call("19:ada_me@unq.gbl.spaces")
        .expect("1:1 Org Call should place on fake transport");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(
        log.borrow().as_slice(),
        &["place:19:ada_me@unq.gbl.spaces".to_string()]
    );
}

#[test]
fn places_group_org_call_from_conversation_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);

    call.place_call("19:group_thread@thread.v2")
        .expect("group Org Call should place on fake transport");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(
        log.borrow().as_slice(),
        &["place:19:group_thread@thread.v2".to_string()]
    );
}

#[test]
fn answers_mutes_and_hangs_up_an_incoming_org_call() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();

    assert_eq!(call.call_state(), Some(CallState::RingingIncoming));
    call.answer().expect("answer");
    assert_eq!(call.call_state(), Some(CallState::Connected));
    call.set_muted(true).expect("mute");
    assert!(call.muted());
    call.hangup().expect("hangup");
    assert_eq!(call.call_state(), Some(CallState::Ended));
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "answer".to_string(),
            "mute:true".to_string(),
            "hangup".to_string()
        ]
    );
}

#[test]
fn rejecting_incoming_org_call_ends_without_connect() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();

    call.reject().expect("reject");

    assert_eq!(call.call_state(), Some(CallState::Ended));
    assert_eq!(log.borrow().as_slice(), &["reject".to_string()]);
}

#[test]
fn place_while_connected_refuses_second_call_on_same_account() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.place_call("19:ada_me@unq.gbl.spaces").expect("first");

    let err = call
        .place_call("19:group_thread@thread.v2")
        .expect_err("second place on the same Account must fail");

    assert_eq!(
        err,
        ProviderError::new("bereits ein aktiver Call auf diesem Konto")
    );
    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(
        log.borrow().as_slice(),
        &["place:19:ada_me@unq.gbl.spaces".to_string()]
    );
}
