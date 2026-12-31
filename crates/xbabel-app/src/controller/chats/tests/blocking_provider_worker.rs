//! The wrapper for blocking **Provider**s (ADR-0038): one OS worker per **Account** owns the
//! **Provider**; the cheap reads the tick makes answer from its last result.

use super::blocking_fake::{BlockingFake, Calls, Gate, wait_for};
use super::*;
use crate::controller::chats::BlockingProviderWorker;
use xbabel_core::{ChatAction, ChatActionOutcome, ProviderError, ScheduledMessage, SessionHealth};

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
    let taken = wait_for(|| worker.take_background_inbox_refresh());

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
    let (loaded_id, loaded) = wait_for(|| worker.take_background_latest_messages());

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
    calls.wait_for_drop();
}

#[test]
fn a_failed_first_list_ends_the_loading_state() {
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.list_fails = Some("invalid_auth");
    let worker = BlockingProviderWorker::start(Box::new(fake));

    assert!(worker.begin_background_inbox_refresh());
    let taken = wait_for(|| worker.take_background_inbox_refresh());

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

#[test]
fn a_send_queued_behind_a_list_refresh_and_a_history_read_runs_right_after_the_running_call() {
    let gate = Gate::closed();
    let calls = Calls::default();
    let mut worker = BlockingProviderWorker::start(Box::new(BlockingFake::new(
        &slack(),
        gate.clone(),
        calls.clone(),
    )));
    assert!(worker.begin_background_latest_messages("D0"));
    gate.wait_for_held_call();
    assert!(worker.begin_background_inbox_refresh());
    assert!(worker.begin_background_latest_messages("D1"));

    let ticket = worker.begin_chat_action(ChatAction::SendText {
        conversation_id: "D0".into(),
        text: "ping".into(),
    });
    gate.release();

    let finished = wait_for(|| worker.take_finished_chat_actions().pop());
    assert_eq!(Some(finished.ticket), ticket);
    wait_for(|| (calls.logged().len() == 5).then_some(()));
    assert_eq!(
        calls.logged(),
        ["latest D0", "send D0 ping", "health", "list", "latest D1"]
    );
}

#[test]
fn three_sends_to_one_conversation_run_in_order_and_a_failed_first_does_not_stop_the_others() {
    let calls = Calls::default();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), calls.clone());
    fake.refused_send = Some("one");
    let mut worker = BlockingProviderWorker::start(Box::new(fake));

    let tickets: Vec<_> = ["one", "two", "three"]
        .into_iter()
        .map(|text| {
            worker.begin_chat_action(ChatAction::SendText {
                conversation_id: "D1".into(),
                text: text.into(),
            })
        })
        .collect();
    let mut finished = Vec::new();
    wait_for(|| {
        finished.extend(worker.take_finished_chat_actions());
        (finished.len() == 3).then_some(())
    });

    assert_eq!(calls.logged(), ["send D1 two", "send D1 three"]);
    let results: Vec<_> = finished
        .into_iter()
        .map(|action| (Some(action.ticket), action.result.is_ok()))
        .collect();
    assert_eq!(
        results,
        [(tickets[0], false), (tickets[1], true), (tickets[2], true)]
    );
}

#[test]
fn a_panic_inside_an_action_fails_it_and_the_worker_runs_the_next_one() {
    let calls = Calls::default();
    let fake = BlockingFake::new(&slack(), Gate::open(), calls.clone());
    let mut worker = BlockingProviderWorker::start(Box::new(fake));
    let send = |text: &str| ChatAction::SendText {
        conversation_id: "D1".into(),
        text: text.into(),
    };

    let broken = worker.begin_chat_action(send("panic"));
    let next = worker.begin_chat_action(send("after"));
    let mut finished = Vec::new();
    wait_for(|| {
        finished.extend(worker.take_finished_chat_actions());
        (finished.len() == 2).then_some(())
    });

    let results: Vec<_> = finished
        .into_iter()
        .map(|action| (Some(action.ticket), action.result.is_ok()))
        .collect();
    assert_eq!(results, [(broken, false), (next, true)]);
}

