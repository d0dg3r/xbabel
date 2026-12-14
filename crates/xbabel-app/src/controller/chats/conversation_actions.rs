use super::*;
use xbabel_core::{ChatAction, ChatActionTicket, FinishedChatAction};

/// What a successful action on the open **Conversation** changes on the **Hub**.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AfterOpenAction {
    /// Load the open **Conversation** again, so it shows the change.
    Reload { target_id: String },
    /// The **Provider** no longer holds this **ScheduledMessage**.
    ForgetScheduled {
        account_id: AccountId,
        scheduled_message_id: String,
    },
    /// Nothing to show: a card action changes no line.
    Keep,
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

fn reload(target_id: &str) -> AfterOpenAction {
    AfterOpenAction::Reload {
        target_id: target_id.to_string(),
    }
}

impl HubController {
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
            is_new_message = self.deliver_chat_line(conversation_id, line.clone());
            if !line.body.is_empty()
                && let Some(chat) = self
                    .cached_conversations
                    .iter_mut()
                    .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
            {
                chat.latest_line = line.body;
                let stored = chat.clone();
                let _ = self.store.upsert_conversation(&stored);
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
            self.note_read_receipts_stale(conversation_id);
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
                        let _ = self.store.upsert_conversation(&stored);
                    }
                }
            } else if self
                .open_thread
                .as_ref()
                .is_none_or(|thread| thread.conversation_id != conversation_id)
                && let Some(chat) = self
                    .cached_conversations
                    .iter_mut()
                    .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
            {
                chat.unread_count = chat.unread_count.saturating_add(1);
                let stored = chat.clone();
                let _ = self.store.upsert_conversation(&stored);
            }
        }
    }

    pub(crate) fn apply_org_typing(&mut self, hint: xbabel_core::TypingHint, active: bool) {
        let hints = self
            .live_typing_hints
            .entry(hint.conversation_or_channel_id.clone())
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
            self.live_participant_presence
                .insert(key.clone(), update.status);
            self.presence_seen.insert(key, (self.presence_clock, true));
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

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn participant_presence(
        &self,
        account_id: &AccountId,
        participant_id: &str,
    ) -> Option<PresenceStatus> {
        if let Some(status) = self.live_participant_presence.get(&(
            account_id.clone(),
            Self::presence_participant_key(participant_id),
        )) {
            return Some(*status);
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
            && let Some(chat) = self
                .cached_conversations
                .iter_mut()
                .find(|chat| chat.id == conversation_id)
        {
            chat.unread_count = 0;
            let stored = chat.clone();
            let _ = self.store.upsert_conversation(&stored);
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_chat_lines(&self) -> Vec<ChatLine> {
        let Some(conversation_id) = self.call.active_call_conversation_id.as_deref() else {
            return Vec::new();
        };
        let mut lines = self.call_chat_history.lines.clone();
        if let Some(extra) = self.live_conversation_lines.get(conversation_id) {
            for line in extra {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        if let Some(thread) = self.open_thread.as_ref()
            && thread.conversation_id == conversation_id
        {
            for line in &thread.lines {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        lines
    }

    pub(super) fn open_target_account_id(
        &self,
        target_id: &str,
    ) -> Result<AccountId, ProviderError> {
        if let Some(chat) = self.conversation_for(target_id) {
            return Ok(chat.account_id.clone());
        }
        if let Some(channel) = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == target_id)
        {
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
        blocking: impl FnOnce(&mut dyn ChatProvider) -> Result<(), ProviderError>,
    ) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        self.start_chat_action(&account_id, action, after, blocking)
    }

    /// Start `action` on `account_id` through the action pair and return at once. A
    /// **Provider** without the pair runs `blocking` on the caller (until ticket 10).
    fn start_chat_action(
        &mut self,
        account_id: &AccountId,
        action: ChatAction,
        after: AfterOpenAction,
        blocking: impl FnOnce(&mut dyn ChatProvider) -> Result<(), ProviderError>,
    ) -> Result<(), ProviderError> {
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        if let Some(ticket) = provider.begin_chat_action(action) {
            self.open_actions
                .started
                .push((account_id.clone(), ticket, after));
            return Ok(());
        }
        let result = blocking(provider.as_mut());
        self.finish_chat_action(after, result)
    }

    /// A finished action: a failure sets the chat notice, a success shows its change.
    fn finish_chat_action(
        &mut self,
        after: AfterOpenAction,
        result: Result<(), ProviderError>,
    ) -> Result<(), ProviderError> {
        if let Err(err) = result {
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        self.chat_error = None;
        match after {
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
            AfterOpenAction::Keep => Ok(()),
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
        let result = action.result.clone().map(|_| ());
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
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn edit_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::EditMessage {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
            text: text.to_string(),
        };
        self.start_open_action(target_id, action, reload(target_id), |provider| {
            provider.edit_message(target_id, message_id, text)
        })
    }

    /// Soft-delete a message on the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn soft_delete_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::DeleteMessage {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
        };
        self.start_open_action(target_id, action, reload(target_id), |provider| {
            provider.soft_delete_message(target_id, message_id)
        })
    }

    /// Undo a soft-delete on the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn undo_delete_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        let action = ChatAction::UndoDeleteMessage {
            conversation_id: target_id.to_string(),
            message_id: message_id.to_string(),
        };
        self.start_open_action(target_id, action, reload(target_id), |provider| {
            provider.undo_delete_message(target_id, message_id)
        })
    }

    /// Publish or clear typing on the open Conversation or Channel. The Hub sends no typing yet.
    #[cfg(test)]
    /// A Personal account whose typing surface is still gated must not paint that gate over the chat list.
    pub fn set_open_typing(&mut self, target_id: &str, active: bool) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        match provider.set_typing(target_id, active) {
            Ok(()) => {
                self.chat_error = None;
                Ok(())
            }
            Err(err) if err.is_gated() => Err(err),
            Err(err) => {
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }

    /// Typing hints for the open Conversation or Channel.
    pub fn open_typing_hints(
        &self,
        target_id: &str,
    ) -> Result<Vec<xbabel_core::TypingHint>, ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        let mut hints = provider.typing_hints(target_id)?;
        if let Some(live) = self.live_typing_hints.get(target_id) {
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
    #[cfg_attr(not(test), allow(dead_code))]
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
        self.start_open_action(target_id, action, reload(target_id), |provider| {
            provider.add_reaction(target_id, message_id, reaction)
        })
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
        self.start_open_action(target_id, action, reload(target_id), |provider| {
            provider.send_gif(target_id, gif_url, title)
        })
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
        self.start_open_action(target_id, action, AfterOpenAction::Keep, |provider| {
            provider.invoke_card_action(target_id, message_id, action_name, action_value_json)
        })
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
        self.start_chat_action(account_id, action, after, |provider| {
            provider.cancel_scheduled_message(scheduled_message_id)
        })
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
            let _ = self.store.upsert_conversation(&stored);
        }
        let context = self
            .conversation_for(conversation_id)
            .map(|chat| chat.context)
            .unwrap_or(ContextKind::Work);
        let allowed = self.quiet_allows(context, local_hour);
        HubAlert {
            badge: true,
            sound: self.hub_notification_sound() && allowed,
            desktop: allowed,
        }
    }
}
