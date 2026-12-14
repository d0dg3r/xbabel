//! A blocking **Provider** for the wrapper tests (ADR-0038): every network method waits on a
//! gate the test opens, counts its calls and notes the OS worker it ran on.

use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};
use xbabel_core::{ProviderError, SessionHealth};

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

    pub(super) fn wait_for_drop(&self) -> bool {
        let deadline = Instant::now() + DEADLINE;
        while !self.dropped.load(Ordering::SeqCst) {
            if Instant::now() > deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        true
    }
}

pub(super) struct BlockingFake {
    pub(super) account_id: AccountId,
    pub(super) gate: Gate,
    pub(super) calls: Calls,
    pub(super) health: SessionHealth,
    pub(super) rows: Vec<ConversationSummary>,
    /// When set, the list fails with this message.
    pub(super) list_fails: Option<&'static str>,
    pub(super) lines: Vec<ChatLine>,
}

impl BlockingFake {
    pub(super) fn new(account_id: &AccountId, gate: Gate, calls: Calls) -> Self {
        Self {
            account_id: account_id.clone(),
            gate,
            calls,
            health: SessionHealth::Connected,
            rows: Vec::new(),
            list_fails: None,
            lines: Vec::new(),
        }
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
        self.health
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.gate.pass();
        self.calls.note(&self.calls.list);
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

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.gate.pass();
        self.calls.note(&self.calls.latest);
        Ok(self.lines.clone())
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        self.gate.pass();
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        self.gate.pass();
        Ok(())
    }
}

/// Polls `take` until it answers or the deadline passes.
pub(super) fn wait_for<T>(mut take: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + DEADLINE;
    loop {
        if let Some(found) = take() {
            return Some(found);
        }
        if Instant::now() > deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
