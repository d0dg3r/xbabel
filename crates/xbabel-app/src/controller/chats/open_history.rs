//! Opening a **Conversation** or a **Channel** without waiting: the background load of its
//! latest messages and its mark read through the chat action pair (ADR-0038).

use super::*;
use xbabel_core::{ChatAction, ChatActionTicket, FinishedChatAction};

/// The mark the open **Conversation** or **Channel** carries while its latest messages load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryMark {
    Loading,
    CouldNotLoad,
}

/// Background loads of latest messages the **Hub** started on an open, and their lines.
#[derive(Debug, Default)]
pub(crate) struct OpenHistory {
    /// Loads started and not taken yet.
    loading: Vec<(AccountId, String)>,
    /// The latest messages each finished load brought, per **Account** and id.
    loaded: HashMap<(AccountId, String), Vec<ChatLine>>,
    /// Loads that failed and were not started again, with the **Provider**'s error text.
    failed: HashMap<(AccountId, String), Option<String>>,
    /// Loads asked for while an earlier one of the same id still ran: each starts once that
    /// one lands, so the later request wins.
    again_after_load: Vec<(AccountId, String)>,
    /// Opens whose mark read waits for their load, so it reads up to the loaded messages.
    read_after_load: Vec<(AccountId, String)>,
    /// Started mark reads: **Account**, ticket and **Conversation**.
    mark_reads: Vec<(AccountId, ChatActionTicket, String)>,
    /// Sent lines still under their local id, because the send answered no server id. The
    /// next load started after the send replaces each with the **Provider**'s copy.
    sent_without_id: Vec<SentWithoutId>,
}

#[derive(Debug)]
struct SentWithoutId {
    key: (AccountId, String),
    local_id: String,
    /// A load of the **Conversation** started after the send finished.
    load_started: bool,
}

