//! The background latest-messages load of the Teams Personal **Provider**: the history GET
//! runs on a worker thread against the tokio runtime it holds, so opening a **Conversation**
//! never waits for teams.live.com.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use xbabel_core::{ChatLine, ProviderError};

use super::TeamsPersonalLibraryChat;

type LoadedHistory = (String, Result<Vec<ChatLine>, ProviderError>);

/// Finished history loads, oldest first, shared with their worker threads.
#[derive(Debug, Default)]
pub(super) struct PersonalBackgroundHistory {
    finished: Mutex<VecDeque<LoadedHistory>>,
}

/// Remember the arrival (ms) of the newest line of `conversation_id` for the next mark read.
pub(super) fn note_newest_arrival(
    arrivals: &Mutex<HashMap<String, i64>>,
    conversation_id: &str,
    lines: &[ChatLine],
) {
    if let Some(arrival) = lines.last().and_then(|line| line.id.parse().ok()) {
        arrivals
            .lock()
            .expect("Personal-Gelesen")
            .insert(conversation_id.to_owned(), arrival);
    }
}

impl TeamsPersonalLibraryChat {
    /// Start loading the latest lines of `conversation_id`. `false` without a live page.
    pub(super) fn begin_history_load(&self, conversation_id: &str) -> bool {
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        let (runtime, transport) = (live.runtime.clone(), Arc::clone(&live.transport));
        let arrivals = Arc::clone(&self.last_arrival_ms);
        let history = Arc::clone(&self.background_history);
        let waker = self.finished_actions.waker();
        let conversation_id = conversation_id.to_owned();
        std::thread::spawn(move || {
            let loaded = transport.latest_messages(&runtime, &conversation_id);
            if let Ok(lines) = &loaded {
                note_newest_arrival(&arrivals, &conversation_id, lines);
            }
            history
                .finished
                .lock()
                .expect("Personal-History")
                .push_back((conversation_id, loaded));
            waker.wake();
        });
        true
    }

    /// The oldest finished history load, if any.
    pub(super) fn take_history_load(&self) -> Option<LoadedHistory> {
        self.background_history
            .finished
            .lock()
            .expect("Personal-History")
            .pop_front()
    }
}
