//! Dev fixtures (cargo feature `screenshot-fixtures`): a fixture chat **Provider** and a
//! fixture **Call** **Provider** for one Teams Org **Account**, so a screen state such as
//! `chat-open` or `call-cockpit` shows a real-looking **Conversation** or **Call** without a
//! live **Session**. Used by the README screenshot run and by
//! other dev runs (frame budget). Never in a release build.

use super::screen_state::ScreenState;
use super::*;

mod call;
mod call_load;
mod chat;

use call::FixtureCall;
use chat::{ANNA_CONVERSATION_ID, FixtureChat};

/// Screen states only a build with the dev fixtures knows, with their `XBABEL_SCREEN` names.
pub(super) const FIXTURE_SCREEN_STATE_NAMES: [(ScreenState, &str); 4] = [
    (ScreenState::ChatOpen, "chat-open"),
    (ScreenState::CallCockpit, "call-cockpit"),
    (ScreenState::CallLoad, "call-load"),
    (ScreenState::CalendarWeek, "calendar-week"),
];

impl HubController {
    /// Hub start, before `apply_named_screen_state`: for a fixture screen state, the fixture
    /// chat and **Call** **Provider**s join the first Teams Org **Account** through
    /// `attach_chat_provider` and `attach_call_provider`, the methods a live **Session** uses. `now_epoch_secs` is the **Hub**'s clock; the
    /// fixture messages are from this morning of that day. For `call-load` the synthetic load
    /// starts on the live event channel too, and nothing attaches without that channel.
    pub fn attach_dev_fixtures(&mut self, screen: Option<&str>, now_epoch_secs: i64) {
        let Some(state) = screen
            .and_then(|name| name.parse::<ScreenState>().ok())
            .filter(|state| {
                matches!(
                    state,
                    ScreenState::ChatOpen | ScreenState::CallCockpit | ScreenState::CallLoad
                )
            })
        else {
            return;
        };
        let Some(account) = self.first_teams_org_account() else {
            return;
        };
        let call = if state == ScreenState::CallLoad {
            let Some(sender) = self
                .live_teams_bridge
                .as_ref()
                .and_then(|bridge| bridge.live_event_sender())
            else {
                eprintln!("xbabel-screen-state call-load: no live event channel; ignored");
                return;
            };
            let streaming = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            call_load::start(
                account.id.clone(),
                sender,
                std::sync::Arc::clone(&streaming),
            );
            FixtureCall::with_load(account.id.clone(), streaming)
        } else {
            FixtureCall::new(account.id.clone())
        };
        let latest = this_morning(now_epoch_secs, &self.hub_time_zone());
        let fixture = FixtureChat::new(
            account.id.clone(),
            account.context,
            self.interface_language,
            latest,
        );
        self.attach_chat_provider(Box::new(fixture));
        self.attach_call_provider(Box::new(call));
        self.dev_fixture_account = Some(account.id);
    }

    /// The fixture **Provider**s stand in for this **Account**'s live **Session**.
    pub(in crate::controller) fn dev_fixture_stands_in_for(&self, account_id: &AccountId) -> bool {
        self.dev_fixture_account.as_ref() == Some(account_id)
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
        let Some((account_id, lines)) = self.show_fixture_rows("chat-open") else {
            return;
        };
        self.show_section(HubSection::Chats);
        self.selected_conversation_account = Some(account_id);
        self.selected_conversation_id = Some(ANNA_CONVERSATION_ID.into());
        self.open_thread = Some(OpenThread {
            conversation_id: ANNA_CONVERSATION_ID.into(),
            lines,
        });
        self.remember_open_row();
        self.context_inspector_open = true;
    }

    /// `call-cockpit`: a 1:1 **Call** with Anna placed through the **Hub**'s own place-call
    /// path. The fixture **Call** **Provider** answers at once, with the camera off. The
    /// «Calendar» companion widget is docked in the shown layout only.
    pub(super) fn open_fixture_call(&mut self) {
        let Some((account_id, _)) = self.show_fixture_rows("call-cockpit") else {
            return;
        };
        self.selected_conversation_account = Some(account_id);
        if let Err(err) = self.place_call(ANNA_CONVERSATION_ID) {
            eprintln!("xbabel-screen-state call-cockpit: {}; ignored", err.message);
            return;
        }
        self.screen_state_docked = Some(xbabel_core::CompanionWidget::Kalender);
    }

    /// `call-load`: the `call-cockpit` **Call** with three cameras and a screen share from the
    /// synthetic load. Logs `xbabel-call-load connected` for `frame-budget.sh --call`.
    pub(super) fn open_fixture_call_load(&mut self) {
        let Some((account_id, _)) = self.show_fixture_rows("call-load") else {
            return;
        };
        self.selected_conversation_account = Some(account_id);
        if let Err(err) = self.place_call(ANNA_CONVERSATION_ID) {
            eprintln!("xbabel-screen-state call-load: {}; ignored", err.message);
            return;
        }
        eprintln!("xbabel-call-load connected streams=4");
    }

    /// The fixture rows in the **Conversation** list and the Teams client **Session** in use,
    /// as a list refresh leaves them, minus its saves. Returns the **Account** and Anna's
    /// messages, or logs one line for `screen` when no fixture is attached.
    fn show_fixture_rows(&mut self, screen: &str) -> Option<(AccountId, Vec<ChatLine>)> {
        let Some(account) = self.first_teams_org_account() else {
            eprintln!("xbabel-screen-state {screen}: no Teams Org account; ignored");
            return None;
        };
        let opened = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account.id)
            .and_then(|provider| {
                let rows = provider.list_conversations().ok()?;
                rows.iter()
                    .any(|row| row.id == ANNA_CONVERSATION_ID)
                    .then_some(())?;
                let lines = provider.open_stream(ANNA_CONVERSATION_ID).ok()?;
                Some((rows, lines))
            });
        let Some((rows, lines)) = opened else {
            eprintln!("xbabel-screen-state {screen}: no dev fixture attached; ignored");
            return None;
        };
        for row in rows {
            self.cached_conversations
                .retain(|chat| !(chat.id == row.id && chat.account_id == row.account_id));
            self.cached_conversations.push(row);
        }
        self.call
            .session_use
            .insert(account.id.clone(), SessionUse::TeamsClient);
        Some((account.id, lines))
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
