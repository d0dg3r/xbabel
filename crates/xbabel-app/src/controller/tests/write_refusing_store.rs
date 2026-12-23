//! A SQLite store whose writes fail while its switch is on: the double for tests that check
//! what the **Hub** does with a failed cache write (hub-store-resilience).

use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use xbabel_core::{ChannelSummary, DraftProposal, NewsFeedState, NewsItem};
use xbabel_store::{CallHistoryRecord, DraftStore, NewsStore, TranscriptStore};

pub(crate) struct WriteRefusingStore {
    inner: SqliteHubStore,
    refuse: Arc<AtomicBool>,
}

impl WriteRefusingStore {
    /// An in-memory store and the switch that makes its writes fail.
    pub(crate) fn new() -> (Self, Arc<AtomicBool>) {
        let refuse = Arc::new(AtomicBool::new(false));
        let store = Self {
            inner: SqliteHubStore::open_in_memory().expect("store"),
            refuse: Arc::clone(&refuse),
        };
        (store, refuse)
    }

    fn refused(&self) -> Result<(), StoreError> {
        if self.refuse.load(Ordering::SeqCst) {
            Err(StoreError::new("write refused by the test"))
        } else {
            Ok(())
        }
    }
}

impl DraftStore for WriteRefusingStore {
    fn create_draft(&mut self, draft: &DraftProposal) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.create_draft(draft)
    }
    fn list_drafts_by_context(
        &self,
        context_id: ContextKind,
    ) -> Result<Vec<DraftProposal>, StoreError> {
        self.inner.list_drafts_by_context(context_id)
    }
    fn discard_draft(&mut self, id: &str) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.discard_draft(id)
    }
}

impl NewsStore for WriteRefusingStore {
    fn upsert_news_items(&mut self, feed_id: &str, items: &[NewsItem]) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.upsert_news_items(feed_id, items)
    }
    fn list_news_items(&self) -> Result<Vec<NewsItem>, StoreError> {
        self.inner.list_news_items()
    }
    fn set_news_item_read(
        &mut self,
        feed_id: &str,
        item_id: &str,
        read: bool,
    ) -> Result<bool, StoreError> {
        self.refused()?;
        self.inner.set_news_item_read(feed_id, item_id, read)
    }
    fn mark_news_items_read(&mut self, keys: &[(String, String)]) -> Result<usize, StoreError> {
        self.refused()?;
        self.inner.mark_news_items_read(keys)
    }
    fn delete_news_feed_data(&mut self, feed_id: &str) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.delete_news_feed_data(feed_id)
    }
    fn upsert_news_feed_state(&mut self, state: &NewsFeedState) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.upsert_news_feed_state(state)
    }
    fn get_news_feed_state(&self, feed_id: &str) -> Result<Option<NewsFeedState>, StoreError> {
        self.inner.get_news_feed_state(feed_id)
    }
    fn list_news_feed_states(&self) -> Result<Vec<NewsFeedState>, StoreError> {
        self.inner.list_news_feed_states()
    }
}

impl TranscriptStore for WriteRefusingStore {
    fn save_transcript(&mut self, transcript: &xbabel_core::Transcript) -> Result<i64, StoreError> {
        self.refused()?;
        self.inner.save_transcript(transcript)
    }
    fn list_transcripts(&self) -> Result<Vec<xbabel_core::Transcript>, StoreError> {
        self.inner.list_transcripts()
    }
    fn delete_transcript(&mut self, id: i64) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.delete_transcript(id)
    }
}

impl HubStore for WriteRefusingStore {
    fn upsert_conversation(
        &mut self,
        conversation: &ConversationSummary,
    ) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.upsert_conversation(conversation)
    }
    fn delete_conversation(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.delete_conversation(account_id, conversation_id)
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, StoreError> {
        self.inner.list_conversations()
    }
    fn search_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>, StoreError> {
        self.inner.search_conversations(query)
    }
    fn upsert_channel(&mut self, channel: &ChannelSummary) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.upsert_channel(channel)
    }
    fn list_channels(&self) -> Result<Vec<ChannelSummary>, StoreError> {
        self.inner.list_channels()
    }
    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.upsert_unified_event(event)
    }
    fn upsert_unified_events(&mut self, events: &[UnifiedEvent]) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.upsert_unified_events(events)
    }
    fn delete_unified_event(&mut self, event_id: &str) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.delete_unified_event(event_id)
    }
    fn list_events_in_range(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, StoreError> {
        self.inner
            .list_events_in_range(from_epoch_secs, to_epoch_secs)
    }
    fn search_events(&self, query: &str) -> Result<Vec<UnifiedEvent>, StoreError> {
        self.inner.search_events(query)
    }
    fn forget_account(
        &mut self,
        account_id: &AccountId,
        removed_source_ids: &[String],
    ) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.forget_account(account_id, removed_source_ids)
    }
    fn forget_calendar_sources(
        &mut self,
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError> {
        self.refused()?;
        self.inner
            .forget_calendar_sources(removed_source_ids, remaining_source_owners)
    }
    fn forget_calendar_sources_of_events(
        &mut self,
        event_ids: &[String],
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.forget_calendar_sources_of_events(
            event_ids,
            removed_source_ids,
            remaining_source_owners,
        )
    }
    fn set_account_history_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
    ) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.set_account_history_context(account_id, context)
    }
    fn replace_call_history(&mut self, rows: &[CallHistoryRecord]) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.replace_call_history(rows)
    }
    fn list_call_history(&self) -> Result<Vec<CallHistoryRecord>, StoreError> {
        self.inner.list_call_history()
    }
    fn mark_conversation_archive_walk_finished(
        &mut self,
        account_id: &AccountId,
    ) -> Result<(), StoreError> {
        self.refused()?;
        self.inner
            .mark_conversation_archive_walk_finished(account_id)
    }
    fn list_finished_conversation_archive_walks(&self) -> Result<Vec<AccountId>, StoreError> {
        self.inner.list_finished_conversation_archive_walks()
    }
    fn upsert_local_person(&mut self, record: &LocalPersonRecord) -> Result<(), StoreError> {
        self.refused()?;
        self.inner.upsert_local_person(record)
    }
    fn list_local_people(&self) -> Result<Vec<LocalPersonRecord>, StoreError> {
        self.inner.list_local_people()
    }
}
