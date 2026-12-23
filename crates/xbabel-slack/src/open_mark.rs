//! Open and send of one Slack Conversation, off the caller.

use super::SlackHttpChatProvider;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use xbabel_core::{ChatLine, ChatProvider, ProviderError};

type OpenLoad = (String, Result<Vec<ChatLine>, String>, Result<(), String>);

pub(super) struct BackgroundOpen {
    running: AtomicBool,
    result: Mutex<Option<OpenLoad>>,
}

impl BackgroundOpen {
    pub(super) fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            result: Mutex::new(None),
        }
    }
}

pub(super) struct BackgroundSend {
    running: AtomicBool,
    result: Mutex<Option<Result<(), String>>>,
}

impl BackgroundSend {
    pub(super) fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            result: Mutex::new(None),
        }
    }
}

impl SlackHttpChatProvider {
    pub(super) fn begin_open_mark(&self, conversation_id: &str) -> bool {
        if self.background_open.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let mut worker = self.worker_clone();
        let conversation_id = conversation_id.to_string();
        let background = Arc::clone(&self.background_open);
        std::thread::spawn(move || {
            let loaded = worker
                .open_stream(&conversation_id)
                .map_err(|err| err.message);
            let marked = worker
                .mark_read(&conversation_id)
                .map_err(|err| err.message);
            if let Ok(mut slot) = background.result.lock() {
                *slot = Some((conversation_id, loaded, marked));
            }
            background.running.store(false, Ordering::Release);
        });
        true
    }

    pub(super) fn take_open_mark(&self) -> Option<xbabel_core::BackgroundConversationOpen> {
        self.background_open
            .result
            .lock()
            .ok()?
            .take()
            .map(|(id, loaded, marked)| {
                (
                    id,
                    loaded.map_err(ProviderError::new),
                    marked.map_err(ProviderError::new),
                )
            })
    }

    pub(super) fn begin_send_text(&self, conversation_id: &str, text: &str) -> bool {
        if self.background_send.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let mut worker = self.worker_clone();
        let conversation_id = conversation_id.to_string();
        let text = text.to_string();
        let background = Arc::clone(&self.background_send);
        std::thread::spawn(move || {
            let sent = worker
                .send_text(&conversation_id, &text)
                .map_err(|err| err.message);
            if let Ok(mut slot) = background.result.lock() {
                *slot = Some(sent);
            }
            background.running.store(false, Ordering::Release);
        });
        true
    }

    pub(super) fn take_send_text(&self) -> Option<Result<(), ProviderError>> {
        self.background_send
            .result
            .lock()
            .ok()?
            .take()
            .map(|sent| sent.map_err(ProviderError::new))
    }
}
