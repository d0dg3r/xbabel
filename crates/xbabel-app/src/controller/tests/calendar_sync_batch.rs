//! A calendar sync result lands in the store through one batch write
//! (network-off-the-ui-callbacks ticket 06).

use super::*;
use xbabel_calendar::sync::FetchedCalendar;
use xbabel_core::{ChannelSummary, DraftProposal, NewsFeedState, NewsItem};
use xbabel_store::{
    CallHistoryRecord, DraftStore, InMemorySecretStore, NewsStore, TranscriptStore,
};

const NOW: i64 = 1_800_000_000;

/// A SQLite store that refuses every single-row **UnifiedEvent** write.
/// Only the batch write gets an event into it.
struct SingleRowRefusingStore(SqliteHubStore);

impl DraftStore for SingleRowRefusingStore {
    fn create_draft(&mut self, draft: &DraftProposal) -> Result<(), StoreError> {
        self.0.create_draft(draft)
    }
    fn list_drafts_by_context(
        &self,
        context_id: ContextKind,
    ) -> Result<Vec<DraftProposal>, StoreError> {
        self.0.list_drafts_by_context(context_id)
    }
    fn discard_draft(&mut self, id: &str) -> Result<(), StoreError> {
        self.0.discard_draft(id)
    }
}

impl NewsStore for SingleRowRefusingStore {
    fn upsert_news_items(&mut self, feed_id: &str, items: &[NewsItem]) -> Result<(), StoreError> {
        self.0.upsert_news_items(feed_id, items)
    }
    fn list_news_items(&self) -> Result<Vec<NewsItem>, StoreError> {
        self.0.list_news_items()
    }
    fn set_news_item_read(
        &mut self,
        feed_id: &str,
        item_id: &str,
        read: bool,
    ) -> Result<bool, StoreError> {
        self.0.set_news_item_read(feed_id, item_id, read)
    }
    fn mark_news_items_read(&mut self, keys: &[(String, String)]) -> Result<usize, StoreError> {
        self.0.mark_news_items_read(keys)
    }
    fn delete_news_feed_data(&mut self, feed_id: &str) -> Result<(), StoreError> {
        self.0.delete_news_feed_data(feed_id)
    }
    fn upsert_news_feed_state(&mut self, state: &NewsFeedState) -> Result<(), StoreError> {
        self.0.upsert_news_feed_state(state)
    }
    fn get_news_feed_state(&self, feed_id: &str) -> Result<Option<NewsFeedState>, StoreError> {
        self.0.get_news_feed_state(feed_id)
    }
    fn list_news_feed_states(&self) -> Result<Vec<NewsFeedState>, StoreError> {
        self.0.list_news_feed_states()
    }
}

impl TranscriptStore for SingleRowRefusingStore {
    fn save_transcript(&mut self, transcript: &xbabel_core::Transcript) -> Result<i64, StoreError> {
        self.0.save_transcript(transcript)
    }
    fn list_transcripts(&self) -> Result<Vec<xbabel_core::Transcript>, StoreError> {
        self.0.list_transcripts()
    }
    fn delete_transcript(&mut self, id: i64) -> Result<(), StoreError> {
        self.0.delete_transcript(id)
    }
}

