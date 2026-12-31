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
    /// How often a row was opened. Each opening shows the newest message, also of the row that
    /// is already open.
    openings: u64,
    /// The message a clicked link names, until the stream shows it. The next opening drops it.
    pub(in crate::controller) linked_message: Option<xbabel_core::TeamsMessageLink>,
    /// Loads started and not taken yet.
    loading: Vec<(AccountId, String)>,
    /// The latest messages each finished load brought, per **Account** and id.
    loaded: HashMap<(AccountId, String), Vec<ChatLine>>,
    /// The messages before that page, oldest first, once the user loaded older ones.
    older: HashMap<(AccountId, String), Vec<ChatLine>>,
    /// Running loads that show no mark and keep quiet when they fail: the minute refresh.
    quiet: Vec<(AccountId, String)>,
    /// Loads that failed and were not started again, with the **Provider**'s error text.
    failed: HashMap<(AccountId, String), Option<String>>,
    /// Loads asked for while an earlier one of the same id still ran: each starts once that
    /// one lands, so the later request wins.
    again_after_load: Vec<(AccountId, String)>,
    /// Opens whose mark read waits for their load, so it reads up to the loaded messages.
    read_after_load: Vec<(AccountId, String)>,
    /// Messages deleted for good while a load of their **Conversation** ran: that load still
    /// holds them. Gone once it lands, so never more than the running loads saw.
    removed_while_loading: Vec<((AccountId, String), String)>,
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
    /// The id is the **Provider**'s: the line goes only once a load brought that id.
    server_id: bool,
}

impl HubController {
    /// A click, a key or a link opens a row.
    pub(super) fn note_opening(&mut self) {
        self.open_history.openings += 1;
        self.unopened_step = None;
        self.open_history.linked_message = None;
    }

    /// How often a row was opened so far.
    pub(crate) fn openings(&self) -> u64 {
        self.open_history.openings
    }