impl HubController {
    /// Start the background load of `conversation_id`. A load the **Provider** does not start
    /// shows as could not load; nothing loads on the caller. `false` without a **Provider**.
    pub(super) fn begin_open_history(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> bool {
        let key = (account_id.clone(), conversation_id.to_string());
        if self.open_history.loading.contains(&key) {
            if !self.open_history.again_after_load.contains(&key) {
                self.open_history.again_after_load.push(key);
            }
            return true;
        }
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
        else {
            return false;
        };
        let started = provider.begin_background_latest_messages(conversation_id);
        self.open_history.failed.remove(&key);
        if started {
            for sent in &mut self.open_history.sent_without_id {
                sent.load_started |= sent.key == key;
            }
            self.open_history.loading.push(key);
        } else {
            self.open_history.failed.insert(key, None);
        }
        true
    }

    /// The lines the **Hub** already holds for `conversation_id`: the last load, then the
    /// live lines it does not have.
    pub(super) fn held_lines(
        &self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Vec<ChatLine> {
        let mut lines = self
            .open_history
            .loaded
            .get(&(account_id.clone(), conversation_id.to_string()))
            .cloned()
            .unwrap_or_default();
        for line in self
            .live_conversation_lines
            .get(conversation_id)
            .into_iter()
            .flatten()
        {
            upsert_chat_line(&mut lines, line.clone());
        }
        lines
    }

    /// Every tick: take each finished load of latest messages. `true` when the open
    /// **Conversation** or the in-call chat changed.
    pub fn poll_open_history(&mut self) -> bool {
        self.take_latest_message_loads()
    }

    /// Take the finished loads of every **Provider** and hand each to the open view and the
    /// in-call chat, so neither drops a load the other started.
    pub(super) fn take_latest_message_loads(&mut self) -> bool {
        let mut finished = Vec::new();
        for provider in &self.chat_providers {
            while let Some((id, result)) = provider.take_background_latest_messages() {
                finished.push((provider.account_id().clone(), id, result));
            }
        }
        let mut changed = false;
        for (account_id, conversation_id, result) in finished {
            changed |= self.accept_call_chat_history(&conversation_id, &result);
            changed |= self.apply_open_history(account_id, conversation_id, result);
        }
        if changed {
            self.remember_open_row_slot();
        }
        changed
    }

    fn apply_open_history(
        &mut self,
        account_id: AccountId,
        conversation_id: String,
        result: Result<Vec<ChatLine>, ProviderError>,
    ) -> bool {
        let key = (account_id, conversation_id);
        let Some(at) = self.open_history.loading.iter().position(|k| k == &key) else {
            return false;
        };
        self.open_history.loading.remove(at);
        let shown = self.is_open_on(&key.0, &key.1);
        match result {
            Ok(lines) => {
                self.drop_lines_the_load_replaced(&key);
                self.open_history.loaded.insert(key.clone(), lines);
                let reads = &mut self.open_history.read_after_load;
                if let Some(at) = reads.iter().position(|read| read == &key) {
                    reads.remove(at);
                    self.clear_unread(&key.0, &key.1);
                    self.begin_open_mark_read(&key.0, &key.1);
                }
                if shown {
                    let lines = self.held_lines(&key.0, &key.1);
                    if let Some(thread) = self.open_thread.as_mut() {
                        thread.lines = lines;
                    }
                }
            }
            Err(err) => {
                self.open_history
                    .failed
                    .insert(key.clone(), Some(err.message));
            }
        }
        let again = &mut self.open_history.again_after_load;
        if let Some(at) = again.iter().position(|asked| asked == &key) {
            again.remove(at);
            self.begin_open_history(&key.0, &key.1);
        }
        shown
    }

    /// A send finished without a server id: its line `local_id` stays until the next load of
    /// the **Conversation** brings the **Provider**'s copy. That load starts now while it is open.
    pub(super) fn await_provider_copy(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        local_id: String,
    ) {
        let key = (account_id.clone(), conversation_id.to_string());
        self.open_history.sent_without_id.push(SentWithoutId {
            key,
            local_id,
            load_started: false,
        });
        if self.is_open_on(account_id, conversation_id) {
            self.begin_open_history(account_id, conversation_id);
        }
    }

    /// The local lines of sends whose copy the landing load of `key` brought.
    fn drop_lines_the_load_replaced(&mut self, key: &(AccountId, String)) {
        let (replaced, waiting) = std::mem::take(&mut self.open_history.sent_without_id)
            .into_iter()
            .partition(|sent| &sent.key == key && sent.load_started);
        self.open_history.sent_without_id = waiting;
        let replaced: Vec<SentWithoutId> = replaced;
        if let Some(lines) = self.live_conversation_lines.get_mut(&key.1) {
            lines.retain(|line| !replaced.iter().any(|sent| sent.local_id == line.id));
        }
    }

    pub(super) fn is_open_on(&self, account_id: &AccountId, conversation_id: &str) -> bool {
        self.open_thread
            .as_ref()
            .is_some_and(|open| open.conversation_id == conversation_id)
            && self.selected_conversation_account.as_ref() == Some(account_id)
    }

    /// Mark `conversation_id` read once its started load lands, up to the messages it brought.
    pub(super) fn mark_read_after_load(&mut self, account_id: &AccountId, conversation_id: &str) {
        let key = (account_id.clone(), conversation_id.to_string());
        if !self.open_history.read_after_load.contains(&key) {
            self.open_history.read_after_load.push(key);
        }
    }

    /// The **Conversation** or **Channel** `id` shows and stays read: only once its load landed.
    fn clear_unread(&mut self, account_id: &AccountId, id: &str) {
        if let Some(item) = self
            .cached_conversations
            .iter_mut()
            .find(|item| item.id == id && &item.account_id == account_id)
        {
            item.unread_count = 0;
            let written = self.store.upsert_conversation(item);
            self.note_store_write("upsert_conversation", written);
        }
        if let Some(item) = self
            .cached_channels
            .iter_mut()
            .find(|item| item.id == id && &item.account_id == account_id)
        {
            item.unread_count = 0;
            let written = self.store.upsert_channel(item);
            self.note_store_write("upsert_channel", written);
        }
    }

    /// Mark `conversation_id` read through the action pair. A mark read the **Provider** does
    /// not start is skipped like a gated one; a failure is logged only.
    fn begin_open_mark_read(&mut self, account_id: &AccountId, conversation_id: &str) {
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
        else {
            return;
        };
        let started: Option<ChatActionTicket> = provider.begin_chat_action(ChatAction::MarkRead {
            conversation_id: conversation_id.to_string(),
        });
        if let Some(ticket) = started {
            self.open_history.mark_reads.push((
                account_id.clone(),
                ticket,
                conversation_id.to_string(),
            ));
        }
    }

    /// The mark of the open **Conversation** or **Channel** while its latest messages load.
    pub fn open_history_mark(&self) -> Option<HistoryMark> {
        let key = self.open_history_key()?;
        if self.open_history.loading.contains(&key) {
            Some(HistoryMark::Loading)
        } else if self.open_history.failed.contains_key(&key) {
            Some(HistoryMark::CouldNotLoad)
        } else {
            None
        }
    }

    /// The mark as the open stream shows it: could not load carries the **Provider**'s error
    /// text, such as the Matrix hint to open an undecryptable room in Element.
    pub fn open_history_mark_text(&self) -> Option<String> {
        let mark = self.open_history_mark()?;
        let label = self.chats_history_mark_label(mark);
        let reason = self
            .open_history_key()
            .and_then(|key| self.open_history.failed.get(&key).cloned().flatten())
            .filter(|_| mark == HistoryMark::CouldNotLoad);
        Some(match reason {
            Some(reason) => format!("{label}: {reason}"),
            None => label.to_string(),
        })
    }

    /// Retry on the could-not-load mark: one new load of the open **Conversation**.
    pub fn retry_open_history(&mut self) {
        if let Some((account_id, conversation_id)) = self.open_history_key() {
            self.begin_open_history(&account_id, &conversation_id);
        }
    }

    fn open_history_key(&self) -> Option<(AccountId, String)> {
        let open = self.open_thread.as_ref()?;
        let account_id = self.selected_conversation_account.clone()?;
        Some((account_id, open.conversation_id.clone()))
    }
}

impl HubController {
    /// A finished mark read: a failure is logged and shows nothing. `false` for another action.
    pub(super) fn apply_finished_mark_read(
        &mut self,
        account_id: &AccountId,
        action: &FinishedChatAction,
    ) -> bool {
        let reads = &mut self.open_history.mark_reads;
        let Some(at) = reads
            .iter()
            .position(|(account, ticket, _)| account == account_id && *ticket == action.ticket)
        else {
            return false;
        };
        let (_, _, conversation_id) = reads.remove(at);
        if let Err(err) = &action.result {
            log_failed_mark_read(&conversation_id, err);
        }
        true
    }
}

#[cfg(test)]
impl HubController {
    /// Tests of the whole **Hub**: wait (at most about five seconds) until every started
    /// history load, mark read and action on an open has been taken, as the tick would.
    /// Panics when they have not settled by then.
    pub(crate) fn settle_open_history(&mut self) {
        for _ in 0..2500 {
            self.poll_open_history();
            self.poll_chat_actions();
            if self.open_history.loading.is_empty()
                && self.open_history.mark_reads.is_empty()
                && !self.has_started_open_actions()
            {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("open history, mark reads or open actions did not settle within five seconds");
    }
}

fn log_failed_mark_read(conversation_id: &str, err: &ProviderError) {
    write_error_log_line(format!(
        "mark read of {conversation_id} failed: {}",
        err.message
    ));
}
