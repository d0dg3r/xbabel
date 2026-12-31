use super::*;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, MessageReminder,
    ReminderChange,
};

/// What a successful action on the open **Conversation** changes on the **Hub**.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AfterOpenAction {
    /// Load the open **Conversation** again, so it shows the change.
    Reload { target_id: String },
    /// One message changed: the next load's copy of it replaces the live line.
    Message {
        account_id: AccountId,
        target_id: String,
        message_id: String,
        change: MessageChange,
    },
    /// The **Provider** no longer holds this **ScheduledMessage**.
    ForgetScheduled {
        account_id: AccountId,
        scheduled_message_id: String,
    },
    /// The older page comes before the open lines of this **Conversation**.
    PrependOlder {
        account_id: AccountId,
        target_id: String,
    },
    /// Teams heard what the user says to a **Conversation** somebody new started.
    ChatRequestAnswered {
        row: (AccountId, String),
        accept: bool,
    },
    /// The service heard what happens to a reminder.
    ReminderChanged {
        account_id: AccountId,
        reminder: MessageReminder,
        change: ReminderChange,
    },
    /// Nothing to show: a card action changes no line.
    Keep,
}

/// What an action did to one message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum MessageChange {
    Edited(String),
    Deleted,
    Restored,
    Reacted,
}

/// Actions the **Hub** started through the action pair and has not taken back yet.
#[derive(Debug, Default)]
pub(crate) struct OpenActions {
    started: Vec<(AccountId, ChatActionTicket, AfterOpenAction)>,
}

#[cfg(test)]
impl HubController {
    /// Tests of the whole **Hub**: an action started through the pair is not taken yet.
    pub(crate) fn has_started_open_actions(&self) -> bool {
        !self.open_actions.started.is_empty()
    }
}

impl HubController {
    /// The actions of a removed **Account** are nobody's to wait for.
    pub(super) fn purge_open_actions(&mut self, account_id: &AccountId) {
        self.open_actions
            .started
            .retain(|(account, _, _)| account != account_id);
    }

    pub(super) fn has_started_open_actions_of(&self, account_id: &AccountId) -> bool {
        self.open_actions
            .started
            .iter()
            .any(|(account, _, _)| account == account_id)
    }
}

fn reload(target_id: &str) -> AfterOpenAction {
    AfterOpenAction::Reload {
        target_id: target_id.to_string(),
    }
}

impl HubController {
    /// Whether no later message than `line` is known. Without a time to compare, a message with
    /// words counts as the newest and one without does not.
    fn is_newest_message(
        &self,
        account_id: &AccountId,
        conversation_id: &str,
        line: &ChatLine,
    ) -> bool {
        let open = self
            .open_thread
            .as_ref()
            .filter(|_| self.is_open_on(account_id, conversation_id))
            .map(|thread| &thread.lines);
        let known = self
            .live_lines(account_id, conversation_id)
            .iter()
            .chain(open.into_iter().flatten())
            .filter(|other| other.id != line.id)
            .filter_map(|other| other.sent_epoch_secs)
            .chain(self.conversation_activity_on(account_id, conversation_id))
            .max();
        match (line.sent_epoch_secs, known) {
            (Some(sent), Some(known)) => sent >= known,
            _ => !line.body.is_empty(),
        }
    }

