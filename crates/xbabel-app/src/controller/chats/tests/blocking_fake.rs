//! A blocking **Provider** for the wrapper tests (ADR-0038): every network method waits on a
//! gate the test opens, counts its calls and notes the OS worker it ran on.

use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};
use xbabel_core::{ProviderError, ScheduledMessage, SessionHealth};

const DEADLINE: Duration = Duration::from_secs(10);

/// Holds the fake's blocking calls until the test opens it.
#[derive(Clone)]
pub(super) struct Gate(Arc<(Mutex<GateState>, Condvar)>);

struct GateState {
    open: bool,
    waiting: usize,
}

impl Gate {
    pub(super) fn open() -> Self {
        Self::new(true)
    }

    pub(super) fn closed() -> Self {
        Self::new(false)
    }

    fn new(open: bool) -> Self {
        Self(Arc::new((
            Mutex::new(GateState { open, waiting: 0 }),
            Condvar::new(),
        )))
    }

    pub(super) fn close(&self) {
        self.0.0.lock().expect("gate").open = false;
    }

    pub(super) fn release(&self) {
        let (state, changed) = &*self.0;
        state.lock().expect("gate").open = true;
        changed.notify_all();
    }

    /// Waits until a blocking call is held at the gate.
    pub(super) fn wait_for_held_call(&self) {
        let (state, changed) = &*self.0;
        let held = changed
            .wait_timeout_while(state.lock().expect("gate"), DEADLINE, |state| {
                state.waiting == 0
            })
            .expect("gate");
        assert!(!held.1.timed_out(), "no call reached the gate");
    }

    fn pass(&self) {
        let (state, changed) = &*self.0;
        let mut state = state.lock().expect("gate");
        state.waiting += 1;
        changed.notify_all();
        while !state.open {
            state = changed.wait(state).expect("gate");
        }
        state.waiting -= 1;
    }
}

/// What the fake saw: call counts per method, the OS workers that ran them, its own drop.
#[derive(Clone, Default)]
pub(super) struct Calls {
    pub(super) health: Arc<AtomicUsize>,
    pub(super) list: Arc<AtomicUsize>,
    pub(super) latest: Arc<AtomicUsize>,
    /// Every blocking call in the order it ran, e.g. `send D1 ping`.
    pub(super) log: Arc<Mutex<Vec<String>>>,
    pub(super) workers: Arc<Mutex<Vec<ThreadId>>>,
    pub(super) dropped: Arc<AtomicBool>,
}

impl Calls {
    fn note(&self, counter: &AtomicUsize) {
        counter.fetch_add(1, Ordering::SeqCst);
        self.workers
            .lock()
            .expect("workers")
            .push(std::thread::current().id());
    }

    fn log(&self, entry: String) {
        self.log.lock().expect("log").push(entry);
    }

    pub(super) fn logged(&self) -> Vec<String> {
        self.log.lock().expect("log").clone()
    }

    pub(super) fn count(counter: &AtomicUsize) -> usize {
        counter.load(Ordering::SeqCst)
    }

    /// No blocking call ran on the calling (UI side) OS worker.
    pub(super) fn none_on(&self, ui: ThreadId) -> bool {
        self.workers
            .lock()
            .expect("workers")
            .iter()
            .all(|worker| *worker != ui)
    }

