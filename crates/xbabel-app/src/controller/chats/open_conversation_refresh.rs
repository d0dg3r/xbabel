//! Minute refresh of the latest fifty lines of an open Slack **Conversation**: a quiet
//! background history load, the same one an open starts (ADR-0038).

use super::*;

/// One-second ticks between two latest-page refreshes of the open Slack **Conversation**.
const OPEN_SLACK_REFRESH_TICKS: u64 = 60;

/// Ticks since the open Slack **Conversation** was last refreshed.
#[derive(Debug, Default)]
pub(crate) struct OpenSlackRefresh {
    conversation_id: Option<String>,
    ticks: u64,
}

impl HubController {
    /// The one-second tick: apply the finished history loads while a Slack **Conversation** is
    /// open, and after a minute start the next one. `true` when the open lines changed.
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
                ticks: 0,
            };
        }
        let applied = self.take_latest_message_loads();
        self.open_slack_refresh.ticks = self.open_slack_refresh.ticks.saturating_add(1);
        if self.open_slack_refresh.ticks >= OPEN_SLACK_REFRESH_TICKS {
            self.begin_quiet_history_refresh(&account_id, &conversation_id);
            self.open_slack_refresh.ticks = 0;
        }
        applied
    }
}