    pub(crate) fn apply_org_realtime_message(
        &mut self,
        account_id: &AccountId,
        event: &xbabel_teams::teams_engine::chatsvc::MessageEvent,
        line: Option<ChatLine>,
    ) {
        use xbabel_teams::teams_engine::chatsvc::EventKind;
        if !matches!(event.kind, EventKind::NewMessage | EventKind::MessageUpdate) {
            return;
        }
        let Some(conversation_id) = event.conversation_id.as_deref() else {
            return;
        };
        let mut is_new_message = true;
        let reply = line.clone();
        if let Some(line) = line {
            is_new_message = self.deliver_chat_line(account_id, conversation_id, line.clone());
            // An update also comes for an old message: a reaction, an edit, a deletion.
            let arrived = event.kind == EventKind::NewMessage;
            let latest_line = line.list_line();
            if !latest_line.is_empty()
                && (arrived || self.is_newest_message(account_id, conversation_id, &line))
                && let Some(chat) = self
                    .cached_conversations
                    .iter_mut()
                    .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
            {
                // The list shows one line.
                chat.latest_line = latest_line;
                chat.latest_from_self = line.from_self;
                let stored = chat.clone();
                let written = self.store.upsert_conversation(&stored);
                self.note_store_write("upsert_conversation", written);
            }
        }
        if let Some(line) = &reply {
            self.note_transcript_consent_reactions(
                conversation_id,
                line,
                event.received_at.timestamp(),
            );
        }
        if event.kind == EventKind::NewMessage
            && is_new_message
            && let Some(reply) = &reply
        {
            self.note_transcript_consent_reply(
                conversation_id,
                reply,
                Some(event.received_at.timestamp()),
            );
        }
        if event.kind == EventKind::NewMessage && is_new_message {
            self.note_read_receipts_stale(account_id, conversation_id);
            let is_active_call_chat =
                self.call.active_call_conversation_id.as_deref() == Some(conversation_id);
            if is_active_call_chat {
                if !self.config.call_cockpit.chat.open {
                    self.call.call_chat_unread_count =
                        self.call.call_chat_unread_count.saturating_add(1);
                    if let Some(chat) = self
                        .cached_conversations
                        .iter_mut()
                        .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
                    {
                        chat.unread_count = chat.unread_count.saturating_add(1);
                        let stored = chat.clone();
                        let written = self.store.upsert_conversation(&stored);
                        self.note_store_write("upsert_conversation", written);
                    }
                }
            } else if !self.is_open_on(account_id, conversation_id)
                && let Some(chat) = self
                    .cached_conversations
                    .iter_mut()
                    .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
            {
                chat.unread_count = chat.unread_count.saturating_add(1);
                let stored = chat.clone();
                let written = self.store.upsert_conversation(&stored);
                self.note_store_write("upsert_conversation", written);
            }
        }
    }

    pub(crate) fn apply_org_typing(
        &mut self,
        account_id: &AccountId,
        hint: xbabel_core::TypingHint,
        active: bool,
    ) {
        let hints = self
            .live_typing_hints
            .entry((account_id.clone(), hint.conversation_or_channel_id.clone()))
            .or_default();
        hints.retain(|existing| existing.participant_id != hint.participant_id);
        if active {
            hints.push(hint);
        }
    }

