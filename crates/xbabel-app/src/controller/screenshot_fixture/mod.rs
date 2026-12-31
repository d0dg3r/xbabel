//! Dev fixtures (cargo feature `screenshot-fixtures`): a fixture chat **Provider** and a
//! fixture **Call** **Provider** for one Teams Org **Account**, so a screen state such as
//! `chat-open` or `call-cockpit` shows a real-looking **Conversation** or **Call** without a
//! live **Session**. Used by the README screenshot run and by
//! other dev runs (frame budget). Never in a release build: there `release.rs` stands in for
//! this module with no fixture screen states and the unpinned calendar clock.

use super::screen_state::ScreenState;
use super::*;

mod call;
mod call_load;
mod chat;

use call::FixtureCall;
use chat::{ANNA_CONVERSATION_ID, FixtureChat};

/// A screen state that shows fixture data. Only a build with the dev fixtures knows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureScreen {
    /// Chats with the fixture Direct **Conversation** open.
    ChatOpen,
    /// The same **Conversation** opened from **Today**, beside the companion.
    TodayStream,
    /// The same **Conversation**, with many cards and **CodeBlock**s, for the frame probe.
    ChatCards,
    /// A connected 1:1 **Call** with the fixture **Call** **Provider**.
    CallCockpit,
    /// A connected **Call** with the synthetic picture load of `frame-budget.sh --call`.
    CallLoad,
    /// The Calendar Week view on a pinned calendar clock.
    CalendarWeek,
    /// The command palette open with the query «Anna» and its hits.
    Palette,
}

/// Screen states only a build with the dev fixtures knows, with their `XBABEL_SCREEN` names.
pub(super) const FIXTURE_SCREEN_STATE_NAMES: [(ScreenState, &str); 7] = [
    (
        ScreenState::Fixture(FixtureScreen::TodayStream),
        "today-stream",
    ),
    (ScreenState::Fixture(FixtureScreen::ChatOpen), "chat-open"),
    (ScreenState::Fixture(FixtureScreen::ChatCards), "chat-cards"),
    (
        ScreenState::Fixture(FixtureScreen::CallCockpit),
        "call-cockpit",
    ),
    (ScreenState::Fixture(FixtureScreen::CallLoad), "call-load"),
    (
        ScreenState::Fixture(FixtureScreen::CalendarWeek),
        "calendar-week",
    ),
    (ScreenState::Fixture(FixtureScreen::Palette), "palette"),
];

/// The query the `palette` screen state leaves for the shell: Anna of the fixture chat.
const PALETTE_QUERY: &str = "Anna";

impl HubController {
    /// Hub start, before `apply_named_screen_state`: for a fixture screen state, the fixture
    /// chat and **Call** **Provider**s join the first Teams Org **Account** through
    /// `attach_chat_provider` and `attach_call_provider`, the methods a live **Session** uses. `now_epoch_secs` is the **Hub**'s clock; the
    /// fixture messages are from this morning of that day. For `call-load` the synthetic load
    /// starts on the live event channel too, and nothing attaches without that channel.
    pub fn attach_dev_fixtures(&mut self, screen: Option<&str>, now_epoch_secs: i64) {
        let Some(state) = screen
            .and_then(|name| name.parse::<ScreenState>().ok())
            .and_then(|state| match state {
                ScreenState::Fixture(
                    screen @ (FixtureScreen::ChatOpen
                    | FixtureScreen::TodayStream
                    | FixtureScreen::ChatCards
                    | FixtureScreen::CallCockpit
                    | FixtureScreen::CallLoad),
                ) => Some(screen),
                _ => None,
            })
        else {
            return;
        };
        let Some(account) = self.first_teams_org_account() else {
            return;
        };
        let call = if state == FixtureScreen::CallLoad {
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
        let latest = this_morning(now_epoch_secs, self.hub_tz());
        let fixture = FixtureChat::new(
            account.id.clone(),
            account.context,
            self.interface_language,
            latest,
            state == FixtureScreen::ChatCards,
        );
        self.attach_chat_provider(Box::new(fixture));
        self.attach_call_provider(Box::new(call));
        self.dev_fixture_account = Some(account.id);
    }

    /// Opens a fixture screen state; `apply_screen_state` holds the saves off around it.
    pub(super) fn open_fixture_screen(&mut self, screen: FixtureScreen) {
        match screen {
            FixtureScreen::ChatOpen | FixtureScreen::ChatCards => self.open_fixture_chat(),
            FixtureScreen::TodayStream => {
                self.open_fixture_chat();
                self.show_section(HubSection::Today);
                self.stream.set_from_today(true);
                self.context_inspector_open = false;
            }
            FixtureScreen::CallCockpit => self.open_fixture_call(false),
            FixtureScreen::CallLoad => self.open_fixture_call(true),
            FixtureScreen::CalendarWeek => {
                // Hub-local noon: the week grid opens at the same place every run.
                self.calendar_clock_pin = chrono::NaiveTime::from_hms_opt(12, 0, 0);
                self.open_calendar_view(CalendarView::Week);
            }
            FixtureScreen::Palette => {
                self.pending_palette_query = Some(PALETTE_QUERY.to_string());
            }
        }
    }

    /// The calendar views' «now» from the UI's one wall-clock `reading`: the reading itself,
    /// or, after `calendar-week`, the pinned time of day on the reading's Hub-local day. The
    /// controller never reads the wall clock itself.
    pub fn calendar_clock(
        &self,
        reading: chrono::DateTime<chrono::Utc>,
    ) -> chrono::DateTime<chrono::Utc> {
        let Some(pin) = self.calendar_clock_pin else {
            return reading;
        };
        let zone = self.hub_tz();
        let day = reading.with_timezone(&zone).date_naive();
        day.and_time(pin)
            .and_local_timezone(zone)
            .earliest()
            .map_or(reading, |pinned| pinned.with_timezone(&chrono::Utc))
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
    fn open_fixture_chat(&mut self) {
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
    /// `call-load` (`load`): the same **Call** with three cameras and a screen share from the
    /// synthetic load; it logs `xbabel-call-load connected` for `frame-budget.sh --call`.
    fn open_fixture_call(&mut self, load: bool) {
        let screen = if load { "call-load" } else { "call-cockpit" };
        let Some((account_id, _)) = self.show_fixture_rows(screen) else {
            return;
        };
        self.selected_conversation_account = Some(account_id);
        if let Err(err) = self.place_call(ANNA_CONVERSATION_ID) {
            eprintln!("xbabel-screen-state {screen}: {}; ignored", err.message);
            return;
        }
        if load {
            eprintln!("xbabel-call-load connected streams=4");
        } else {
            self.screen_state_docked = Some(xbabel_core::CompanionWidget::Kalender);
        }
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
fn this_morning(now_epoch_secs: i64, zone: chrono_tz::Tz) -> i64 {
    let morning = chrono::DateTime::from_timestamp(now_epoch_secs, 0)
        .map(|now| now.with_timezone(&zone).date_naive())
        .and_then(|day| day.and_hms_opt(9, 25, 0))
        .and_then(|at| at.and_local_timezone(zone).earliest())
        .map(|at| at.timestamp());
    morning.map_or(now_epoch_secs, |at| at.min(now_epoch_secs))
}

#[cfg(test)]
mod tests;
