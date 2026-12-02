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
fn answers_an_incoming_org_call() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();

    assert_eq!(call.call_state(), Some(CallState::RingingIncoming));
    call.answer().expect("answer");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(log.borrow().as_slice(), &["answer".to_string()]);
}

#[test]
fn mutes_a_connected_org_call() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();
    call.answer().expect("answer");

    call.set_muted(true).expect("mute");

    assert!(call.muted());
    assert_eq!(
        log.borrow().as_slice(),
        &["answer".to_string(), "mute:true".to_string()]
    );
}

#[test]
fn hangs_up_a_connected_org_call() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    call.ring_incoming();
    call.answer().expect("answer");

    call.hangup().expect("hangup");

    assert_eq!(call.call_state(), Some(CallState::Ended));
    assert_eq!(
        log.borrow().as_slice(),
        &["answer".to_string(), "hangup".to_string()]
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


#[test]
fn joins_scheduled_org_teams_meeting_as_call_via_fake_transport() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport);
    let url = "https://teams.microsoft.com/l/meetup-join/org-room";

    call.join_meeting(url)
        .expect("Org scheduled meeting joins as a Call");

    assert_eq!(call.call_state(), Some(CallState::Connected));
    assert_eq!(
        log.borrow().as_slice(),
        &[format!("join:{url}")]
    );
}

#[test]
fn connected_org_call_exposes_tiles_and_shared_screen_without_real_media() {
    use xbabel_core::{CallTile, CallScreenShare, Participant};

    let log = Rc::new(RefCell::new(Vec::new()));
    let transport = FakeOrgCallTransport::recording(Rc::clone(&log));
    let mut call = TeamsOrgLibraryCall::connected(AccountId("teams-org".into()), transport)
        .with_media_fixture(
            vec![CallTile {
                participant: Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                },
            }],
            Some(CallScreenShare {
                participant: Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: None,
                },
            }),
        );

    call.place_call("19:ada_me@unq.gbl.spaces")
        .expect("place");

    let media = call
        .call_media()
        .expect("connected Call exposes Hub media surface");
    assert_eq!(media.tiles.len(), 1);
    assert_eq!(media.tiles[0].participant.display_name, "Ada");
    assert_eq!(
        media
            .shared_screen
            .as_ref()
            .map(|share| share.participant.display_name.as_str()),
        Some("Ada")
    );
    assert_eq!(call.call_state(), Some(CallState::Connected));
}
