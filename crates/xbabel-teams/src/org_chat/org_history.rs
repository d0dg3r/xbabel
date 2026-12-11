//! Org **Conversation** history over chatsvc: the latest page and the next older page, read on
//! the caller, and the latest page loaded off the caller for the in-call chat
//! (call-frame-budget 07), which the **Hub** tick takes.

use super::*;

/// One finished background load: the **Conversation** id and its latest lines or the error.
type FinishedHistory = (String, Result<Vec<ChatLine>, String>);

#[derive(Debug, Default)]
pub(super) struct OrgBackgroundHistory {
    result: Mutex<Vec<FinishedHistory>>,
}

impl TeamsOrgLibraryChat {
    /// The latest page of `conversation_id` from chatsvc, blocking the caller.
    pub(super) fn fetch_latest_lines(
        &self,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let Some(paging) = &self.paging else {
            return Err(ProviderError::new("Org-Conversation-Verlauf fehlt"));
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let my_user_id = self.my_user_id.clone();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(&paging.runtime, move || async move {
            latest_org_messages_for(transport, &conversation_id, &region, &my_user_id).await
        })
    }

    /// The page before the oldest line this provider has seen, blocking the caller.
    pub(super) fn fetch_older_lines(
        &self,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        if let Some(lines) = self.older_pages.get(conversation_id) {
            return Ok(lines.clone());
        }
        let Some(paging) = &self.paging else {
            return Err(ProviderError::unsupported("older_messages"));
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let my_user_id = self.my_user_id.clone();
        let before_ms = self.last_arrival_ms.get(conversation_id).copied();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(&paging.runtime, move || async move {
            let page = ChatListing::with_transport(transport, &region)
                .messages(&conversation_id, before_ms, 20)
                .await
                .map_err(|err| ProviderError::new(err.to_string()))?;
            Ok(chat_lines_from_messages(&page.messages, &my_user_id))
        })
    }

    /// Start loading the latest page of `conversation_id` on a worker thread.
    /// A snapshot that already holds the lines (or its error) finishes at once.
    pub(super) fn begin_history_load(&self, conversation_id: &str) -> bool {
        if self.history_error.is_some() || self.histories.contains_key(conversation_id) {
            let loaded = self.latest_messages(conversation_id);
            self.background_history
                .result
                .lock()
                .expect("Org-History")
                .push((
                    conversation_id.to_owned(),
                    loaded.map_err(|err| err.message),
                ));
            return true;
        }
        let Some(paging) = &self.paging else {
            return false;
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let runtime = paging.runtime.clone();
        let my_user_id = self.my_user_id.clone();
        let conversation_id = conversation_id.to_owned();
        let background = Arc::clone(&self.background_history);
        std::thread::spawn(move || {
            let loaded = runtime.block_on(latest_org_messages_for(
                transport,
                &conversation_id,
                &region,
                &my_user_id,
            ));
            background
                .result
                .lock()
                .expect("Org-History")
                .push((conversation_id, loaded.map_err(|err| err.message)));
        });
        true
    }

    /// One finished background load, if any.
    pub(super) fn take_history_load(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        self.background_history
            .result
            .lock()
            .expect("Org-History")
            .pop()
            .map(|(id, loaded)| (id, loaded.map_err(ProviderError::new)))
    }
}
