//! The wrapper for blocking **Provider**s wakes the **Hub** once per finished result, after the
//! result is ready to take (network-off-the-chat-mutations 08).

use super::blocking_fake::{BlockingFake, Calls, Gate};
use super::*;
use crate::controller::chats::BlockingProviderWorker;
use std::sync::mpsc;
use std::time::Duration;
use xbabel_core::{ChatAction, ResultWaker};

fn slack() -> AccountId {
    AccountId("slack-1".into())
}

/// A wrapper around an open fake whose wakes arrive on the returned receiver.
fn woken_worker(fake: BlockingFake) -> (BlockingProviderWorker, mpsc::Receiver<()>) {
    let mut worker = BlockingProviderWorker::start(Box::new(fake));
    let (woke, wakes) = mpsc::channel();
    worker.set_result_waker(ResultWaker::new(move || {
        let _ = woke.send(());
    }));
    (worker, wakes)
}

fn first_wake(wakes: &mpsc::Receiver<()>) {
    wakes
        .recv_timeout(Duration::from_secs(10))
        .expect("the worker wakes the Hub");
}

#[test]
fn a_finished_action_on_the_worker_wakes_once_with_its_result_ready() {
    let fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    let (mut worker, wakes) = woken_worker(fake);

    let _ = worker.begin_chat_action(ChatAction::SendText {
        conversation_id: "D1".into(),
        text: "ping".into(),
    });
    first_wake(&wakes);

    assert_eq!(worker.take_finished_chat_actions().len(), 1);
    assert!(wakes.try_recv().is_err());
}

#[test]
fn a_finished_latest_messages_load_on_the_worker_wakes_once_with_its_lines_ready() {
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.lines = vec![ChatLine::plain("m1", "Hallo")];
    let (worker, wakes) = woken_worker(fake);

    assert!(worker.begin_background_latest_messages("D1"));
    first_wake(&wakes);

    assert!(worker.take_background_latest_messages().is_some());
    assert!(wakes.try_recv().is_err());
}

#[test]
fn a_finished_inbox_refresh_on_the_worker_wakes_once_with_its_list_ready() {
    let fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    let (worker, wakes) = woken_worker(fake);

    assert!(worker.begin_background_inbox_refresh());
    first_wake(&wakes);

    assert!(worker.take_background_inbox_refresh().is_some());
    assert!(wakes.try_recv().is_err());
}
