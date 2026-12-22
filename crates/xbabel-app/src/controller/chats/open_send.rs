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
        let missing_provider = self.settings_chat_provider_missing();
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &channel.account_id)
        else {
            return Err(ProviderError::new(missing_provider));
        };
        let lines = provider.open_stream(channel_id)?;
        let _ = provider.mark_read(channel_id);
        if let Some(item) = self
            .cached_channels
            .iter_mut()
            .find(|item| item.id == channel_id)
        {
            item.unread_count = 0;
        }
        let mut stored = channel;
        stored.unread_count = 0;
        let written = self.store.upsert_channel(&stored);
        self.note_store_write("upsert_channel", written);
        self.selected_conversation_account = Some(stored.account_id.clone());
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
        let Some(target) = self.stream.send(text) else {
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
        let slack = self.provider_of_account(account_id) == ProviderKind::Slack;
        let sent = if account_id == &jitsi_hub_account_id() {
            self.send_jitsi_meeting_chat(text)
        } else if slack {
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
            if provider.begin_background_send(target_id, text) {
                self.slack_conversation_send =
                    Some((account_id.clone(), target_id.to_string(), text.to_string()));
                return Ok(());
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
            provider.send_text(target_id, text)
        } else {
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
            provider.send_text(target_id, text)
        };
        if let Err(err) = sent {
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        let split = xbabel_core::split_message_code_blocks(text);
        let sent_line = ChatLine {
            id: format!(
                "local-{}",
                self.open_thread
                    .as_ref()
                    .filter(|thread| thread.conversation_id == target_id)
                    .map(|thread| thread.lines.len())
                    .unwrap_or_else(|| {
                        self.live_conversation_lines
                            .get(target_id)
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
                .entry(target_id.to_string())
                .or_default(),
            sent_line,
        );
        self.note_read_receipts_stale(target_id);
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