    /// Start the background load of `conversation_id`. A load the **Provider** does not start
    /// shows as could not load; nothing loads on the caller. `false` without a **Provider**.
    pub(super) fn begin_open_history(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> bool {
        let key = (account_id.clone(), conversation_id.to_string());
        self.open_history.quiet.retain(|quiet| quiet != &key);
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
        // An earlier failure stays noted until a load succeeds: a quiet refresh shows it on.
        if provider.begin_background_latest_messages(conversation_id) {
            for sent in &mut self.open_history.sent_without_id {
                sent.load_started |= sent.key == key;
            }
            self.open_history.loading.push(key);
        } else {
            self.open_history.failed.insert(key, None);
        }
        true
    }

    /// A replaced **Provider** takes its running loads with it: start them on the new one.
    pub(super) fn restart_history_loads(&mut self, account_id: &AccountId) {
        let (lost, running): (Vec<_>, Vec<_>) = std::mem::take(&mut self.open_history.loading)
            .into_iter()
            .partition(|(account, _)| account == account_id);
        self.open_history.loading = running;
        for key in lost {
            let quiet = self.open_history.quiet.contains(&key);
            self.open_history.again_after_load.retain(|k| k != &key);
            self.begin_open_history(&key.0, &key.1);
            if quiet && self.open_history.loading.contains(&key) {
                self.open_history.quiet.push(key);
            }
        }
    }

    /// The **Account**'s chat **Provider** is gone with its running loads: each ends as could
    /// not load, with Retry. No open waits for one any more.
    pub(in crate::controller) fn fail_history_loads(&mut self, account_id: &AccountId) {
        let (lost, running): (Vec<_>, Vec<_>) = std::mem::take(&mut self.open_history.loading)
            .into_iter()
            .partition(|(account, _)| account == account_id);
        self.open_history.loading = running;
        let gone = |key: &(AccountId, String)| &key.0 == account_id;
        self.open_history.again_after_load.retain(|key| !gone(key));
        self.open_history.read_after_load.retain(|key| !gone(key));
        self.open_history
            .removed_while_loading
            .retain(|(key, _)| !gone(key));
        for key in lost {
            self.accept_call_chat_history(&key, &Err(ProviderError::new(String::new())));
            // A quiet refresh stays quiet.
            if !self.open_history.quiet.contains(&key) {
                self.open_history.failed.insert(key, None);
            }
        }
        self.open_history.quiet.retain(|key| !gone(key));
    }

    /// The loads, lines and mark reads of a removed **Account** go with it.
    pub(super) fn purge_open_history(&mut self, account_id: &AccountId) {
        let history = &mut self.open_history;
        let kept = |key: &(AccountId, String)| &key.0 != account_id;
        history.loading.retain(kept);
        history.quiet.retain(kept);
        history.again_after_load.retain(kept);
        history.read_after_load.retain(kept);
        history.loaded.retain(|key, _| kept(key));
        history.older.retain(|key, _| kept(key));
        history.failed.retain(|key, _| kept(key));
        history
            .mark_reads
            .retain(|(account, _, _)| account != account_id);
        history.sent_without_id.retain(|sent| kept(&sent.key));
        history.removed_while_loading.retain(|(key, _)| kept(key));
        self.live_conversation_lines.retain(|key, _| kept(key));
    }

    pub(super) fn has_started_mark_reads_of(&self, account_id: &AccountId) -> bool {
        self.open_history
            .mark_reads
            .iter()
            .any(|(account, _, _)| account == account_id)
    }

    /// Refresh the open lines of `conversation_id` without a mark, unless a load runs.
    pub(super) fn begin_quiet_history_refresh(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) {
        let key = (account_id.clone(), conversation_id.to_string());
        if !self.open_history.loading.contains(&key)
            && self.begin_open_history(account_id, conversation_id)
        {
            self.open_history.quiet.push(key);
        }
    }

    /// The lines the **Hub** already holds for `conversation_id`: the older ones the user
    /// loaded, the last load, then the live lines neither has.
    pub(super) fn held_lines(
        &self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Vec<ChatLine> {
        let key = (account_id.clone(), conversation_id.to_string());
        let history = &self.open_history;
        let pages = [history.older.get(&key), history.loaded.get(&key)];
        let mut lines: Vec<ChatLine> = pages.into_iter().flatten().flatten().cloned().collect();
        for line in self.live_lines(account_id, conversation_id) {
            upsert_chat_line(&mut lines, line.clone());
        }
        lines
    }

    pub(in crate::controller) fn live_lines(
        &self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> &[ChatLine] {
        self.live_conversation_lines
            .get(&(account_id.clone(), conversation_id.to_string()))
            .map_or(&[], Vec::as_slice)
    }

    pub(super) fn live_lines_mut(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> &mut Vec<ChatLine> {
        self.live_conversation_lines
            .entry((account_id.clone(), conversation_id.to_string()))
            .or_default()
    }

    /// The lines on screen, while the row `conversation_id` of `account_id` is the open one.
    pub(super) fn open_lines_on(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Option<&mut Vec<ChatLine>> {
        self.is_open_on(account_id, conversation_id)
            .then_some(self.open_thread.as_mut())
            .flatten()
            .map(|open| &mut open.lines)
    }

    /// The **Provider** removed `message_id` for good: no held copy of its line stays, also
    /// when the load after it fails.
    pub(super) fn drop_held_line(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        message_id: &str,
    ) {
        let kept = |line: &ChatLine| line.id != message_id;
        let key = (account_id.clone(), conversation_id.to_string());
        if self.open_history.loading.contains(&key) {
            let removed = (key.clone(), message_id.to_string());
            self.open_history.removed_while_loading.push(removed);
        }
        let history = &mut self.open_history;
        let pages = [history.loaded.get_mut(&key), history.older.get_mut(&key)];
        for lines in pages.into_iter().flatten() {
            lines.retain(kept);
        }
        if let Some(lines) = self.live_conversation_lines.get_mut(&key) {
            lines.retain(kept);
        }
        if self.is_open_on(account_id, conversation_id)
            && let Some(thread) = self.open_thread.as_mut()
        {
            thread.lines.retain(kept);
        }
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
        for (account_id, conversation_id, mut result) in finished {
            self.filter_removed_lines(&account_id, &conversation_id, &mut result);
            let key = (account_id, conversation_id);
            changed |= self.accept_call_chat_history(&key, &result);
            changed |= self.apply_open_history(key.0, key.1, result);
        }
        if changed {
            self.report_linked_message_not_loaded();
            self.remember_open_row_slot();
        }
        changed
    }

    /// Take from a landed load the messages deleted while it ran.
    fn filter_removed_lines(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        result: &mut Result<Vec<ChatLine>, ProviderError>,
    ) {
        self.open_history
            .removed_while_loading
            .retain(|((account, conversation), message_id)| {
                let of_this = account == account_id && conversation == conversation_id;
                if of_this && let Ok(lines) = result {
                    lines.retain(|line| &line.id != message_id);
                }
                !of_this
            });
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
        let quiet = self.open_history.quiet.contains(&key);
        self.open_history.quiet.retain(|other| other != &key);
        let shown = self.is_open_on(&key.0, &key.1);
        match result {
            Ok(lines) => {
                self.open_history.failed.remove(&key);
                self.drop_lines_the_load_replaced(&key, &lines);
                self.keep_older_than(&key, &lines);
                self.open_history.loaded.insert(key.clone(), lines);
                let reads = &mut self.open_history.read_after_load;
                if let Some(at) = reads.iter().position(|read| read == &key) {
                    reads.remove(at);
                    // Slack keeps its unread count until the mark read went through.
                    let slack = self.provider_of_account(&key.0) == ProviderKind::Slack;
                    if !slack {
                        self.clear_unread(&key.0, &key.1);
                    }
                    if !self.begin_open_mark_read(&key.0, &key.1) && slack {
                        self.clear_unread(&key.0, &key.1);
                    }
                }
                if shown {
                    let lines = self.held_lines(&key.0, &key.1);
                    if let Some(thread) = self.open_thread.as_mut() {
                        thread.lines = lines;
                    }
                } else if self
                    .open_history
                    .linked_message
                    .as_ref()
                    .is_some_and(|linked| linked.conversation_id == key.1)
                {
                    // The user went elsewhere meanwhile: no later load may move the stream.
                    self.open_history.linked_message = None;
                }
            }
            Err(err) => {
                if !quiet {
                    self.open_history
                        .failed
                        .insert(key.clone(), Some(err.message));
                }
            }
        }
        let again = &mut self.open_history.again_after_load;
        if let Some(at) = again.iter().position(|asked| asked == &key) {
            again.remove(at);
            self.begin_open_history(&key.0, &key.1);
        }
        shown
    }

    /// An older page landed: its messages come before the held ones, also in every later load.
    pub(in crate::controller) fn hold_older_lines(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        page: Vec<ChatLine>,
    ) {
        let held = self.held_lines(account_id, conversation_id);
        let key = (account_id.clone(), conversation_id.to_string());
        let mut lines: Vec<ChatLine> = page
            .into_iter()
            .filter(|line| held.iter().all(|known| known.id != line.id))
            .collect();
        let older = self.open_history.older.entry(key).or_default();
        lines.append(older);
        *older = lines;
        let lines = self.held_lines(account_id, conversation_id);
        if let Some(open) = self.open_lines_on(account_id, conversation_id) {
            *open = lines;
        }
    }

    pub(super) fn older_line_mut(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        message_id: &str,
    ) -> Option<&mut ChatLine> {
        let key = (account_id.clone(), conversation_id.to_string());
        let mut lines = self.open_history.older.get_mut(&key)?.iter_mut();
        lines.find(|line| line.id == message_id)
    }

    /// The latest page landed again as `page`. Once the user loaded older messages, everything
    /// held before its first message stays, and what it no longer has in its own range is gone.
    /// A page that no longer reaches the held messages starts over: nobody knows what is
    /// between them.
    fn keep_older_than(&mut self, key: &(AccountId, String), page: &[ChatLine]) {
        if !self.open_history.older.contains_key(key) {
            return;
        }
        let mut held = self.held_lines(&key.0, &key.1);
        let in_page = |line: &ChatLine| page.iter().any(|new| new.id == line.id);
        match held.iter().position(in_page) {
            Some(first) => {
                held.truncate(first);
                // A line on its way has its own place at the end.
                held.retain(|line| !has_local_line_id(&line.id));
                self.open_history.older.insert(key.clone(), held);
            }
            None => {
                self.open_history.older.remove(key);
            }
        }
    }

    /// A send finished without a server id: its line `local_id` stays until the next load of
    /// the **Conversation** brings the **Provider**'s copy. That load starts now while it is open.
    pub(super) fn await_provider_copy(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        local_id: String,
    ) {
        self.await_copy(account_id, conversation_id, local_id, false);
    }

    /// The message `message_id` changed on the **Provider**: its live line stays until a load
    /// brings the **Provider**'s copy. That load starts now while the **Conversation** is open.
    pub(super) fn await_provider_change(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        message_id: String,
    ) {
        self.await_copy(account_id, conversation_id, message_id, true);
    }

    fn await_copy(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        local_id: String,
        server_id: bool,
    ) {
        let key = (account_id.clone(), conversation_id.to_string());
        self.open_history.sent_without_id.push(SentWithoutId {
            key,
            local_id,
            load_started: false,
            server_id,
        });
        if self.is_open_on(account_id, conversation_id) {
            self.begin_open_history(account_id, conversation_id);
        }
    }

    /// The local lines of sends whose copy the landing load of `key` brought.
    fn drop_lines_the_load_replaced(&mut self, key: &(AccountId, String), loaded: &[ChatLine]) {
        let (replaced, waiting) = std::mem::take(&mut self.open_history.sent_without_id)
            .into_iter()
            .partition(|sent| &sent.key == key && sent.load_started);
        self.open_history.sent_without_id = waiting;
        let replaced: Vec<SentWithoutId> = replaced;
        if let Some(lines) = self.live_conversation_lines.get_mut(key) {
            lines.retain(|line| {
                !replaced.iter().any(|sent| {
                    sent.local_id == line.id
                        && (!sent.server_id || loaded.iter().any(|copy| copy.id == line.id))
                })
            });
        }
    }

    pub(in crate::controller) fn is_open_on(
        &self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> bool {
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
    /// not start is skipped like a gated one (`false`).
    pub(super) fn begin_open_mark_read(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> bool {
        let action = ChatAction::MarkRead {
            conversation_id: conversation_id.to_string(),
        };
        if self.is_held_back(account_id, &action) {
            return false;
        }
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
        else {
            return false;
        };
        let started: Option<ChatActionTicket> = provider.begin_chat_action(action);
        if let Some(ticket) = started {
            self.open_history.mark_reads.push((
                account_id.clone(),
                ticket,
                conversation_id.to_string(),
            ));
        }
        started.is_some()
    }

    /// The mark of the open **Conversation** or **Channel** while its latest messages load.
    pub fn open_history_mark(&self) -> Option<HistoryMark> {
        let key = self.open_history_key()?;
        if self.open_history.loading.contains(&key) && !self.open_history.quiet.contains(&key) {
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
    /// A finished mark read: a failure is logged and shows nothing, except on Slack, where it
    /// keeps the unread count and shows the sentence. `false` for another action.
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
        let slack = self.provider_of_account(account_id) == ProviderKind::Slack;
        match &action.result {
            Err(err) if !err.is_gated() => {
                log_failed_mark_read(&conversation_id, err);
                if slack {
                    self.chat_error = Some(err.message.clone());
                }
            }
            _ if slack => self.clear_unread(account_id, &conversation_id),
            _ => {}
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
