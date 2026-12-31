//! Tests only: a fake **Provider** without the action pair or the background load, given both
//! so that a test of the whole **Hub** sees its loads and actions finish at once (ADR-0038).
//! Every load and action runs on the fake when it starts; the **Hub** takes it on the next poll.

use std::cell::RefCell;
use std::collections::VecDeque;
use xbabel_core::{
    AccountId, ArchiveWalk, ArchiveWalkReach, ChannelSummary, ChatAction, ChatActionTicket,
    ChatLine, ChatProvider, ConversationSummary, DirectoryPerson, FinishedChatAction,
    MessageActionSupport, Participant, PresenceStatus, ProviderError, ProviderPhotoFetcher,
    ProviderPhotoKind, ReadReceipt, SessionHealth, TypingHint,
};

type Load = (String, Result<Vec<ChatLine>, ProviderError>);

/// `inner` with the action pair and the background load of latest messages.
pub(crate) struct InstantPair {
    inner: Box<dyn ChatProvider>,
    loads: RefCell<VecDeque<Load>>,
    finished: Vec<FinishedChatAction>,
}

impl InstantPair {
    pub(crate) fn new(inner: impl ChatProvider + 'static) -> Self {
        Self {
            inner: Box::new(inner),
            loads: RefCell::default(),
            finished: Vec::new(),
        }
    }
}

impl ChatProvider for InstantPair {
    fn account_id(&self) -> &AccountId {
        self.inner.account_id()
    }

    fn session_health(&self) -> SessionHealth {
        self.inner.session_health()
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.inner.list_conversations()
    }

    fn conversation_list_error(&self) -> Option<String> {
        self.inner.conversation_list_error()
    }

    fn syncs_older_conversation_pages(&self) -> bool {
        self.inner.syncs_older_conversation_pages()
    }

    fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.inner.conversation_list()
    }

    fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.inner.load_more_conversations()
    }

    fn has_older_conversations(&self) -> bool {
        self.inner.has_older_conversations()
    }

    fn begin_background_archive_walk(&self, reach: ArchiveWalkReach) -> bool {
        self.inner.begin_background_archive_walk(reach)
    }

    fn background_archive_walk_pending(&self) -> bool {
        self.inner.background_archive_walk_pending()
    }

    fn take_background_archive_walk(&self) -> Option<ArchiveWalk> {
        self.inner.take_background_archive_walk()
    }

    fn has_conversation_list(&self) -> bool {
        self.inner.has_conversation_list()
    }

    fn begin_background_inbox_refresh(&self) -> bool {
        self.inner.begin_background_inbox_refresh()
    }

    fn background_inbox_refresh_pending(&self) -> bool {
        self.inner.background_inbox_refresh_pending()
    }

    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        self.inner.take_background_inbox_refresh()
    }

    fn supplied_conversation_image(&self, conversation_id: &str) -> Option<String> {
        self.inner.supplied_conversation_image(conversation_id)
    }

    fn avatar_photo_fetcher(
        &self,
        kind: ProviderPhotoKind,
        target_id: &str,
    ) -> Option<ProviderPhotoFetcher> {
        self.inner.avatar_photo_fetcher(kind, target_id)
    }

    fn conversation_pinned(&self, conversation_id: &str) -> bool {
        self.inner.conversation_pinned(conversation_id)
    }

    fn conversation_muted(&self, conversation_id: &str) -> bool {
        self.inner.conversation_muted(conversation_id)
    }

    fn conversation_hidden(&self, conversation_id: &str) -> bool {
        self.inner.conversation_hidden(conversation_id)
    }

    fn conversation_is_request(&self, conversation_id: &str) -> bool {
        self.inner.conversation_is_request(conversation_id)
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.inner.latest_message_epoch_secs(conversation_id)
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.inner.latest_messages(conversation_id)
    }

    fn older_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.inner.older_messages(conversation_id)
    }

    /// The fake's open stream, as the **Hub** read it on the caller before the pair.
    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        let loaded = self.inner.open_stream(conversation_id);
        self.loads
            .borrow_mut()
            .push_back((conversation_id.to_string(), loaded));
        true
    }

    fn take_background_latest_messages(&self) -> Option<Load> {
        self.loads.borrow_mut().pop_front()
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        self.inner.send_text(conversation_id, text)
    }

    fn message_action_support(&self) -> MessageActionSupport {
        self.inner.message_action_support()
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let ticket = ChatActionTicket::next();
        let result = crate::controller::chats::run_action(self.inner.as_mut(), action);
        self.finished.push(FinishedChatAction { ticket, result });
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut self.finished)
    }

    fn preview_link(&self, url: &str) -> Result<String, ProviderError> {
        self.inner.preview_link(url)
    }

    fn begin_media_fetch(&self, url: &str) -> bool {
        self.inner.begin_media_fetch(url)
    }

    fn forget_media(&self, url: &str) {
        self.inner.forget_media(url);
    }

    fn take_fetched_media(&self) -> Vec<(String, Result<Vec<u8>, String>)> {
        self.inner.take_fetched_media()
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.inner.mark_read(conversation_id)
    }

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        self.inner.list_channels()
    }

    fn search_directory_people(&self, query: &str) -> Result<Vec<DirectoryPerson>, ProviderError> {
        self.inner.search_directory_people(query)
    }

    fn begin_directory_search(&self, query: &str) -> bool {
        self.inner.begin_directory_search(query)
    }

    fn directory_search_pending(&self) -> bool {
        self.inner.directory_search_pending()
    }

    fn take_directory_search(
        &self,
    ) -> Option<(String, Result<Vec<DirectoryPerson>, ProviderError>)> {
        self.inner.take_directory_search()
    }

    fn begin_direct_presence(&self, participant_id: &str) -> bool {
        self.inner.begin_direct_presence(participant_id)
    }

    fn begin_direct_presences(&self, participant_ids: &[String]) -> bool {
        self.inner.begin_direct_presences(participant_ids)
    }

    fn take_direct_presence(&self) -> Option<(String, Option<PresenceStatus>)> {
        self.inner.take_direct_presence()
    }

    fn open_directory_person(
        &mut self,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        self.inner.open_directory_person(person)
    }

    fn typing_hints(&self, conversation_id: &str) -> Result<Vec<TypingHint>, ProviderError> {
        self.inner.typing_hints(conversation_id)
    }

    fn read_receipts(&self, conversation_id: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        self.inner.read_receipts(conversation_id)
    }

    fn begin_background_read_receipts(&self, conversation_id: &str) -> bool {
        self.inner.begin_background_read_receipts(conversation_id)
    }

    fn take_background_read_receipts(
        &self,
    ) -> Option<(String, Result<Vec<ReadReceipt>, ProviderError>)> {
        self.inner.take_background_read_receipts()
    }
}