    /// Waits until the Provider was dropped; panics at the deadline.
    pub(super) fn wait_for_drop(&self) {
        let deadline = Instant::now() + DEADLINE;
        while !self.dropped.load(Ordering::SeqCst) {
            assert!(
                Instant::now() <= deadline,
                "the worker must end and drop the Provider"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

pub(super) struct BlockingFake {
    pub(super) account_id: AccountId,
    pub(super) gate: Gate,
    pub(super) calls: Calls,
    pub(super) health: SessionHealth,
    pub(super) rows: Vec<ConversationSummary>,
    pub(super) mentioned: Vec<String>,
    /// When set, the list fails with this message.
    pub(super) list_fails: Option<&'static str>,
    pub(super) lines: Vec<ChatLine>,
    /// A send of this text fails before it reaches the server.
    pub(super) refused_send: Option<&'static str>,
}

impl BlockingFake {
    pub(super) fn new(account_id: &AccountId, gate: Gate, calls: Calls) -> Self {
        Self {
            account_id: account_id.clone(),
            gate,
            calls,
            health: SessionHealth::Connected,
            rows: Vec::new(),
            mentioned: Vec::new(),
            list_fails: None,
            lines: Vec::new(),
            refused_send: None,
        }
    }
}

impl BlockingFake {
    /// An action the fake accepts: it passes the gate and notes `entry`.
    fn done(&self, entry: String) -> Result<(), ProviderError> {
        self.gate.pass();
        self.calls.log(entry);
        Ok(())
    }
}

impl Drop for BlockingFake {
    fn drop(&mut self) {
        self.calls.dropped.store(true, Ordering::SeqCst);
    }
}

impl ChatProvider for BlockingFake {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.gate.pass();
        self.calls.note(&self.calls.health);
        self.calls.log("health".into());
        self.health
    }

    fn mentioned_rows(&self) -> Vec<String> {
        self.mentioned.clone()
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.gate.pass();
        self.calls.note(&self.calls.list);
        self.calls.log("list".into());
        match self.list_fails {
            Some(message) => Err(ProviderError::new(message)),
            None => Ok(self.rows.clone()),
        }
    }

    /// Slack keeps the activity of its last list in memory; so does the fake.
    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.rows
            .iter()
            .position(|row| row.id == conversation_id)
            .map(|index| 1_000 + index as i64)
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.gate.pass();
        self.calls.note(&self.calls.latest);
        self.calls.log(format!("latest {conversation_id}"));
        Ok(self.lines.clone())
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        self.gate.pass();
        if self.refused_send == Some(text) {
            return Err(ProviderError::new("channel_not_found"));
        }
        assert_ne!(text, "panic", "a recorded panic inside the Provider");
        self.calls.log(format!("send {conversation_id} {text}"));
        // The server keeps its own copy, under an id the blocking send does not answer.
        let id = format!("srv-{}", self.lines.len() + 1);
        self.lines
            .push(ChatLine::plain(id, text).with_from_self(true));
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.gate.pass();
        self.calls.log(format!("mark read {conversation_id}"));
        Ok(())
    }

    fn send_reply(
        &mut self,
        conversation_id: &str,
        text: &str,
        quoted_message_id: &str,
        quoted_preview: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!(
            "reply {conversation_id} {text} {quoted_message_id} {quoted_preview}"
        ))
    }

    fn send_mention(
        &mut self,
        conversation_id: &str,
        text: &str,
        mention_mri: &str,
        mention_name: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!(
            "mention {conversation_id} {text} {mention_mri} {mention_name}"
        ))
    }

    fn edit_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!("edit {conversation_id} {message_id} {text}"))
    }

    fn soft_delete_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!("delete {conversation_id} {message_id}"))
    }

    fn undo_delete_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!("undo delete {conversation_id} {message_id}"))
    }

    fn add_reaction(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!(
            "add reaction {conversation_id} {message_id} {reaction}"
        ))
    }

    fn remove_reaction(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!(
            "remove reaction {conversation_id} {message_id} {reaction}"
        ))
    }

    fn send_gif(
        &mut self,
        conversation_id: &str,
        gif_url: &str,
        title: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!("gif {conversation_id} {gif_url} {title}"))
    }

    fn invoke_card_action(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        action_name: &str,
        action_value_json: &str,
    ) -> Result<(), ProviderError> {
        self.done(format!(
            "card {conversation_id} {message_id} {action_name} {action_value_json}"
        ))
    }

    /// The fake has no `cancel_scheduled_message`: it keeps the unsupported default.
    fn create_scheduled_message(
        &mut self,
        conversation_or_channel_id: &str,
        text: &str,
        send_at_epoch_secs: i64,
    ) -> Result<ScheduledMessage, ProviderError> {
        self.done(format!(
            "schedule {conversation_or_channel_id} {text} {send_at_epoch_secs}"
        ))?;
        Ok(ScheduledMessage {
            id: "s1".into(),
            account_id: self.account_id.clone(),
            conversation_or_channel_id: conversation_or_channel_id.into(),
            body: text.into(),
            send_at_epoch_secs,
        })
    }
}

/// Polls `take` until it answers; panics when the deadline passes first.
pub(super) fn wait_for<T>(mut take: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + DEADLINE;
    loop {
        if let Some(found) = take() {
            return found;
        }
        assert!(
            Instant::now() <= deadline,
            "nothing landed within {DEADLINE:?}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}
