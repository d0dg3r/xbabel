use super::*;

impl HubController {
    pub fn send_conversation_text(
        &mut self,
        conversation_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        let Some(chat) = self.conversation_for(conversation_id).cloned() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        self.send_text_on_account(&chat.account_id, conversation_id, text)
    }

    /// Open a **Channel** posts/replies page in the Hub (beside Conversations).
    pub fn open_channel(&mut self, channel_id: &str) -> Result<(), ProviderError> {
        let Some(channel) = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == channel_id)
            .cloned()
        else {
            return Err(ProviderError::new("Channel nicht gefunden"));
        };
        if !matches!(
            self.session_use(&channel.account_id),
            SessionUse::TeamsClient | SessionUse::InCall
        ) {
            return Err(ProviderError::new(
                self.settings_session_not_on_teams_client(),
            ));
        }
        if !self.begin_open_history(&channel.account_id, channel_id) {
            return Err(ProviderError::new(self.settings_chat_provider_missing()));
        }
        self.mark_read_after_load(&channel.account_id, channel_id);
        let lines = self.held_lines(&channel.account_id, channel_id);
        self.selected_conversation_account = Some(channel.account_id.clone());
        self.selected_conversation_id = Some(channel_id.to_string());
        self.open_thread = Some(OpenThread {
            conversation_id: channel_id.to_string(),
            lines,
        });
        self.remember_open_row();
        self.request_open_thread_media();
        self.chat_error = None;
        Ok(())
    }

    /// Send plain text in an open **Channel**.
    #[cfg(test)]
    pub fn send_channel_text(&mut self, channel_id: &str, text: &str) -> Result<(), ProviderError> {
        let Some(channel) = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == channel_id)
            .cloned()
        else {
            return Err(ProviderError::new("Channel nicht gefunden"));
        };
        self.send_text_on_account(&channel.account_id, channel_id, text)
    }

    /// One send on the open **Conversation** or **Channel**. `stream.send` names the row.
    pub fn send_open_text(&mut self, _id: &str, text: &str) -> Result<(), ProviderError> {
        let Some(target) = self.stream.send_target() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        let Some(account_id) = self.account_on_open_icon(&target) else {
            self.remember_open_row();
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        let sent = self.send_text_on_account(&account_id, &target, text);
        self.remember_open_row();
        sent
    }

    fn account_on_open_icon(&self, id: &str) -> Option<AccountId> {
        if self.section == HubSection::Channels {
            return self
                .cached_channels
                .iter()
                .find(|channel| channel.id == id)
                .map(|channel| channel.account_id.clone());
        }
        self.conversation_for(id)
            .map(|chat| chat.account_id.clone())
    }

    fn send_text_on_account(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        if !matches!(
            self.session_use(account_id),
            SessionUse::TeamsClient | SessionUse::InCall
        ) {
            return Err(ProviderError::new(
                self.settings_session_not_on_teams_client(),
            ));
        }
        if account_id == &jitsi_hub_account_id() {
            if let Err(err) = self.send_jitsi_meeting_chat(text) {
                self.chat_error = Some(err.message.clone());
                return Err(err);
            }
            let local_id = self.next_local_line_id();
            self.show_local_line(target_id, &local_id, text);
        } else if !self.has_chat_provider(account_id) {
            return Err(ProviderError::new(self.settings_chat_provider_missing()));
        } else {
            self.start_pending_send(account_id, target_id, text);
        }
        self.chat_error = None;
        Ok(())
    }

    /// Take a finished Slack send. The one-second tick calls this; it does not post to Slack.
    pub(crate) fn take_slack_conversation_send(&mut self) -> bool {
        let Some((account_id, target_id, text)) = self.slack_conversation_send.clone() else {
            return false;
        };
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return false;
        };
        let Some(sent) = provider.take_background_send() else {
            return false;
        };
        self.slack_conversation_send = None;
        if let Err(err) = sent {
            self.chat_error = Some(err.message.clone());
            return true;
        }
        let split = xbabel_core::split_message_code_blocks(&text);
        let sent_line = ChatLine {
            id: format!(
                "local-{}",
                self.open_thread
                    .as_ref()
                    .filter(|thread| thread.conversation_id == target_id)
                    .map(|thread| thread.lines.len())
                    .unwrap_or_else(|| {
                        self.live_conversation_lines
                            .get(&target_id)
                            .map_or(0, Vec::len)
                    })
            ),
            body: split.text.trim().to_string(),
            parts: split.code_blocks,
            edited: false,
            deleted: false,
            from_self: true,
            sender_id: None,
            sender_name: None,
        };
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == target_id
        {
            thread.lines.push(sent_line.clone());
        }
        upsert_chat_line(
            self.live_conversation_lines
                .entry(target_id.clone())
                .or_default(),
            sent_line,
        );
        self.note_read_receipts_stale(&target_id);
        self.chat_error = None;
        true
    }
}
