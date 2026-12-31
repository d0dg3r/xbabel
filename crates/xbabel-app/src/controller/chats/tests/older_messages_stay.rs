//! Loaded older messages survive a reload of the open **Conversation**
//! (hub-upstream-ui-ports ticket 19).

use super::open_actions_background::{ADA, BOB, Held, hub_with_ada_open, org};
use crate::controller::{HubController, MessageActionKind};
use std::rc::Rc;
use xbabel_core::{ChatActionOutcome, ChatLine, ProviderError};

fn lines(ids: std::ops::Range<usize>) -> Vec<ChatLine> {
    let line = |id: usize| ChatLine::plain(format!("m-{id}"), "hi").with_from_self(true);
    ids.map(line).collect()
}

/// The latest page lands again.
fn reload(hub: &mut HubController, held: &Held, page: Vec<ChatLine>) {
    hub.begin_open_history(&org(), ADA);
    let mut finished = held.finished_loads.borrow_mut();
    finished.push_back((ADA.to_string(), Ok(page)));
    drop(finished);
    hub.poll_open_history();
}

fn load_older(hub: &mut HubController, held: &Held, page: Vec<ChatLine>) {
    hub.load_older_open_lines().expect("older starts");
    held.release_last(Ok(ChatActionOutcome::Older(page)));
    hub.poll_chat_actions();
}

/// Ada's messages 20 to 29, and 10 to 19 loaded as older ones.
fn hub_with_older() -> (HubController, Rc<Held>) {
    let (mut hub, held) = hub_with_ada_open();
    reload(&mut hub, &held, lines(20..30));
    load_older(&mut hub, &held, lines(10..20));
    assert_eq!(shown(&hub), ids(10..30));
    (hub, held)
}

fn shown(hub: &HubController) -> Vec<String> {
    let open = hub.open_thread().expect("open");
    open.lines.iter().map(|line| line.id.clone()).collect()
}

fn ids(ids: std::ops::Range<usize>) -> Vec<String> {
    ids.map(|id| format!("m-{id}")).collect()
}

#[test]
fn a_reload_keeps_the_older_messages() {
    let (mut hub, held) = hub_with_older();
    reload(&mut hub, &held, lines(20..30));
    assert_eq!(shown(&hub), ids(10..30));
    // The window moved on: what left it at the top is still there.
    reload(&mut hub, &held, lines(25..35));
    assert_eq!(shown(&hub), ids(10..35));
}

#[test]
fn a_message_missing_in_the_range_of_the_page_is_gone_and_older_ones_stay() {
    let (mut hub, held) = hub_with_older();
    // 24 is gone, so the page reaches one message further back.
    let mut page = lines(19..30);
    page.retain(|line| line.id != "m-24");
    reload(&mut hub, &held, page);
    let mut expected = ids(10..30);
    expected.retain(|id| id != "m-24");
    assert_eq!(shown(&hub), expected);
}

#[test]
fn a_message_deleted_for_good_is_gone_from_the_older_ones() {
    let (mut hub, held) = hub_with_older();
    hub.drop_held_line(&org(), ADA, "m-12");
    reload(&mut hub, &held, lines(20..30));
    let mut expected = ids(10..30);
    expected.retain(|id| id != "m-12");
    assert_eq!(shown(&hub), expected);
}

#[test]
fn a_deletion_of_an_older_message_goes_through_the_action_and_stays_through_the_reload() {
    let (mut hub, held) = hub_with_older();
    hub.run_open_message_action("m-12", MessageActionKind::Delete)
        .expect("delete starts");
    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();
    reload(&mut hub, &held, lines(20..30));
    let open = hub.open_thread().expect("open");
    assert_eq!(open.lines.len(), 20);
    let deleted = open.lines.iter().find(|line| line.id == "m-12");
    assert!(deleted.expect("its mark stays in its place").deleted);
}

#[test]
fn an_edit_of_an_older_message_shows_after_the_reload() {
    let (mut hub, held) = hub_with_older();
    hub.edit_open_message(ADA, "m-12", "hello").expect("edit");
    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();
    reload(&mut hub, &held, lines(20..30));
    let open = hub.open_thread().expect("open");
    assert_eq!(
        (open.lines.len(), open.lines[2].body.as_str()),
        (20, "hello")
    );
}

#[test]
fn older_messages_are_there_after_another_conversation_was_open() {
    let (mut hub, held) = hub_with_older();
    hub.open_account_conversation(&org(), BOB).expect("open");
    hub.open_account_conversation(&org(), ADA).expect("open");
    reload(&mut hub, &held, lines(20..30));
    assert_eq!(shown(&hub), ids(10..30));
}

#[test]
fn an_older_page_that_lands_after_the_user_left_is_kept() {
    let (mut hub, held) = hub_with_ada_open();
    reload(&mut hub, &held, lines(20..30));
    hub.load_older_open_lines().expect("older starts");
    hub.open_account_conversation(&org(), BOB).expect("open");
    held.release_action(0, Ok(ChatActionOutcome::Older(lines(10..20))));
    hub.poll_chat_actions();
    hub.open_account_conversation(&org(), ADA).expect("open");
    assert_eq!(shown(&hub), ids(10..30));
}

#[test]
fn a_page_that_no_longer_reaches_the_held_messages_starts_over() {
    let (mut hub, held) = hub_with_older();
    reload(&mut hub, &held, lines(50..60));
    assert_eq!(shown(&hub), ids(50..60), "no hole that nobody sees");
}

#[test]
fn a_failed_reload_leaves_everything() {
    let (mut hub, held) = hub_with_older();
    hub.begin_open_history(&org(), ADA);
    let failed = Err(ProviderError::new("offline"));
    let mut finished = held.finished_loads.borrow_mut();
    finished.push_back((ADA.to_string(), failed));
    drop(finished);
    hub.poll_open_history();
    assert_eq!(shown(&hub), ids(10..30));
}
