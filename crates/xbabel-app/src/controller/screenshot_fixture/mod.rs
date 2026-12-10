//! Dev fixtures (cargo feature `screenshot-fixtures`): a fixture chat **Provider** for one
//! Teams Org **Account**, so a screen state such as `chat-open` shows a real-looking
//! **Conversation** without a live **Session**. Used by the README screenshot run and by
//! other dev runs (frame budget). Never in a release build.

use super::screen_state::ScreenState;
use super::*;

mod chat;

use chat::{ANNA_CONVERSATION_ID, FixtureChat};

/// Screen states only a build with the dev fixtures knows, with their `XBABEL_SCREEN` names.
pub(super) const FIXTURE_SCREEN_STATE_NAMES: [(ScreenState, &str); 1] =
    [(ScreenState::ChatOpen, "chat-open")];

impl HubController {
    /// Hub start, before `apply_named_screen_state`: for a fixture screen state, the fixture
    /// chat **Provider** joins the first Teams Org **Account** through `attach_chat_provider`,
    /// the same method a live **Session** uses. `now_epoch_secs` is the **Hub**'s clock; the
    /// fixture messages are from this morning of that day.
    pub fn attach_dev_fixtures(&mut self, screen: Option<&str>, now_epoch_secs: i64) {
        let fixture_state = screen
            .and_then(|name| name.parse::<ScreenState>().ok())
            .is_some_and(|state| FIXTURE_SCREEN_STATE_NAMES.iter().any(|(s, _)| *s == state));
        if !fixture_state {
            return;
        }
        let Some(account) = self.first_teams_org_account() else {
            return;
        };
        let latest = this_morning(now_epoch_secs, &self.hub_time_zone());
        let fixture = FixtureChat::new(
            account.id,
            account.context,
            self.interface_language,
            latest,
        );
        self.attach_chat_provider(Box::new(fixture));
    }

    fn first_teams_org_account(&self) -> Option<AccountConfig> {
        self.config
            .accounts
            .iter()
            .find(|account| account.provider == ProviderKind::TeamsOrg)
            .cloned()
    }

    /// `chat-open`: Chats with Anna's Direct **Conversation** open and the **Context**
    /// Inspector open. The steps of a list refresh and a row click, minus their saves: the
    /// rows and the messages stay in memory, nothing reaches the config or the store.
    pub(super) fn open_fixture_chat(&mut self) {
        let Some(account) = self.first_teams_org_account() else {
            eprintln!("xbabel-screen-state chat-open: no Teams Org account; ignored");
            return;
        };
        let opened = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account.id)
            .and_then(|provider| {
                let rows = provider.list_conversations().ok()?;
                rows.iter().any(|row| row.id == ANNA_CONVERSATION_ID).then_some(())?;
                let lines = provider.open_stream(ANNA_CONVERSATION_ID).ok()?;
                Some((rows, lines))
            });
        let Some((rows, lines)) = opened else {
            eprintln!("xbabel-screen-state chat-open: no dev fixture attached; ignored");
            return;
        };
        for row in rows {
            self.cached_conversations
                .retain(|chat| !(chat.id == row.id && chat.account_id == row.account_id));
            self.cached_conversations.push(row);
        }
        self.call
            .session_use
            .insert(account.id.clone(), SessionUse::TeamsClient);
        self.show_section(HubSection::Chats);
        self.selected_conversation_account = Some(account.id);
        self.selected_conversation_id = Some(ANNA_CONVERSATION_ID.into());
        self.open_thread = Some(OpenThread {
            conversation_id: ANNA_CONVERSATION_ID.into(),
            lines,
        });
        self.remember_open_row();
        self.context_inspector_open = true;
    }
}

/// 09:25 of the day of `now_epoch_secs` in the **Hub** time zone, or `now` when that is
/// still ahead.
fn this_morning(now_epoch_secs: i64, zone: &str) -> i64 {
    let zone: chrono_tz::Tz = zone.parse().unwrap_or(chrono_tz::UTC);
    let morning = chrono::DateTime::from_timestamp(now_epoch_secs, 0)
        .map(|now| now.with_timezone(&zone).date_naive())
        .and_then(|day| day.and_hms_opt(9, 25, 0))
        .and_then(|at| at.and_local_timezone(zone).earliest())
        .map(|at| at.timestamp());
    morning.map_or(now_epoch_secs, |at| at.min(now_epoch_secs))
}

#[cfg(test)]
mod tests;
