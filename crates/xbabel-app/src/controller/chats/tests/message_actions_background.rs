//! The message actions of the stream (chat-actions-in-the-hub) through the chat action pair
//! (ADR-0038): composer modes, undo bar and older messages when results land later.

use super::open_actions_background::{ADA, hub_with_ada_open};
use crate::controller::MessageActionKind;
use xbabel_core::{ChatAction, ChatActionOutcome, ChatLine, ProviderError};

#[test]
fn a_failed_edit_keeps_the_edit_mode_and_the_composer_text() {
    let (mut hub, held) = hub_with_ada_open();
    hub.run_open_message_action("m-1", MessageActionKind::Edit)
        .expect("edit");

    hub.submit_open_composer(ADA, "hello").expect("save starts");
    assert!(hub.composer_keeps_text(), "not saved yet");
    held.release_last(Err(ProviderError::new("edit refused")));
    hub.poll_chat_actions();

    assert_eq!(
        (hub.open_composer_bar().is_some(), hub.chat_error()),
        (true, Some("edit refused"))
    );
    assert_eq!(hub.take_saved_edit(), None);
}

#[test]
fn a_saved_edit_ends_the_edit_mode_and_hands_its_text_back_to_clear() {
    let (mut hub, held) = hub_with_ada_open();
    hub.run_open_message_action("m-1", MessageActionKind::Edit)
        .expect("edit");
    hub.submit_open_composer(ADA, "hello").expect("save starts");

    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();

    assert_eq!(
        (hub.open_composer_bar(), hub.take_saved_edit()),
        (None, Some("hello".to_string()))
    );
}

#[test]
fn the_undo_bar_shows_only_once_the_delete_went_through() {
    let (mut hub, held) = hub_with_ada_open();

    hub.run_open_message_action("m-1", MessageActionKind::Delete)
        .expect("delete starts");
    assert_eq!(hub.open_undo_delete_bar(), None);
    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();

    assert!(hub.open_undo_delete_bar().is_some());
}

#[test]
fn a_failed_reply_stays_as_not_sent_and_retry_replies_again() {
    let (mut hub, held) = hub_with_ada_open();
    hub.run_open_message_action("m-1", MessageActionKind::Reply)
        .expect("reply");
    hub.submit_open_composer(ADA, "agreed")
        .expect("send starts");

    held.release_last(Err(ProviderError::new("refused")));
    hub.poll_chat_actions();
    let line = hub.open_thread().expect("open").lines.last().cloned();
    let line = line.expect("the reply stays");
    assert_eq!(
        (
            line.body.as_str(),
            hub.pending_message_offers_retry(&line.id)
        ),
        ("agreed", true)
    );
    held.actions.borrow_mut().clear();
    hub.retry_pending_message(&line.id);

    assert!(matches!(
        held.actions.borrow().as_slice(),
        [(_, ChatAction::SendReply { quoted_message_id, .. })] if quoted_message_id == "m-1"
    ));
}

#[test]
fn an_edit_of_a_line_sent_in_this_run_shows_the_new_text() {
    let (mut hub, held) = hub_with_ada_open();
    hub.send_open_text(ADA, "helo").expect("send starts");
    held.release_last(Ok(ChatActionOutcome::Sent {
        message_id: "m-2".into(),
    }));
    hub.poll_chat_actions();

    hub.edit_open_message(ADA, "m-2", "hello").expect("edit");
    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();
    held.finished_loads.borrow_mut().push_back((
        ADA.to_string(),
        Ok(vec![ChatLine::plain("m-2", "hello").with_from_self(true)]),
    ));
    hub.poll_open_history();

    let bodies: Vec<String> = hub
        .open_thread()
        .expect("open")
        .lines
        .iter()
        .map(|line| line.body.clone())
        .collect();
    assert_eq!(bodies, ["hello"]);
}

#[test]
fn older_messages_load_in_the_background_and_come_first() {
    let (mut hub, held) = hub_with_ada_open();

    hub.load_older_open_lines().expect("older starts");
    hub.load_older_open_lines().expect("a second click waits");
    assert_eq!(held.actions.borrow().len(), 1);
    held.release_last(Ok(ChatActionOutcome::Older(vec![ChatLine::plain(
        "m-0", "before",
    )])));
    hub.poll_chat_actions();

    let ids: Vec<String> = hub
        .open_thread()
        .expect("open")
        .lines
        .iter()
        .map(|line| line.id.clone())
        .collect();
    assert_eq!(ids, ["m-0", "m-1"]);
}

#[test]
fn enter_on_the_just_saved_text_does_not_send_it_as_a_new_message() {
    let (mut hub, held) = hub_with_ada_open();
    hub.run_open_message_action("m-1", MessageActionKind::Edit)
        .expect("edit");
    hub.submit_open_composer(ADA, "hello").expect("save starts");
    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();
    held.actions.borrow_mut().clear();

    // The composer has not been cleared yet: the wake landed just before Enter.
    hub.submit_open_composer(ADA, "hello").expect("swallowed");

    assert!(held.actions.borrow().is_empty());
}

#[test]
fn an_edit_that_cannot_start_leaves_the_composer_free_to_save_again() {
    let (mut hub, _held) = hub_with_ada_open();
    hub.run_open_message_action("m-1", MessageActionKind::Edit)
        .expect("edit");
    hub.stop_teams_account(&super::open_actions_background::org());

    let saved = hub.submit_open_composer(ADA, "hello");

    assert_eq!(
        (saved.is_err(), hub.composer_keeps_text()),
        (true, false),
        "the composer keeps the text of a refused save, but no save is on its way"
    );
}

#[gpui::test]
fn a_screen_reader_hears_the_actions_and_the_undo_bar(app: &mut gpui::TestAppContext) {
    use crate::controller::HubSection;
    use crate::spoken::heard::heard;
    let (mut hub, held) = hub_with_ada_open();
    hub.set_section(HubSection::Chats);
    hub.select_open_message("m-1");
    let labels: Vec<String> = hub
        .open_message_actions("m-1")
        .iter()
        .map(|action| hub.message_action_spoken(action))
        .collect();
    assert!(!labels.is_empty());
    let (view, window) = crate::ui_settings::connect_form_tests::shell(app, hub);
    let said = heard(window);
    for label in &labels {
        assert!(
            said.iter().any(|control| &control.name == label),
            "{label}: {said:#?}"
        );
    }

    let bar = view.update(window, |view, cx| {
        view.hub
            .run_open_message_action("m-1", MessageActionKind::Delete)
            .expect("delete starts");
        held.release_last(Ok(ChatActionOutcome::Done));
        view.hub.poll_chat_actions();
        cx.notify();
        view.hub.open_undo_delete_bar().expect("bar")
    });
    let said = heard(window);
    let has = |role, name: &str| said.iter().any(|c| c.role == role && c.name == name);
    assert!(has(gpui::Role::Status, &bar.text), "{said:#?}");
    assert!(
        said.iter().any(|control| control.name == bar.button),
        "{said:#?}"
    );
}
