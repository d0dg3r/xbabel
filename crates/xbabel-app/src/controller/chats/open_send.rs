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
    #[cfg(test)]
    pub fn open_channel(&mut self, channel_id: &str) -> Result<(), ProviderError> {
        let channel = self.channel_for(channel_id).cloned();
        self.open_found_channel(channel)
    }

    /// The cached **Channel** `channel_id`, from the selected **Account** when ids repeat.
    pub(in crate::controller) fn channel_for(&self, channel_id: &str) -> Option<&ChannelSummary> {
        let account = self.selected_conversation_account.as_ref();
        let listed = || {
            self.cached_channels
                .iter()
                .filter(|channel| channel.id == channel_id)
        };
        listed()
            .find(|channel| Some(&channel.account_id) == account)
            .or_else(|| listed().next())
    }

    /// Open the **Channel** `channel_id` of `account_id` (ids can repeat across Accounts).
    pub fn open_account_channel(
        &mut self,
        account_id: &AccountId,
        channel_id: &str,
    ) -> Result<(), ProviderError> {
        let channel = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == channel_id && &channel.account_id == account_id)
            .cloned();
        self.open_found_channel(channel)
    }

    fn open_found_channel(&mut self, channel: Option<ChannelSummary>) -> Result<(), ProviderError> {
        let Some(channel) = channel else {
            return Err(ProviderError::new("Channel nicht gefunden"));
        };
        let channel_id = channel.id.as_str();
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
        self.note_opening();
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

    pub(in crate::controller) fn account_on_open_icon(&self, id: &str) -> Option<AccountId> {
        if self.section == HubSection::Channels
            || (self.stream.opened_from_today() && self.channel_for(id).is_some())
        {
            return self
                .channel_for(id)
                .map(|channel| channel.account_id.clone());
        }
        self.conversation_for(id)
            .map(|chat| chat.account_id.clone())
    }

    pub(in crate::controller) fn send_text_on_account(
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
        self.check_accepted(account_id, target_id)?;
        if account_id == &jitsi_hub_account_id() {
            if let Err(err) = self.send_jitsi_meeting_chat(text) {
                self.chat_error = Some(err.message.clone());
                return Err(err);
            }
            let local_id = self.next_local_line_id();
            self.show_local_line(account_id, target_id, &local_id, text);
        } else if !self.has_chat_provider(account_id) {
            return Err(ProviderError::new(self.settings_chat_provider_missing()));
        } else {
            self.start_pending_send(account_id, target_id, text);
        }
        self.chat_error = None;
        Ok(())
    }
}