impl HubStore for SingleRowRefusingStore {
    fn upsert_conversation(
        &mut self,
        conversation: &ConversationSummary,
    ) -> Result<(), StoreError> {
        self.0.upsert_conversation(conversation)
    }
    fn delete_conversation(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), StoreError> {
        self.0.delete_conversation(account_id, conversation_id)
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, StoreError> {
        self.0.list_conversations()
    }
    fn search_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>, StoreError> {
        self.0.search_conversations(query)
    }
    fn upsert_channel(&mut self, channel: &ChannelSummary) -> Result<(), StoreError> {
        self.0.upsert_channel(channel)
    }
    fn list_channels(&self) -> Result<Vec<ChannelSummary>, StoreError> {
        self.0.list_channels()
    }
    fn upsert_unified_event(&mut self, event: &UnifiedEvent) -> Result<(), StoreError> {
        Err(StoreError::new(format!(
            "single-row write of {} refused",
            event.id
        )))
    }
    fn upsert_unified_events(&mut self, events: &[UnifiedEvent]) -> Result<(), StoreError> {
        self.0.upsert_unified_events(events)
    }
    fn delete_unified_event(&mut self, event_id: &str) -> Result<(), StoreError> {
        self.0.delete_unified_event(event_id)
    }
    fn list_events_in_range(
        &self,
        from_epoch_secs: i64,
        to_epoch_secs: i64,
    ) -> Result<Vec<UnifiedEvent>, StoreError> {
        self.0.list_events_in_range(from_epoch_secs, to_epoch_secs)
    }
    fn search_events(&self, query: &str) -> Result<Vec<UnifiedEvent>, StoreError> {
        self.0.search_events(query)
    }
    fn forget_account(
        &mut self,
        account_id: &AccountId,
        removed_source_ids: &[String],
    ) -> Result<(), StoreError> {
        self.0.forget_account(account_id, removed_source_ids)
    }
    fn forget_calendar_sources(
        &mut self,
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError> {
        self.0
            .forget_calendar_sources(removed_source_ids, remaining_source_owners)
    }
    fn forget_calendar_sources_of_events(
        &mut self,
        event_ids: &[String],
        removed_source_ids: &[String],
        remaining_source_owners: &[(String, AccountId)],
    ) -> Result<(), StoreError> {
        self.0.forget_calendar_sources_of_events(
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
        self.0.set_account_history_context(account_id, context)
    }
    fn replace_call_history(&mut self, rows: &[CallHistoryRecord]) -> Result<(), StoreError> {
        self.0.replace_call_history(rows)
    }
    fn list_call_history(&self) -> Result<Vec<CallHistoryRecord>, StoreError> {
        self.0.list_call_history()
    }
    fn mark_conversation_archive_walk_finished(
        &mut self,
        account_id: &AccountId,
    ) -> Result<(), StoreError> {
        self.0.mark_conversation_archive_walk_finished(account_id)
    }
    fn list_finished_conversation_archive_walks(&self) -> Result<Vec<AccountId>, StoreError> {
        self.0.list_finished_conversation_archive_walks()
    }
    fn upsert_local_person(&mut self, record: &LocalPersonRecord) -> Result<(), StoreError> {
        self.0.upsert_local_person(record)
    }
    fn list_local_people(&self) -> Result<Vec<LocalPersonRecord>, StoreError> {
        self.0.list_local_people()
    }
}

fn holiday(id: &str, source: &CalendarSourceConfig, start_epoch_secs: i64) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: format!("Feiertag {id}"),
        start_epoch_secs,
        end_epoch_secs: start_epoch_secs + 3_600,
        source_accounts: vec![source.account_id.clone()],
        source_ids: vec![source.id.clone()],
        ..UnifiedEvent::default()
    }
}

#[test]
fn a_calendar_sync_stores_its_events_through_the_batch_write() {
    let store = SingleRowRefusingStore(SqliteHubStore::open_in_memory().expect("store"));
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let calendar_id = hub
        .add_ics_source(
            "Feiertage",
            "http://127.0.0.1:9/feiertage.ics",
            ContextKind::Personal,
            "#2DD4BF",
        )
        .expect("ics");
    let source = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == calendar_id)
        .expect("calendar source")
        .clone();
    let events = vec![
        holiday("ev-1", &source, NOW + 3_600),
        holiday("ev-2", &source, NOW + 7_200),
    ];

    hub.apply_calendar_sync(
        FetchedCalendar {
            events,
            synced_source_ids: vec![source.id.clone()],
            ..FetchedCalendar::default()
        },
        NOW,
    )
    .expect("calendar result");

    let listed: Vec<&str> = hub
        .visible_events()
        .into_iter()
        .map(|event| event.id.as_str())
        .collect();
    assert_eq!(listed, vec!["ev-1", "ev-2"]);
}