    pub(crate) fn apply_org_presence(
        &mut self,
        account_id: &AccountId,
        updates: Vec<xbabel_teams::org_realtime::OrgPresenceUpdate>,
    ) {
        for update in updates {
            let participant_id = Self::presence_participant_key(&update.participant_id);
            let key = (account_id.clone(), participant_id);
            if update.device_unstated {
                // A lookup that already found no device keeps its answer. Otherwise Offline
                // shows, and the next tick asks the lookup whether Teams knows a device.
                let from_lookup = matches!(self.presence_seen.get(&key), Some((_, false)));
                if from_lookup && self.live_participant_presence.get(&key) == Some(&None) {
                    continue;
                }
                self.presence_seen.remove(&key);
            } else {
                self.presence_seen
                    .insert(key.clone(), (self.presence_clock, true));
            }
            self.live_participant_presence.insert(key, update.status);
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(in super::super) fn presence_participant_key(participant_id: &str) -> String {
        if participant_id.starts_with("8:live:") {
            participant_id.to_string()
        } else {
            participant_id
                .strip_prefix("8:orgid:")
                .unwrap_or(participant_id)
                .to_string()
        }
    }

    /// The Hub tick passes the time; a stale **Presence** is asked again from it.
    pub fn set_presence_clock(&mut self, now_epoch_secs: i64) {
        self.presence_clock = now_epoch_secs;
    }

    /// The last reading for a **Participant**. The outer `None` means nobody asked or answered
    /// yet, the inner `None` that Teams knows no **Presence** for the person.
    pub(super) fn live_presence_reading(
        &self,
        account_id: &AccountId,
        participant_id: &str,
    ) -> Option<Option<PresenceStatus>> {
        self.live_participant_presence
            .get(&(
                account_id.clone(),
                Self::presence_participant_key(participant_id),
            ))
            .copied()
    }

    /// **Presence** of the other person of a direct **Conversation** for list, header and
    /// inspector: the last reading, or what the listing said when there is none.
    pub(super) fn direct_presence(&self, chat: &ConversationSummary) -> Option<PresenceStatus> {
        chat.direct_participant_id
            .as_deref()
            .and_then(|id| self.live_presence_reading(&chat.account_id, id))
            .unwrap_or(chat.presence)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn participant_presence(
        &self,
        account_id: &AccountId,
        participant_id: &str,
    ) -> Option<PresenceStatus> {
        if let Some(reading) = self.live_presence_reading(account_id, participant_id) {
            return reading;
        }
        self.presence_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .and_then(|provider| provider.presence_for_participant(participant_id).ok())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_call_chat_open(&self) -> bool {
        self.config.call_cockpit.chat.open
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_chat_unread_count(&self) -> u32 {
        self.call.call_chat_unread_count
    }

    #[allow(dead_code)]
    pub fn active_call_conversation_id(&self) -> Option<&str> {
        self.call.active_call_conversation_id.as_deref()
    }

    #[allow(dead_code)]
    pub fn set_active_call_conversation(&mut self, conversation_id: Option<String>) {
        self.call.active_call_conversation_id = conversation_id;
        self.call.call_chat_unread_count = 0;
    }

    pub fn collapse_call_chat(&mut self) {
        self.config.call_cockpit.chat.open = false;
        let _ = self.persist_config();
    }

    pub fn expand_call_chat(&mut self) {
        self.config.call_cockpit.chat.open = true;
        self.clear_active_call_chat_unread();
        let _ = self.persist_config();
    }

    #[allow(dead_code)]
    pub fn toggle_call_chat(&mut self) {
        if self.config.call_cockpit.chat.open {
            self.collapse_call_chat();
        } else {
            self.expand_call_chat();
        }
    }

    pub(crate) fn clear_active_call_chat_unread(&mut self) {
        self.call.call_chat_unread_count = 0;
        if let Some(conversation_id) = self.call.active_call_conversation_id.as_deref()
            && let Some(account_id) = self.call_chat_account(conversation_id)
            && let Some(chat) = self
                .cached_conversations
                .iter_mut()
                .find(|chat| chat.id == conversation_id && chat.account_id == account_id)
        {
            chat.unread_count = 0;
            let stored = chat.clone();
            let written = self.store.upsert_conversation(&stored);
            self.note_store_write("upsert_conversation", written);
        }
    }

    /// The **Account** of the in-call chat: the one the **Call** runs on when it lists the
    /// **Conversation** or no **Account** does.
    pub(in crate::controller) fn call_chat_account(
        &self,
        conversation_id: &str,
    ) -> Option<AccountId> {
        self.active_call_account()
            .filter(|account| {
                self.cached_conversations
                    .iter()
                    .any(|chat| chat.id == conversation_id && &chat.account_id == *account)
            })
            .or_else(|| {
                self.conversation_for(conversation_id)
                    .map(|chat| &chat.account_id)
            })
            .or_else(|| self.active_call_account())
            .cloned()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_chat_lines(&self) -> Vec<ChatLine> {
        let Some(conversation_id) = self.call.active_call_conversation_id.as_deref() else {
            return Vec::new();
        };
        let mut lines = self.call_chat_history.lines.clone();
        let Some(account_id) = self.call_chat_account(conversation_id) else {
            return lines;
        };
        for line in self.live_lines(&account_id, conversation_id) {
            upsert_chat_line(&mut lines, line.clone());
        }
        if let Some(thread) = self.open_thread.as_ref()
            && self.is_open_on(&account_id, conversation_id)
        {
            for line in &thread.lines {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        lines
    }

    pub(in crate::controller) fn open_target_account_id(
        &self,
        target_id: &str,
    ) -> Result<AccountId, ProviderError> {
        if let Some(chat) = self.conversation_for(target_id) {
            return Ok(chat.account_id.clone());
        }
        if let Some(channel) = self.channel_for(target_id) {
            return Ok(channel.account_id.clone());
        }
        Err(ProviderError::new(self.settings_conversation_missing()))
    }

    /// Start `action` on the open **Conversation** through the action pair and return at once.
    fn start_open_action(
        &mut self,
        target_id: &str,
        action: ChatAction,
        after: AfterOpenAction,
        operation: &str,
    ) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        self.start_chat_action(&account_id, action, after, operation)
    }

    /// [`Self::start_open_action`] for an action that changes the message `message_id`.
    fn start_message_action(
        &mut self,
        target_id: &str,
        message_id: &str,
        change: MessageChange,
        action: ChatAction,
        operation: &str,
    ) -> Result<(), ProviderError> {
        let after = AfterOpenAction::Message {
            account_id: self.open_target_account_id(target_id)?,
            target_id: target_id.to_string(),
            message_id: message_id.to_string(),
            change,
        };
        self.start_open_action(target_id, action, after, operation)
    }

    /// Start `action` on `account_id` through the action pair and return at once. An action
    /// the **Provider** does not start fails as unsupported `operation`, as a background
    /// failure does; nothing runs on the caller.
    fn start_chat_action(
        &mut self,
        account_id: &AccountId,
        action: ChatAction,
        after: AfterOpenAction,
        operation: &str,
    ) -> Result<(), ProviderError> {
        if self.is_held_back(account_id, &action) {
            return Err(ProviderError::new(self.chat_request_send_refusal()));
        }
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
        else {
            return Err(ProviderError::new(
                crate::controller::interface_language::chat_provider_missing(
                    self.interface_language,
                ),
            ));
        };
        if let Some(ticket) = provider.begin_chat_action(action) {
            self.open_actions
                .started
                .push((account_id.clone(), ticket, after));
            return Ok(());
        }
        self.finish_chat_action(after, Err(ProviderError::unsupported(operation)))
    }

    /// Tell the **Provider** what the user says to the request `row`.
    pub(super) fn start_chat_request_answer(&mut self, row: (AccountId, String), accept: bool) {
        let action = ChatAction::AnswerChatRequest {
            conversation_id: row.1.clone(),
            accept,
        };
        let after = AfterOpenAction::ChatRequestAnswered {
            row: row.clone(),
            accept,
        };
        if let Err(err) = self.start_chat_action(&row.0, action, after, "answer_chat_request") {
            self.note_chat_request_answer(row, accept, Err(err));
        }
    }

    /// Tell the **Provider** what happens to `reminder`.
    pub(super) fn start_reminder_change(
        &mut self,
        account_id: &AccountId,
        reminder: MessageReminder,
        change: ReminderChange,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::ChangeReminder {
            conversation_id: reminder.conversation_id.clone(),
            root_id: reminder.root_id.clone(),
            message_id: reminder.message_id.clone(),
            change,
        };
        let after = AfterOpenAction::ReminderChanged {
            account_id: account_id.clone(),
            reminder,
            change,
        };
        self.start_chat_action(account_id, action, after, "change_reminder")
    }

    /// A finished action: a failure sets the chat notice, a success shows its change.
    fn finish_chat_action(
        &mut self,
        after: AfterOpenAction,
        result: Result<ChatActionOutcome, ProviderError>,
    ) -> Result<(), ProviderError> {
        if let AfterOpenAction::ChatRequestAnswered { row, accept } = after {
            self.note_chat_request_answer(row, accept, result.map(|_| ()));
            return Ok(());
        }
        if let AfterOpenAction::ReminderChanged {
            account_id,
            reminder,
            change,
        } = &after
        {
            self.note_reminder_change(account_id, reminder.clone(), *change, result.is_ok());
        }
        let outcome = result.as_ref().ok().cloned();
        if let Err(err) = result {
            if let AfterOpenAction::Message {
                account_id,
                target_id,
                message_id,
                change: MessageChange::Edited(text),
            } = after
            {
                self.finish_edit(&account_id, &target_id, &message_id, &text, false);
            }
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        self.chat_error = None;
        match after {
            AfterOpenAction::Message {
                account_id,
                target_id,
                message_id,
                change,
            } => {
                self.change_older_line(&account_id, &target_id, &message_id, &change);
                match change {
                    MessageChange::Edited(text) => {
                        self.finish_edit(&account_id, &target_id, &message_id, &text, true);
                    }
                    MessageChange::Deleted => {
                        self.note_deleted(&account_id, &target_id, &message_id);
                    }
                    MessageChange::Restored => {
                        self.note_restored(&account_id, &target_id, &message_id)
                    }
                    MessageChange::Reacted => {}
                }
                self.await_provider_change(&account_id, &target_id, message_id);
                Ok(())
            }
            AfterOpenAction::Reload { target_id } => self.refresh_open_thread_lines(&target_id),
            AfterOpenAction::ForgetScheduled {
                account_id,
                scheduled_message_id,
            } => {
                self.scheduled_messages.retain(|row| {
                    !(row.account_id == account_id && row.id == scheduled_message_id)
                });
                Ok(())
            }
            AfterOpenAction::PrependOlder {
                account_id,
                target_id,
            } => {
                if let Some(ChatActionOutcome::Older(older)) = outcome {
                    self.hold_older_lines(&account_id, &target_id, older);
                }
                Ok(())
            }
            AfterOpenAction::ChatRequestAnswered { .. }
            | AfterOpenAction::ReminderChanged { .. }
            | AfterOpenAction::Keep => Ok(()),
        }
    }

    /// A finished action this file started: `true` when it was one of them.
    pub(super) fn apply_finished_open_action(
        &mut self,
        account_id: &AccountId,
        action: &FinishedChatAction,
    ) -> bool {
        let started = &mut self.open_actions.started;
        let Some(at) = started
            .iter()
            .position(|(account, ticket, _)| account == account_id && *ticket == action.ticket)
        else {
            return false;
        };
        let (_, _, after) = started.remove(at);
        let result = action.result.clone();
        let _ = self.finish_chat_action(after, result);
        true
    }

    /// Load `target_id` again in the background, while it is the open **Conversation**.
    fn refresh_open_thread_lines(&mut self, target_id: &str) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        if self.is_open_on(&account_id, target_id) {
            self.begin_open_history(&account_id, target_id);
        }
        Ok(())
    }

    /// Edit a message on the open Conversation or Channel.
    pub fn edit_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        let change = MessageChange::Edited(text.to_string());
        let action = ChatAction::EditMessage {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
            text: text.to_string(),
        };
        self.start_message_action(target_id, message_id, change, action, "edit_message")
    }

    /// Soft-delete a message on the open Conversation or Channel.
    pub fn soft_delete_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::DeleteMessage {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
        };
        let change = MessageChange::Deleted;
        self.start_message_action(target_id, message_id, change, action, "soft_delete_message")
    }

    /// Undo a soft-delete on the open Conversation or Channel.
    pub fn undo_delete_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::UndoDeleteMessage {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
        };
        let change = MessageChange::Restored;
        self.start_message_action(target_id, message_id, change, action, "undo_delete_message")
    }

    /// Prepend the previous message page on the open **Conversation**, in the background. A
    /// second ask while one runs, or before the latest page landed, does nothing.
    pub fn load_older_open_lines(&mut self) -> Result<(), ProviderError> {
        let Some(target_id) = self
            .open_thread
            .as_ref()
            .map(|thread| thread.conversation_id.clone())
        else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        let after = AfterOpenAction::PrependOlder {
            account_id: self.open_target_account_id(&target_id)?,
            target_id: target_id.clone(),
        };
        let running = self
            .open_actions
            .started
            .iter()
            .any(|(_, _, started)| *started == after);
        if running || self.open_history_mark() == Some(HistoryMark::Loading) {
            return Ok(());
        }
        let action = ChatAction::LoadOlderMessages {
            conversation_id: target_id.clone(),
        };
        self.start_open_action(&target_id, action, after, "older_messages")
    }

    /// No later load brings an older message again, so its held copy takes the change here. A
    /// reaction comes with the live event of the **Provider**.
    fn change_older_line(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        message_id: &str,
        change: &MessageChange,
    ) {
        let Some(line) = self.older_line_mut(account_id, target_id, message_id) else {
            return;
        };
        match change {
            MessageChange::Edited(text) => {
                // A quote stands before the user's own words and stays.
                let own = line.own_text.as_deref().unwrap_or(&line.body);
                let quoted = line.body.strip_suffix(own).unwrap_or_default().to_owned();
                line.body = format!("{quoted}{text}");
                line.own_text = line.own_text.is_some().then(|| text.clone());
                line.edited = true;
            }
            MessageChange::Deleted => line.deleted = true,
            MessageChange::Restored => line.deleted = false,
            MessageChange::Reacted => return,
        }
        let lines = self.held_lines(account_id, target_id);
        if let Some(open) = self.open_lines_on(account_id, target_id) {
            *open = lines;
        }
    }

    /// Typing hints for the open Conversation or Channel.
    pub fn open_typing_hints(
        &self,
        target_id: &str,
    ) -> Result<Vec<xbabel_core::TypingHint>, ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        self.typing_hints_on(&account_id, target_id)
    }

    /// Typing hints for the in-call chat.
    pub fn call_chat_typing_hints(&self) -> Vec<xbabel_core::TypingHint> {
        let Some(conversation_id) = self.active_call_conversation_id() else {
            return Vec::new();
        };
        self.call_chat_account(conversation_id)
            .and_then(|account_id| self.typing_hints_on(&account_id, conversation_id).ok())
            .unwrap_or_default()
    }

    fn typing_hints_on(
        &self,
        account_id: &AccountId,
        target_id: &str,
    ) -> Result<Vec<xbabel_core::TypingHint>, ProviderError> {
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
        else {
            return Err(ProviderError::new(
                crate::controller::interface_language::chat_provider_missing(
                    self.interface_language,
                ),
            ));
        };
        let mut hints = provider.typing_hints(target_id)?;
        if let Some(live) = self
            .live_typing_hints
            .get(&(account_id.clone(), target_id.to_string()))
        {
            for hint in live {
                if !hints
                    .iter()
                    .any(|existing| existing.participant_id == hint.participant_id)
                {
                    hints.push(hint.clone());
                }
            }
        }
        Ok(hints)
    }

    /// Add a reaction on a message in the open Conversation or Channel.
    pub fn add_open_reaction(
        &mut self,
        target_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::AddReaction {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
            reaction: reaction.to_string(),
        };
        let change = MessageChange::Reacted;
        self.start_message_action(target_id, message_id, change, action, "add_reaction")
    }

    /// Send a GIF into the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn send_open_gif(
        &mut self,
        target_id: &str,
        gif_url: &str,
        title: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::SendGif {
            conversation_id: target_id.to_string(),
            gif_url: gif_url.to_string(),
            title: title.to_string(),
        };
        self.start_open_action(target_id, action, reload(target_id), "send_gif")
    }

    /// Invoke an Adaptive Card action on the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn invoke_open_card_action(
        &mut self,
        target_id: &str,
        message_id: &str,
        action_name: &str,
        action_value_json: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::InvokeCardAction {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
            action_name: action_name.to_string(),
            action_value_json: action_value_json.to_string(),
        };
        self.start_open_action(
            target_id,
            action,
            AfterOpenAction::Keep,
            "invoke_card_action",
        )
    }

    /// Remember a chatsvc **ScheduledMessage** (Hub does not invent the send clock).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn remember_scheduled_message(&mut self, message: xbabel_core::ScheduledMessage) {
        self.scheduled_messages
            .retain(|row| !(row.id == message.id && row.account_id == message.account_id));
        self.scheduled_messages.push(message);
    }

