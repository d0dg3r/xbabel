//! A wrapped **Provider** replaced while it works (Slack reauth or boot restore): what was
//! already started still finishes on the **Hub**, and no load stays stuck.

use super::blocking_fake::{BlockingFake, Calls, Gate, wait_for};
use super::blocking_provider_reads::{hub_with_slack_account, slack};
use super::*;

fn fake(gate: Gate, calls: Calls) -> BlockingFake {
    let mut fake = BlockingFake::new(&slack(), gate, calls);
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 0)];
    fake
}

/// A **Hub** with D1 open and loaded on a **Provider** whose calls `gate` holds afterwards.
fn hub_with_d1_open(gate: Gate, calls: Calls) -> HubController {
    let mut hub = hub_with_slack_account();
    hub.attach_blocking_chat_provider(Box::new(fake(gate, calls)));
    hub.mark_session_teams_client(&slack());
    hub.refresh_live_inbox_at(12);
    wait_for(|| {
        hub.refresh_stream(12);
        (!hub.visible_conversations().is_empty()).then_some(())
    });
    hub.open_conversation("D1").expect("open");
    hub.settle_open_history();
    hub
}

#[test]
fn a_send_running_on_a_replaced_provider_still_lands() {
    let gate = Gate::open();
    let calls = Calls::default();
    let mut hub = hub_with_d1_open(gate.clone(), calls.clone());
    gate.close();
    hub.send_open_text("D1", "ping").expect("send starts");
    gate.wait_for_held_call();

    hub.attach_blocking_chat_provider(Box::new(fake(Gate::open(), Calls::default())));
    gate.release();

    wait_for(|| {
        hub.poll_chat_actions();
        hub.prepared_stream()
            .expect("open stream")
            .messages
            .iter()
            .all(|message| message.pending.is_none())
            .then_some(())
    });
    assert!(calls.logged().contains(&"send D1 ping".to_string()));
}

#[test]
fn a_history_load_of_a_replaced_provider_starts_again_on_the_new_one() {
    let gate = Gate::open();
    let mut hub = hub_with_d1_open(gate.clone(), Calls::default());
    gate.close();
    hub.open_conversation("D1").expect("reopen");

    let calls = Calls::default();
    hub.attach_blocking_chat_provider(Box::new(fake(Gate::open(), calls.clone())));

    wait_for(|| {
        hub.poll_open_history();
        hub.open_history_mark().is_none().then_some(())
    });
    assert!(calls.logged().contains(&"latest D1".to_string()));
    gate.release();
}
