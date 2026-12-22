//! Opening a Slack **Conversation** off the click: start history and mark-read in the background,
//! apply the finished result on a later tick.

use super::*;

/// Slack open whose history and mark-read run off the caller.
#[derive(Debug, Default)]
pub(crate) struct SlackConversationOpen {
    account_id: Option<AccountId>,
    conversation_id: Option<String>,
    pending: bool,
}

impl HubController {
    /// Start a Slack open. The click does not wait on history or mark-read.
    pub(super) fn begin_slack_conversation_open(
        &mut self,
        chat: ConversationSummary,
    ) -> Result<Option<String>, ProviderError> {
        let conversation_id = chat.id.clone();
        if !self
            .chat_providers
            .iter()
            .any(|provider| provider.account_id() == &chat.account_id)
        {
            return Err(ProviderError::new(self.settings_chat_provider_missing()));
        }
        self.slack_conversation_open = SlackConversationOpen {
            account_id: Some(chat.account_id.clone()),
            conversation_id: Some(conversation_id.clone()),
            pending: true,
        };
        self.selected_conversation_account = Some(chat.account_id.clone());
        self.open_thread = Some(OpenThread {
            conversation_id,
            lines: Vec::new(),
        });
        self.remember_open_row();
        Ok(None)
    }

    /// Take a finished Slack open. The one-second tick calls this; it does not read Slack.
    pub(crate) fn take_slack_conversation_open(&mut self) -> bool {
        if !self.slack_conversation_open.pending {
            return false;
        }
        let Some(account_id) = self.slack_conversation_open.account_id.clone() else {
            return false;
        };
        let Some(conversation_id) = self.slack_conversation_open.conversation_id.clone() else {
            return false;
        };
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return false;
        };
        let Some((loaded_id, loaded, marked)) = provider.take_background_open() else {
            return false;
        };
        self.slack_conversation_open.pending = false;
        if loaded_id != conversation_id {
            return false;
        }
        self.apply_slack_conversation_open(&conversation_id, &account_id, loaded, marked);
        true
    }

    fn apply_slack_conversation_open(
        &mut self,
        conversation_id: &str,
        account_id: &AccountId,
        loaded: Result<Vec<ChatLine>, ProviderError>,
        marked: Result<(), ProviderError>,
    ) {
        let Some(chat) = self.conversation_for(conversation_id).cloned() else {
            return;
        };
        let mut lines = match loaded {
            Ok(lines) => lines,
            Err(err) => {
                self.chat_error = Some(err.message);
                return;
            }
        };
        if let Some(extra) = self.live_conversation_lines.get(conversation_id) {
            for line in extra {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        if let Err(err) = &marked
            && !err.is_gated()
        {
            self.chat_error = Some(err.message.clone());
        }
        let mark_failed = marked.as_ref().err().is_some_and(|err| !err.is_gated());
        let mut stored = chat.clone();
        if !mark_failed {
            stored.unread_count = 0;
        }
        let written = self.store.upsert_conversation(&stored);
        if !mark_failed
            && let Some(item) = self
                .cached_conversations
                .iter_mut()
                .find(|item| item.id == conversation_id && item.account_id == *account_id)
        {
            item.unread_count = 0;
        }
        self.open_thread = Some(OpenThread {
            conversation_id: conversation_id.to_string(),
            lines,
        });
        if stored.kind == ConversationKind::Direct
            && let Some(participant_id) = stored.direct_participant_id.clone()
            && let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == account_id)
        {
            let _ = provider.begin_direct_presence(&participant_id);
        }
        self.note_store_write("upsert_conversation", written);
        self.remember_open_row();
        self.request_open_thread_media();
    }
}
