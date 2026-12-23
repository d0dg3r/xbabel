//! An edit still saving or failed in one **Conversation** never reaches another through the
//! shared composer, and stays there to be saved again.

use super::open_actions_background::{ADA, Held, hub_with_ada_open, org};
use super::*;
use crate::controller::MessageActionKind;

const BOB: &str = "19:bob_me@unq.gbl.spaces";

/// Ada's «hi» is being saved as «hello»; the composer holds that text.
fn hub_saving_an_edit() -> (HubController, Rc<Held>) {
    let (mut hub, held) = hub_with_ada_open();
    hub.run_open_message_action("m-1", MessageActionKind::Edit)
        .expect("edit");
    hub.submit_open_composer(ADA, "hello").expect("save starts");
    (hub, held)
}

fn switch_to(hub: &mut HubController, conversation_id: &str) {
    hub.open_account_conversation(&org(), conversation_id)
        .expect("open");
}

#[test]
fn switching_away_from_a_saving_edit_empties_the_composer() {
    let (mut hub, _held) = hub_saving_an_edit();

    switch_to(&mut hub, BOB);

    assert_eq!(
        hub.composer_text_after_switch("hello"),
        Some(String::new())
    );
}

#[test]
fn an_edit_that_fails_while_away_comes_back_in_its_own_conversation() {
    let (mut hub, held) = hub_saving_an_edit();
    switch_to(&mut hub, BOB);
    hub.composer_text_after_switch("hello");

    held.release_last(Err(xbabel_core::ProviderError::new("edit refused")));
    hub.poll_chat_actions();
    switch_to(&mut hub, ADA);

    assert_eq!(
        (
            hub.composer_text_after_switch(""),
            hub.open_composer_bar().is_some()
        ),
        (Some("hello".to_string()), true)
    );
}

#[test]
fn a_failed_edit_left_later_comes_back_as_the_composer_last_held_it() {
    let (mut hub, held) = hub_saving_an_edit();
    held.release_last(Err(xbabel_core::ProviderError::new("edit refused")));
    hub.poll_chat_actions();

    switch_to(&mut hub, BOB);
    let in_bob = hub.composer_text_after_switch("hello again");
    switch_to(&mut hub, ADA);

    assert_eq!(
        (in_bob, hub.composer_text_after_switch("")),
        (Some(String::new()), Some("hello again".to_string()))
    );
}

#[test]
fn an_edit_that_saves_while_away_leaves_nothing_to_come_back() {
    let (mut hub, held) = hub_saving_an_edit();
    switch_to(&mut hub, BOB);
    hub.composer_text_after_switch("hello");

    held.release_last(Ok(xbabel_core::ChatActionOutcome::Done));
    hub.poll_chat_actions();
    switch_to(&mut hub, ADA);

    assert_eq!(
        (
            hub.composer_text_after_switch(""),
            hub.open_composer_bar(),
            hub.take_saved_edit()
        ),
        (None, None, None),
        "nothing to give back, and nothing to clear from another Conversation's draft"
    );
}

#[test]
fn a_returning_edit_waits_for_a_draft_written_elsewhere_to_be_gone() {
    let (mut hub, held) = hub_saving_an_edit();
    switch_to(&mut hub, BOB);
    hub.composer_text_after_switch("hello");
    held.release_last(Err(xbabel_core::ProviderError::new("edit refused")));
    hub.poll_chat_actions();
    switch_to(&mut hub, ADA);

    assert_eq!(
        (
            hub.composer_text_after_switch("a draft"),
            hub.open_composer_bar(),
            hub.composer_text_after_switch("")
        ),
        (None, None, Some("hello".to_string())),
        "an ordinary draft keeps the composer and is not sent as the edit"
    );
}

#[test]
fn a_plain_send_beside_a_still_saving_edit_clears_the_composer() {
    let (mut hub, _held) = hub_saving_an_edit();
    switch_to(&mut hub, BOB);
    hub.composer_text_after_switch("hello");
    switch_to(&mut hub, ADA);
    hub.composer_text_after_switch("a draft");

    hub.submit_open_composer(ADA, "a draft").expect("plain send");

    assert!(
        !hub.composer_keeps_text(),
        "a kept draft would be sent again by the next Enter"
    );
}

#[test]
fn starting_an_edit_again_replaces_the_failed_text_with_an_unsaved_draft() {
    let (mut hub, held) = hub_saving_an_edit();
    held.release_last(Err(xbabel_core::ProviderError::new("edit refused")));
    hub.poll_chat_actions();

    hub.run_open_message_action("m-1", MessageActionKind::Edit)
        .expect("edit again");
    switch_to(&mut hub, BOB);

    assert_eq!(hub.composer_text_after_switch("hello"), None);
}

#[test]
fn a_cancelled_edit_does_not_come_back() {
    let (mut hub, held) = hub_saving_an_edit();
    held.release_last(Err(xbabel_core::ProviderError::new("edit refused")));
    hub.poll_chat_actions();

    hub.cancel_composer_mode();
    switch_to(&mut hub, BOB);
    hub.composer_text_after_switch("a draft");
    switch_to(&mut hub, ADA);

    assert_eq!(hub.composer_text_after_switch(""), None);
}

#[test]
fn the_shell_syncs_the_composer_before_every_frame() {
    let frame = include_str!("../../../frame_probe.rs");
    let bars = include_str!("../../../ui_calendar/message_actions.rs");
    assert!(frame.contains("self.sync_composer(window, cx);"));
    assert!(bars.contains("composer_text_after_switch("));
}