/// One of every action of the closed list, on **Conversation** `D1` and message `m1`.
fn every_action() -> Vec<ChatAction> {
    let (conversation_id, message_id) = (String::from("D1"), String::from("m1"));
    vec![
        ChatAction::SendText {
            conversation_id: conversation_id.clone(),
            text: "hi".into(),
        },
        ChatAction::SendReply {
            conversation_id: conversation_id.clone(),
            text: "yes".into(),
            quoted_message_id: message_id.clone(),
            quoted_preview: "hi".into(),
        },
        ChatAction::SendMention {
            conversation_id: conversation_id.clone(),
            text: "@Ada".into(),
            mention_mri: "U2".into(),
            mention_name: "Ada".into(),
        },
        ChatAction::MarkRead {
            conversation_id: conversation_id.clone(),
        },
        ChatAction::EditMessage {
            conversation_id: conversation_id.clone(),
            message_id: message_id.clone(),
            text: "hey".into(),
        },
        ChatAction::DeleteMessage {
            conversation_id: conversation_id.clone(),
            message_id: message_id.clone(),
        },
        ChatAction::UndoDeleteMessage {
            conversation_id: conversation_id.clone(),
            message_id: message_id.clone(),
        },
        ChatAction::AddReaction {
            conversation_id: conversation_id.clone(),
            message_id: message_id.clone(),
            reaction: "like".into(),
        },
        ChatAction::RemoveReaction {
            conversation_id: conversation_id.clone(),
            message_id: message_id.clone(),
            reaction: "like".into(),
        },
        ChatAction::SendGif {
            conversation_id: conversation_id.clone(),
            gif_url: "https://gif.test/1".into(),
            title: "cat".into(),
        },
        ChatAction::InvokeCardAction {
            conversation_id: conversation_id.clone(),
            message_id,
            action_name: "approve".into(),
            action_value_json: "{}".into(),
        },
        ChatAction::CreateScheduledMessage {
            conversation_or_channel_id: conversation_id,
            text: "later".into(),
            send_at_epoch_secs: 1_800_000_000,
        },
        ChatAction::CancelScheduledMessage {
            scheduled_message_id: "s1".into(),
        },
    ]
}

#[test]
fn every_action_runs_its_blocking_method_and_an_unsupported_one_finishes_with_its_error() {
    let calls = Calls::default();
    let mut worker = BlockingProviderWorker::start(Box::new(BlockingFake::new(
        &slack(),
        Gate::open(),
        calls.clone(),
    )));
    let actions = every_action();
    let count = actions.len();
    for action in actions {
        worker.begin_chat_action(action);
    }
    let mut finished = Vec::new();
    wait_for(|| {
        finished.extend(worker.take_finished_chat_actions());
        (finished.len() == count).then_some(())
    });

    assert_eq!(
        calls.logged(),
        [
            "send D1 hi",
            "reply D1 yes m1 hi",
            "mention D1 @Ada U2 Ada",
            "mark read D1",
            "edit D1 m1 hey",
            "delete D1 m1",
            "undo delete D1 m1",
            "add reaction D1 m1 like",
            "remove reaction D1 m1 like",
            "gif D1 https://gif.test/1 cat",
            "card D1 m1 approve {}",
            "schedule D1 later 1800000000",
        ]
    );
    let scheduled = ScheduledMessage {
        id: "s1".into(),
        account_id: slack(),
        conversation_or_channel_id: "D1".into(),
        body: "later".into(),
        send_at_epoch_secs: 1_800_000_000,
    };
    let mut expected = vec![Ok(ChatActionOutcome::Done); count - 2];
    expected.push(Ok(ChatActionOutcome::Scheduled(scheduled)));
    expected.push(Err(ProviderError::unsupported("cancel_scheduled_message")));
    let results: Vec<_> = finished.into_iter().map(|action| action.result).collect();
    assert_eq!(results, expected);
}

#[test]
fn the_rows_with_a_mention_come_with_the_list() {
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 2)];
    fake.mentioned = vec!["D1".into()];
    let worker = BlockingProviderWorker::start(Box::new(fake));
    assert!(worker.mentioned_rows().is_empty());

    assert!(worker.begin_background_inbox_refresh());
    wait_for(|| worker.take_background_inbox_refresh()).expect("rows");

    assert_eq!(worker.mentioned_rows(), ["D1"]);
}
