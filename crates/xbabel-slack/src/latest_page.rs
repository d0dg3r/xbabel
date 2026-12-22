//! Latest fifty lines of one Slack Conversation, fetched off the caller.

use super::SlackHttpChatProvider;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use xbabel_core::{ChatLine, ChatProvider, ProviderError};

type LatestPageLoad = Result<Vec<ChatLine>, String>;

pub(super) struct BackgroundLatest {
    running: AtomicBool,
    results: Mutex<VecDeque<(String, LatestPageLoad)>>,
}

impl BackgroundLatest {
    pub(super) fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            results: Mutex::new(VecDeque::new()),
        }
    }
}

impl SlackHttpChatProvider {
    pub(super) fn begin_latest_page_refresh(&self, conversation_id: &str) -> bool {
        if self.background_latest.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let worker = self.worker_clone();
        let conversation_id = conversation_id.to_string();
        let background = Arc::clone(&self.background_latest);
        std::thread::spawn(move || {
            let loaded = worker
                .latest_messages(&conversation_id)
                .map_err(|err| err.message);
            background
                .results
                .lock()
                .expect("Slack-Verlauf")
                .push_back((conversation_id, loaded));
            background.running.store(false, Ordering::Release);
        });
        true
    }

    pub(super) fn take_latest_page_refresh(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        self.background_latest
            .results
            .lock()
            .expect("Slack-Verlauf")
            .pop_front()
            .map(|(conversation_id, loaded)| (conversation_id, loaded.map_err(ProviderError::new)))
    }

    pub(super) fn worker_clone(&self) -> SlackHttpChatProvider {
        SlackHttpChatProvider {
            account_id: self.account_id.clone(),
            token: self.token.clone(),
            api_base: self.api_base.clone(),
            context: self.context,
            client: self.client.clone(),
            activity: Arc::clone(&self.activity),
            user_names: Arc::clone(&self.user_names),
            signed_in_user_id: Arc::clone(&self.signed_in_user_id),
            background_inbox: Arc::clone(&self.background_inbox),
            inbox_enrichment: Arc::clone(&self.inbox_enrichment),
            now_epoch_secs: Arc::clone(&self.now_epoch_secs),
            background_latest: Arc::clone(&self.background_latest),
            background_open: Arc::clone(&self.background_open),
            background_send: Arc::clone(&self.background_send),
        }
    }
}
