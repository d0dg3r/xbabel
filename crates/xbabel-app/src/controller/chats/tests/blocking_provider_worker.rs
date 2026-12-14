//! The wrapper for blocking **Provider**s (ADR-0038): one OS worker per **Account** owns the
//! **Provider**; the cheap reads the tick makes answer from its last result.

use super::blocking_fake::{BlockingFake, Calls, Gate, wait_for};
use super::*;
use crate::controller::chats::BlockingProviderWorker;
use xbabel_core::SessionHealth;

fn slack() -> AccountId {
    AccountId("slack-1".into())
}

#[test]
fn cheap_reads_answer_from_the_last_result_while_the_provider_is_held() {
    let gate = Gate::closed();
    let calls = Calls::default();
    let worker = BlockingProviderWorker::start(Box::new(BlockingFake::new(
        &slack(),
        gate.clone(),
        calls.clone(),
    )));
    assert!(worker.begin_background_inbox_refresh());
    gate.wait_for_held_call();

    assert_eq!(worker.reads().health(), None);
    assert!(worker.reads().list_loading());
    assert_eq!(worker.conversation_list(), Ok(Vec::new()));
    assert_eq!(worker.latest_messages("c1"), Ok(Vec::new()));
    assert_eq!(worker.conversation_list_error(), None);
    assert_eq!(worker.session_health(), SessionHealth::Offline);
    assert_eq!(Calls::count(&calls.list), 0);
    assert_eq!(Calls::count(&calls.latest), 0);
    gate.release();
    let _ = wait_for(|| worker.take_background_inbox_refresh());
}

#[test]
fn a_background_inbox_refresh_runs_the_list_and_health_on_the_worker() {
    let calls = Calls::default();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), calls.clone());
    fake.health = SessionHealth::NeedsSignIn;
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 2)];
    let worker = BlockingProviderWorker::start(Box::new(fake));

    assert!(worker.begin_background_inbox_refresh());
    let taken = wait_for(|| worker.take_background_inbox_refresh()).expect("refresh");

    let ids = |rows: Vec<ConversationSummary>| -> Vec<String> {
        rows.into_iter().map(|row| row.id).collect()
    };
    assert_eq!(ids(taken.expect("rows")), ["D1"]);
    assert_eq!(ids(worker.conversation_list().expect("list")), ["D1"]);
    assert_eq!(worker.reads().health(), Some(SessionHealth::NeedsSignIn));
    assert!(!worker.reads().list_loading());
    assert!(calls.none_on(std::thread::current().id()));
}

#[test]
fn a_background_latest_messages_load_runs_on_the_worker_and_its_take_names_the_conversation() {
    let calls = Calls::default();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), calls.clone());
    fake.lines = vec![ChatLine::plain("m1", "Hallo")];
    let worker = BlockingProviderWorker::start(Box::new(fake));

    assert!(worker.begin_background_latest_messages("D1"));
    let (loaded_id, loaded) =
        wait_for(|| worker.take_background_latest_messages()).expect("latest");

    assert_eq!(loaded_id, "D1");
    assert_eq!(loaded.expect("lines")[0].body, "Hallo");
    assert_eq!(
        worker.latest_messages("D1").expect("cached")[0].body,
        "Hallo"
    );
    assert!(calls.none_on(std::thread::current().id()));
}

#[test]
fn dropping_the_wrapper_ends_the_worker_without_waiting_for_the_held_call() {
    let gate = Gate::closed();
    let calls = Calls::default();
    let worker = BlockingProviderWorker::start(Box::new(BlockingFake::new(
        &slack(),
        gate.clone(),
        calls.clone(),
    )));
    assert!(worker.begin_background_inbox_refresh());
    gate.wait_for_held_call();

    drop(worker);
    assert!(!calls.dropped.load(std::sync::atomic::Ordering::SeqCst));

    gate.release();
    assert!(
        calls.wait_for_drop(),
        "the worker must end and drop the Provider"
    );
}

#[test]
fn a_failed_first_list_ends_the_loading_state() {
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.list_fails = Some("invalid_auth");
    let worker = BlockingProviderWorker::start(Box::new(fake));

    assert!(worker.begin_background_inbox_refresh());
    let taken = wait_for(|| worker.take_background_inbox_refresh()).expect("refresh");

    assert_eq!(taken.expect_err("fails").message, "invalid_auth");
    assert!(!worker.reads().list_loading());
}

#[test]
fn the_activity_of_the_last_list_answers_without_the_provider() {
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.rows = vec![
        direct_summary(&slack(), "D1", ContextKind::Work, 0),
        direct_summary(&slack(), "D2", ContextKind::Work, 0),
    ];
    let worker = BlockingProviderWorker::start(Box::new(fake));
    assert_eq!(worker.latest_message_epoch_secs("D2"), None);

    assert!(worker.begin_background_inbox_refresh());
    let _ = wait_for(|| worker.take_background_inbox_refresh());

    assert_eq!(worker.latest_message_epoch_secs("D2"), Some(1_001));
}
