//! The minute refresh of an open Slack **Conversation** keeps quiet: it neither shows nor
//! takes away a mark before a load succeeded.

use super::blocking_provider_reads::{hub_with_slack_account, slack};
use super::open_actions_background::{Held, HoldingActions};
use super::*;
use crate::controller::chats::HistoryMark;
use xbabel_core::ProviderError;

/// A Slack **Conversation** open whose first load failed.
fn hub_with_a_failed_slack_open() -> (HubController, Rc<Held>) {
    let mut hub = hub_with_slack_account();
    let held = Rc::new(Held::default());
    hub.attach_chat_provider(Box::new(HoldingActions {
        account_id: slack(),
        conversations: vec![direct_summary(&slack(), "D1", ContextKind::Work, 0)],
        held: Rc::clone(&held),
    }));
    hub.mark_session_teams_client(&slack());
    hub.refresh_live_inbox();
    hub.open_conversation("D1").expect("open");
    finish_load(&mut hub, &held, Err(ProviderError::new("offline")));
    (hub, held)
}

fn finish_load(
    hub: &mut HubController,
    held: &Held,
    result: Result<Vec<ChatLine>, ProviderError>,
) {
    held.finished_loads
        .borrow_mut()
        .push_back(("D1".to_string(), result));
    hub.apply_open_slack_latest_page();
    hub.poll_open_history();
}

/// Tick until the minute refresh has started its load.
fn run_a_minute(hub: &mut HubController, held: &Held) {
    let started = held.loads.borrow().len();
    for _ in 0..60 {
        hub.apply_open_slack_latest_page();
    }
    assert_eq!(held.loads.borrow().len(), started + 1, "minute refresh");
}

#[test]
fn a_running_minute_refresh_leaves_the_could_not_load_mark() {
    let (mut hub, held) = hub_with_a_failed_slack_open();

    run_a_minute(&mut hub, &held);

    assert_eq!(hub.open_history_mark(), Some(HistoryMark::CouldNotLoad));
}

#[test]
fn a_successful_minute_refresh_takes_the_mark_away() {
    let (mut hub, held) = hub_with_a_failed_slack_open();
    run_a_minute(&mut hub, &held);

    finish_load(&mut hub, &held, Ok(vec![ChatLine::plain("m-1", "hi")]));

    assert_eq!(hub.open_history_mark(), None);
}
