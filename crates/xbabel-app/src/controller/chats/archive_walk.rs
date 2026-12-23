//! The **Conversation** archive walk and «Weitere laden…». The **Provider** walks older pages in
//! the background; the one-second tick starts a walk and takes a finished one, and never waits
//! on a network page (ADR-0033, network-off-the-hub-tick).

use super::*;
use xbabel_core::{ArchiveWalk, ArchiveWalkReach};

impl HubController {
    /// «Weitere laden…» when a visible Account still has an older page under the cap.
    /// Channels does not page the Conversation archive.
    pub fn load_more_conversations_label(&self) -> Option<&'static str> {
        if self.section == HubSection::Channels {
            return None;
        }
        let offered = self
            .chat_providers
            .iter()
            .any(|provider| self.account_can_load_more(provider.as_ref()));
        if !offered {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "Weitere laden…",
            InterfaceLanguage::English => "Load more…",
        })
    }

    /// Append the next older conversations for every visible Account that still has room.
    /// A provider that walks in the background returns at once; the tick takes its page.
    pub fn load_more_conversations(&mut self) {
        let targets: Vec<AccountId> = self
            .chat_providers
            .iter()
            .filter(|provider| self.account_can_load_more(provider.as_ref()))
            .map(|provider| provider.account_id().clone())
            .collect();
        let mut errors = Vec::new();
        for account_id in targets {
            let listed = {
                let Some(provider) = self
                    .chat_providers
                    .iter()
                    .find(|provider| provider.account_id() == &account_id)
                else {
                    continue;
                };
                if provider.begin_background_archive_walk(ArchiveWalkReach::NextPage) {
                    self.archive_walks
                        .insert(account_id, ArchiveWalkPurpose::NextPage);
                    continue;
                }
                provider.load_more_conversations()
            };
            if let Err(message) = self.list_next_page(account_id.clone(), listed) {
                errors.push((account_id, message));
            }
        }
        self.chat_error = None;
        if let Some((account_id, message)) = errors.into_iter().next() {
            self.show_inbox_page_error(account_id, message);
        }
    }

    /// A failed older page is an inbox failure of that **Account**: the status line names
    /// the **Provider** and keeps the raw text for the log.
    fn show_inbox_page_error(&mut self, account_id: AccountId, message: String) {
        self.status_error_origin.inbox = Some((account_id, message.clone()));
        self.chat_error = Some(message);
    }

    /// One more older page for an Account. A gated page is silent.
    fn list_next_page(
        &mut self,
        account_id: AccountId,
        listed: Result<Vec<ConversationSummary>, ProviderError>,
    ) -> Result<(), String> {
        match listed {
            Ok(rows) if rows.is_empty() => Ok(()),
            Ok(rows) => {
                self.append_account_conversations(&account_id, rows);
                let next = self
                    .conversation_pages_listed
                    .get(&account_id)
                    .copied()
                    .unwrap_or(0)
                    + 1;
                self.conversation_pages_listed.insert(account_id, next);
                Ok(())
            }
            Err(err) if err.is_gated() => Ok(()),
            Err(err) => Err(err.message),
        }
    }

    pub(in super::super) fn note_older_pages_pending(&mut self, account_id: &AccountId) {
        let syncs = self.chat_providers.iter().any(|provider| {
            provider.account_id() == account_id && provider.syncs_older_conversation_pages()
        });
        if !syncs {
            return;
        }
        let pending = self.chat_providers.iter().any(|provider| {
            provider.account_id() == account_id && provider.has_older_conversations()
        });
        if pending {
            self.older_pages_pending.insert(account_id.clone());
            self.older_pages_complete.remove(account_id);
        } else {
            self.older_pages_pending.remove(account_id);
            self.older_pages_complete.insert(account_id.clone());
        }
    }

    #[cfg(test)]
    pub fn listed_conversation_pages(&self, account_id: &AccountId) -> u32 {
        self.conversation_pages_listed
            .get(account_id)
            .copied()
            .unwrap_or(0)
    }

    pub(super) fn note_archive_recheck(
        &mut self,
        account_id: &AccountId,
        list: &[ConversationSummary],
    ) {
        let mut seen = HashSet::new();
        let mut hidden = Vec::new();
        for chat in list {
            if !chat.kind.is_stored() {
                continue;
            }
            if self.conversation_is_hidden(chat) {
                hidden.push(chat.id.clone());
            } else {
                seen.insert(chat.id.clone());
            }
        }
        self.drop_conversations(account_id, &hidden);
        self.archive_seen.insert(account_id.clone(), seen);
        let more = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .is_some_and(|provider| provider.has_older_conversations());
        if !more {
            self.prune_unseen_conversations(account_id);
        }
    }

    /// Start the recheck walk of every finished archive that is due. An inbox refresh only
    /// renews what the recheck compares against; it does not start one. A page-1 refresh in
    /// flight resets the cursor the walk would follow, so the recheck waits for it.
    fn start_due_archive_rechecks(&mut self) {
        let due: Vec<AccountId> = self
            .archive_seen
            .keys()
            .filter(|account_id| {
                self.older_pages_complete.contains(*account_id)
                    && !self.archive_walks.contains_key(*account_id)
                    && !self.inbox_refresh_in_flight(account_id)
                    && self
                        .archive_recheck_due
                        .get(*account_id)
                        .is_none_or(|tick| *tick <= self.list_ticks)
            })
            .cloned()
            .collect();
        for account_id in due {
            self.archive_recheck_due
                .insert(account_id.clone(), self.list_ticks + ARCHIVE_RECHECK_TICKS);
            let started = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
                .is_some_and(|provider| {
                    provider.has_older_conversations()
                        && provider.begin_background_archive_walk(ArchiveWalkReach::EveryPage)
                });
            if started {
                self.archive_walks
                    .insert(account_id, ArchiveWalkPurpose::Recheck);
            }
        }
    }

    /// A background page-1 refresh of this Account has started and not been taken yet.
    fn inbox_refresh_in_flight(&self, account_id: &AccountId) -> bool {
        self.chat_providers.iter().any(|provider| {
            provider.account_id() == account_id && provider.background_inbox_refresh_pending()
        })
    }

    /// The recheck walk is back: drop hidden rows, list new ones, prune what it no longer found.
    fn finish_archive_recheck(
        &mut self,
        account_id: AccountId,
        walked: Result<Vec<ConversationSummary>, ProviderError>,
    ) {
        let rows = match walked {
            Ok(rows) => rows,
            Err(err) => {
                if !err.is_gated() {
                    self.show_inbox_page_error(account_id.clone(), err.message);
                }
                self.archive_seen.remove(&account_id);
                return;
            }
        };
        let hidden: Vec<String> = rows
            .iter()
            .filter(|chat| self.conversation_is_hidden(chat))
            .map(|chat| chat.id.clone())
            .collect();
        self.drop_conversations(&account_id, &hidden);
        if let Some(seen) = self.archive_seen.get_mut(&account_id) {
            for chat in &rows {
                if chat.kind.is_stored() && !hidden.iter().any(|id| id == &chat.id) {
                    seen.insert(chat.id.clone());
                }
            }
        }
        let keep: Vec<ConversationSummary> = rows
            .into_iter()
            .filter(|chat| !hidden.iter().any(|id| id == &chat.id))
            .collect();
        self.append_account_conversations(&account_id, keep);
        self.prune_unseen_conversations(&account_id);
    }

    fn prune_unseen_conversations(&mut self, account_id: &AccountId) {
        let Some(seen) = self.archive_seen.get(account_id).cloned() else {
            return;
        };
        let gone: Vec<String> = self
            .cached_conversations
            .iter()
            .filter(|chat| &chat.account_id == account_id && !seen.contains(&chat.id))
            .map(|chat| chat.id.clone())
            .collect();
        self.drop_conversations(account_id, &gone);
        self.archive_seen.remove(account_id);
    }

    fn drop_conversations(&mut self, account_id: &AccountId, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        self.cached_conversations
            .retain(|chat| &chat.account_id != account_id || !ids.iter().any(|id| id == &chat.id));
        if self.selected_conversation_account.as_ref() == Some(account_id)
            && self
                .selected_conversation_id
                .as_ref()
                .is_some_and(|id| ids.iter().any(|gone| gone == id))
        {
            self.selected_conversation_id = None;
        }
        for id in ids {
            let written = self.store.delete_conversation(account_id, id);
            self.note_store_write("delete_conversation", written);
        }
    }

    /// The one-second tick asks for the list. The provider walks; no page number is passed.
    /// `true` when that ask changed the conversations, so the shell can repaint.
    pub fn ask_conversation_list(&mut self) -> bool {
        let before = self.cached_conversations.len();
        self.list_ticks += 1;
        self.start_due_archive_rechecks();
        self.continue_older_conversations();
        self.cached_conversations.len() != before
    }

    /// Start the background walk of every Account whose older pages are still to come.
    /// The provider chooses the pages. A failed page keeps the chats already listed and the
    /// rows walked before it.
    pub fn continue_older_conversations(&mut self) {
        let accounts: Vec<AccountId> = self.older_pages_pending.iter().cloned().collect();
        for account_id in accounts {
            if self.archive_walks.contains_key(&account_id) {
                continue;
            }
            let started = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
                .is_some_and(|provider| {
                    provider.begin_background_archive_walk(ArchiveWalkReach::EveryPage)
                });
            if started {
                self.archive_walks
                    .insert(account_id, ArchiveWalkPurpose::FirstWalk);
            } else {
                self.older_pages_pending.remove(&account_id);
            }
        }
        self.take_archive_walks();
    }

    /// Take every finished background walk and apply its rows at once.
    fn take_archive_walks(&mut self) {
        let walking: Vec<(AccountId, ArchiveWalkPurpose)> = self
            .archive_walks
            .iter()
            .map(|(account_id, purpose)| (account_id.clone(), *purpose))
            .collect();
        for (account_id, purpose) in walking {
            let provider = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id);
            let taken = provider.and_then(|provider| provider.take_background_archive_walk());
            let Some(walk) = taken else {
                // A stopped or replaced **Provider** lost the walk: drop it unfinished, so a
                // first walk starts again on the next tick.
                if !provider.is_some_and(|provider| provider.background_archive_walk_pending()) {
                    self.archive_walks.remove(&account_id);
                }
                continue;
            };
            self.archive_walks.remove(&account_id);
            match purpose {
                ArchiveWalkPurpose::FirstWalk => self.finish_first_walk(account_id, walk),
                ArchiveWalkPurpose::Recheck => {
                    let walked = match walk.failed {
                        Some(err) => Err(err),
                        None => Ok(walk.rows),
                    };
                    self.finish_archive_recheck(account_id, walked);
                }
                ArchiveWalkPurpose::NextPage => {
                    let _ = self.list_next_page(account_id.clone(), Ok(walk.rows));
                    self.note_failed_walk_page(account_id, walk.failed);
                }
            }
        }
    }

    /// The first walk is back. A failed page ends it unfinished and keeps the rows walked
    /// before it; the next inbox refresh starts the walk again.
    fn finish_first_walk(&mut self, account_id: AccountId, walk: ArchiveWalk) {
        self.older_pages_pending.remove(&account_id);
        self.append_account_conversations(&account_id, walk.rows);
        if walk.failed.is_some() {
            self.note_failed_walk_page(account_id, walk.failed);
            return;
        }
        let written = self
            .store
            .mark_conversation_archive_walk_finished(&account_id);
        self.note_store_write("mark_conversation_archive_walk_finished", written);
        self.archive_recheck_due
            .insert(account_id.clone(), self.list_ticks + ARCHIVE_RECHECK_TICKS);
        self.older_pages_complete.insert(account_id);
    }

    /// A gated page is silent; any other failed page shows its error.
    fn note_failed_walk_page(&mut self, account_id: AccountId, failed: Option<ProviderError>) {
        if let Some(err) = failed.filter(|err| !err.is_gated()) {
            self.show_inbox_page_error(account_id, err.message);
        }
    }

    /// The loading line under the chat list: a wrapped **Account**'s first list, then older pages.
    pub fn older_chats_label(&self) -> Option<&'static str> {
        if self.section == HubSection::Channels {
            return None;
        }
        if self.first_chat_list_loading() {
            return Some(match self.interface_language {
                InterfaceLanguage::German => "Chats werden geladen…",
                InterfaceLanguage::English => "Loading chats…",
            });
        }
        let pending = self
            .older_pages_pending
            .iter()
            .any(|account_id| !self.chat_account_disabled(account_id));
        if !pending {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "Ältere Chats werden geladen…",
            InterfaceLanguage::English => "Loading older chats…",
        })
    }

    fn account_can_load_more(&self, provider: &dyn ChatProvider) -> bool {
        let account_id = provider.account_id();
        if self.older_pages_pending.contains(account_id)
            || self.archive_walks.contains_key(account_id)
            || self.inbox_refresh_in_flight(account_id)
            || self.chat_account_disabled(account_id)
        {
            return false;
        }
        let Some(context) = self
            .config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.context)
        else {
            return false;
        };
        if !self.context_filter.matches(context) {
            return false;
        }
        let health = self
            .observed_health
            .get(account_id)
            .copied()
            .unwrap_or_else(|| provider.session_health());
        if health != SessionHealth::Connected {
            return false;
        }
        let listed = self
            .conversation_pages_listed
            .get(account_id)
            .copied()
            .unwrap_or(0);
        if !provider.has_older_conversations() {
            return false;
        }
        provider.syncs_older_conversation_pages()
            || (1..CONVERSATION_ARCHIVE_PAGE_CAP).contains(&listed)
    }

    fn append_account_conversations(
        &mut self,
        account_id: &AccountId,
        list: Vec<ConversationSummary>,
    ) {
        for chat in list {
            if &chat.account_id != account_id || !chat.kind.is_stored() {
                continue;
            }
            let known = self
                .cached_conversations
                .iter_mut()
                .find(|existing| existing.id == chat.id && existing.account_id == chat.account_id);
            let stored = match known {
                // A row of an older version can have no line where this one names a picture.
                // A line that is there may be newer than the walk.
                Some(known) if known.latest_line.is_empty() && !chat.latest_line.is_empty() => {
                    known.latest_line = chat.latest_line;
                    known.latest_from_self = chat.latest_from_self;
                    known.clone()
                }
                Some(_) => continue,
                None => {
                    self.cached_conversations.push(chat.clone());
                    chat
                }
            };
            let written = self.store.upsert_conversation(&stored);
            self.note_store_write("upsert_conversation", written);
        }
    }
}
