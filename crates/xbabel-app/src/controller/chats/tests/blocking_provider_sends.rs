//! A send on a Slack, Matrix, Nextcloud Talk or plugin **Account** goes through its wrapper's
//! action pair (ADR-0038). Their blocking send answers no server message id.

use super::blocking_fake::{BlockingFake, Calls, Gate, wait_for};
use super::blocking_provider_reads::{hub_with_slack_account, slack};
use super::*;
use crate::controller::chats::PendingMark;

/// Body and mark of every message the open **Conversation** shows.
fn shown(hub: &HubController) -> Vec<(String, Option<PendingMark>)> {
    hub.prepared_stream()
        .expect("open stream")
        .messages
        .into_iter()
        .map(|message| (message.body, message.pending))
        .collect()
}

#[test]
fn a_send_without_a_server_id_leaves_one_confirmed_line() {
    let mut hub = hub_with_slack_account();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 0)];
    hub.attach_blocking_chat_provider(Box::new(fake));
    hub.mark_session_teams_client(&slack());
    hub.refresh_live_inbox_at(12);
    let _ = wait_for(|| {
        hub.refresh_stream(12);
        (!hub.visible_conversations().is_empty()).then_some(())
    });
    hub.open_conversation("D1").expect("open");
    hub.settle_open_history();

    hub.send_open_text("D1", "ping").expect("send starts");
    assert_eq!(
        shown(&hub),
        vec![("ping".to_string(), Some(PendingMark::Sending))]
    );

    let _ = wait_for(|| hub.poll_chat_actions().then_some(()));
    assert_eq!(hub.open_thread().expect("open").lines.len(), 1);
    assert_eq!(shown(&hub), vec![("ping".to_string(), None)]);
}

#[test]
fn a_send_without_a_server_id_shows_once_after_a_reopen() {
    let mut hub = hub_with_slack_account();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 0)];
    hub.attach_blocking_chat_provider(Box::new(fake));
    hub.mark_session_teams_client(&slack());
    hub.refresh_live_inbox_at(12);
    let _ = wait_for(|| {
        hub.refresh_stream(12);
        (!hub.visible_conversations().is_empty()).then_some(())
    });
    hub.open_conversation("D1").expect("open");
    hub.settle_open_history();
    hub.send_open_text("D1", "ping").expect("send starts");
    let _ = wait_for(|| hub.poll_chat_actions().then_some(()));
    hub.settle_open_history();

    hub.open_conversation("D1").expect("reopen");
    hub.settle_open_history();

    let lines = &hub.open_thread().expect("open").lines;
    let ids: Vec<&str> = lines.iter().map(|line| line.id.as_str()).collect();
    assert_eq!(ids, ["srv-1"]);
}

#[test]
fn a_send_without_a_server_id_turns_into_the_provider_copy_while_open() {
    let mut hub = hub_with_slack_account();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 0)];
    hub.attach_blocking_chat_provider(Box::new(fake));
    hub.mark_session_teams_client(&slack());
    hub.refresh_live_inbox_at(12);
    let _ = wait_for(|| {
        hub.refresh_stream(12);
        (!hub.visible_conversations().is_empty()).then_some(())
    });
    hub.open_conversation("D1").expect("open");
    hub.settle_open_history();
    hub.send_open_text("D1", "ping").expect("send starts");
    let _ = wait_for(|| hub.poll_chat_actions().then_some(()));
    hub.settle_open_history();

    let lines = &hub.open_thread().expect("open").lines;
    let ids: Vec<&str> = lines.iter().map(|line| line.id.as_str()).collect();
    assert_eq!(ids, ["srv-1"]);
}