    /// Cancel a remembered **ScheduledMessage** through the ChatProvider (Teams holds the clock).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn cancel_scheduled_message(
        &mut self,
        account_id: &AccountId,
        scheduled_message_id: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::CancelScheduledMessage {
            scheduled_message_id: scheduled_message_id.to_string(),
        };
        let after = AfterOpenAction::ForgetScheduled {
            account_id: account_id.clone(),
            scheduled_message_id: scheduled_message_id.to_string(),
        };
        self.start_chat_action(account_id, action, after, "cancel_scheduled_message")
    }

    pub fn scheduled_messages(&self) -> &[xbabel_core::ScheduledMessage] {
        &self.scheduled_messages
    }

    #[allow(dead_code)]
    pub fn note_new_message(&mut self, conversation_id: &str, local_hour: u8) -> HubAlert {
        let stored = self
            .cached_conversations
            .iter_mut()
            .find(|chat| chat.id == conversation_id)
            .map(|chat| {
                chat.unread_count = chat.unread_count.saturating_add(1);
                chat.clone()
            });
        if let Some(stored) = stored {
            let written = self.store.upsert_conversation(&stored);
            self.note_store_write("upsert_conversation", written);
        }
        let context = self
            .conversation_for(conversation_id)
            .map(|chat| chat.context)
            .unwrap_or(ContextKind::Work);
        let allowed = self.quiet_allows(context, local_hour);
        let account_id = self
            .conversation_for(conversation_id)
            .map(|chat| chat.account_id.clone());
        HubAlert {
            badge: true,
            sound: self.hub_notification_sound() && allowed,
            desktop: allowed,
            account_id,
            conversation_id: Some(conversation_id.to_owned()),
        }
    }
}
