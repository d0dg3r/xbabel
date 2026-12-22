//! Minute refresh of the latest fifty lines of an open Slack **Conversation**.
//! The one-second tick applies a finished background load and never reads Slack history
//! on the caller.

use super::*;

/// One-second ticks between two latest-page refreshes of the open Slack **Conversation**.
const OPEN_SLACK_REFRESH_TICKS: u64 = 60;

/// Background latest-page refresh of the open Slack **Conversation**.
#[derive(Debug, Default)]
pub(crate) struct OpenSlackRefresh {
    conversation_id: Option<String>,
    ticks: u64,
    pending: bool,
}

impl HubController {
    /// The one-second tick: apply a finished Slack latest-page load, and after a minute
    /// start the next background load. Does not call Slack history on the caller.
    pub(crate) fn apply_open_slack_latest_page(&mut self) -> bool {
        let Some(conversation_id) = self
            .open_thread
            .as_ref()
            .map(|open| open.conversation_id.clone())
        else {
            self.open_slack_refresh = OpenSlackRefresh::default();
            return false;
        };
        let Some(account_id) = self
            .conversation_for(&conversation_id)
            .map(|chat| chat.account_id.clone())
        else {
            return false;
        };
        if self.provider_of_account(&account_id) != ProviderKind::Slack {
            self.open_slack_refresh = OpenSlackRefresh::default();
            return false;
        }
        if self.open_slack_refresh.conversation_id.as_deref() != Some(conversation_id.as_str()) {
            self.open_slack_refresh = OpenSlackRefresh {
                conversation_id: Some(conversation_id.clone()),
                ..OpenSlackRefresh::default()
            };
        }
        let applied = self.take_open_slack_latest_page(&conversation_id, &account_id);
        self.open_slack_refresh.ticks = self.open_slack_refresh.ticks.saturating_add(1);
        if self.open_slack_refresh.ticks >= OPEN_SLACK_REFRESH_TICKS
            && !self.open_slack_refresh.pending
        {
            self.begin_open_slack_latest_page(&conversation_id, &account_id);
            self.open_slack_refresh.ticks = 0;
        }
        applied
    }

    fn take_open_slack_latest_page(
        &mut self,
        conversation_id: &str,
        account_id: &AccountId,
    ) -> bool {
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
        else {
            return false;
        };
        let Some((loaded_id, loaded)) = provider.take_background_latest_messages() else {
            return false;
        };
        self.open_slack_refresh.pending = false;
        if loaded_id != conversation_id {
            return false;
        }
        let Ok(mut lines) = loaded else {
            return false;
        };
        if let Some(extra) = self.live_conversation_lines.get(conversation_id) {
            for line in extra {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        let Some(open) = self.open_thread.as_mut() else {
            return false;
        };
        if open.conversation_id != conversation_id {
            return false;
        }
        let changed = open.lines != lines;
        open.lines = lines;
        changed
    }

    fn begin_open_slack_latest_page(&mut self, conversation_id: &str, account_id: &AccountId) {
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
        else {
            return;
        };
        if provider.begin_background_latest_messages(conversation_id) {
            self.open_slack_refresh.pending = true;
        }
    }
}
