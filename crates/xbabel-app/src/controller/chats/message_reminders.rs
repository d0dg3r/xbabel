//! **MessageReminder**s: messages the user wants to see again. The **Provider** holds them in the **Account**, so they
//! are the same on every device; the **Hub** reads them on the tick, sets them from the message
//! actions, and puts the due ones into the reply list of **Today**.

use super::*;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone, Timelike};
use std::collections::HashSet;
use xbabel_core::{MessageReminder, ReminderChange, TeamsMessageLink};

/// How often the reminders of an **Account** are read again: another device may change them.
const LOAD_EVERY_SECS: i64 = 300;
/// How long after a change here the list of the service may still miss it.
const SETTLE_SECS: i64 = 30;
/// «Morgen» and «Nächste Woche» land at nine, as in Teams.
const MORNING_HOUR: u32 = 9;

/// Conversation or Channel id, then message id.
type Key = (String, String);

/// When a message comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReminderChoice {
    LaterToday,
    Tomorrow,
    NextWeek,
}

impl ReminderChoice {
    /// The time of the choice picked at `now`. `None` when today has no later any more.
    pub(super) fn at(self, now: DateTime<Local>) -> Option<DateTime<Local>> {
        let today = now.date_naive();
        match self {
            Self::LaterToday => later_today(now).filter(|at| at.date_naive() == today),
            Self::Tomorrow => morning(today.succ_opt()?),
            Self::NextWeek => {
                let to_monday = 7 - i64::from(today.weekday().num_days_from_monday());
                morning(today + Duration::days(to_monday))
            }
        }
    }
}

/// An hour from `now`, on the nearest half hour, as Teams counts it.
fn later_today(now: DateTime<Local>) -> Option<DateTime<Local>> {
    let target = now + Duration::hours(1);
    let hour = target.with_minute(0)?.with_second(0)?.with_nanosecond(0)?;
    let minutes = match target.minute() {
        0..15 => 0,
        15..45 => 30,
        _ => 60,
    };
    Some(hour + Duration::minutes(minutes))
}

fn morning(day: NaiveDate) -> Option<DateTime<Local>> {
    let time = NaiveTime::from_hms_opt(MORNING_HOUR, 0, 0)?;
    Local.from_local_datetime(&day.and_time(time)).earliest()
}

/// What the **Hub** knows of the reminders, per **Account**.
#[derive(Debug, Default)]
pub(crate) struct MessageReminders {
    /// The time of the last tick, in Unix seconds; zero before the first one.
    now: i64,
    accounts: HashMap<AccountId, AccountReminders>,
}

#[derive(Debug, Default)]
struct AccountReminders {
    open: Vec<MessageReminder>,
    /// The next read is due at this time.
    next_load: i64,
    /// Changes the service took, which outrank its list until the given time.
    written: HashMap<Key, (Option<MessageReminder>, i64)>,
    /// «Erledigt» on its way to the service.
    finishing: HashSet<Key>,
    /// «Erledigt» the service refused.
    refused: HashSet<Key>,
}

fn key_of(reminder: &MessageReminder) -> Key {
    (
        reminder.conversation_id.clone(),
        reminder.message_id.clone(),
    )
}

impl AccountReminders {
    fn put(&mut self, key: &Key, reminder: Option<MessageReminder>) {
        self.open.retain(|known| &key_of(known) != key);
        self.open.extend(reminder);
        self.open.sort_by_key(|known| known.due_epoch_secs);
    }

    fn take_list(&mut self, listed: Vec<MessageReminder>, now: i64) {
        self.open = listed;
        self.written.retain(|_, (_, until)| *until > now);
        for (key, (reminder, _)) in self.written.clone() {
            self.put(&key, reminder);
        }
    }
}

/// One due reminder in the reply list of **Today**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayReminderRow {
    pub account_id: AccountId,
    pub conversation_id: String,
    pub message_id: String,
    /// Where the message stands: the **Conversation**, the **Channel**, or who wrote it.
    pub title: String,
    pub preview: String,
    pub provider_micro_icon: crate::surface::ProviderMicroIcon,
    /// The service refused «erledigt»; the row stays.
    pub refused: bool,
}

impl HubController {
    /// Every tick: take read reminders and start the reads that are due. `true` when the due
    /// reminders changed.
    pub fn poll_message_reminders(&mut self, now_epoch_secs: i64) -> bool {
        let before = self.today_due_reminders();
        self.message_reminders.now = now_epoch_secs;
        for provider in &self.chat_providers {
            if !provider.message_action_support().remind {
                continue;
            }
            let state = self
                .message_reminders
                .accounts
                .entry(provider.account_id().clone())
                .or_default();
            // A failed read keeps the last known reminders.
            if let Some(Ok(listed)) = provider.take_background_reminders() {
                state.take_list(listed, now_epoch_secs);
            }
            if now_epoch_secs >= state.next_load && provider.begin_background_reminders() {
                state.next_load = now_epoch_secs + LOAD_EVERY_SECS;
            }
        }
        self.today_due_reminders() != before
    }

    /// The due reminders in the active **Context**, longest due first.
    pub fn today_due_reminders(&self) -> Vec<TodayReminderRow> {
        let now = self.message_reminders.now;
        let mut due: Vec<(&AccountId, &AccountReminders, &MessageReminder)> = self
            .message_reminders
            .accounts
            .iter()
            .filter(|(account_id, _)| {
                self.context_filter
                    .matches(self.context_of_account(account_id))
            })
            .flat_map(|(account_id, state)| {
                let open = state.open.iter();
                open.map(move |reminder| (account_id, state, reminder))
            })
            .filter(|(_, state, reminder)| {
                reminder.due_epoch_secs <= now && !state.finishing.contains(&key_of(reminder))
            })
            .collect();
        due.sort_by_key(|(account_id, _, reminder)| {
            (reminder.due_epoch_secs, &account_id.0, &reminder.message_id)
        });
        due.into_iter()
            .map(|(account_id, state, reminder)| TodayReminderRow {
                account_id: account_id.clone(),
                conversation_id: reminder.conversation_id.clone(),
                message_id: reminder.message_id.clone(),
                title: self.reminder_title(account_id, reminder),
                preview: reminder.preview.clone(),
                provider_micro_icon: crate::surface::provider_micro_icon(
                    &self.provider_of_account(account_id),
                ),
                refused: state.refused.contains(&key_of(reminder)),
            })
            .collect()
    }

    fn reminder_title(&self, account_id: &AccountId, reminder: &MessageReminder) -> String {
        let id = &reminder.conversation_id;
        let conversation = self
            .cached_conversations
            .iter()
            .find(|chat| &chat.id == id && &chat.account_id == account_id)
            .map(|chat| self.conversation_row_title(chat));
        let channel = || {
            self.cached_channels
                .iter()
                .find(|channel| &channel.id == id && &channel.account_id == account_id)
                .map(|channel| channel.title.clone())
        };
        conversation
            .or_else(channel)
            .or_else(|| reminder.author_name.clone())
            .unwrap_or_else(|| self.account_display_name(account_id))
    }

    /// Open the message of a due reminder, as a **Today** row opens its stream.
    pub fn open_due_reminder(&mut self, row: &TodayReminderRow) -> Result<(), ProviderError> {
        self.open_today_unread(&row.account_id, &row.conversation_id)?;
        self.clear_linked_message_not_loaded();
        self.open_history.linked_message = Some(TeamsMessageLink {
            conversation_id: row.conversation_id.clone(),
            message_id: row.message_id.clone(),
        });
        Ok(())
    }

    /// «Erledigt»: the row leaves **Today**, and the service completes the reminder. It comes
    /// back when the service refuses.
    pub fn finish_due_reminder(&mut self, row: &TodayReminderRow) {
        let key = (row.conversation_id.clone(), row.message_id.clone());
        let Some(state) = self.message_reminders.accounts.get_mut(&row.account_id) else {
            return;
        };
        let Some(reminder) = state
            .open
            .iter()
            .find(|known| key_of(known) == key)
            .cloned()
        else {
            return;
        };
        state.refused.remove(&key);
        if !state.finishing.insert(key) {
            return;
        }
        let _ = self.start_reminder_change(&row.account_id, reminder, ReminderChange::Done);
    }

    pub fn today_reminder_mark(&self) -> &'static str {
        self.phrase("Erinnerung", "Reminder")
    }

    pub fn today_reminder_done_label(&self) -> &'static str {
        self.phrase("Erledigt", "Done")
    }

    pub fn today_reminder_refused(&self) -> &'static str {
        self.phrase(
            "Nicht erledigt: Der Dienst hat abgelehnt",
            "Not done: the service refused",
        )
    }

    /// Whether a reminder stands on `message_id` of `row`.
    pub(super) fn has_reminder(&self, row: &(AccountId, String), message_id: &str) -> bool {
        self.message_reminders
            .accounts
            .get(&row.0)
            .is_some_and(|state| {
                state
                    .open
                    .iter()
                    .any(|known| known.conversation_id == row.1 && known.message_id == message_id)
            })
    }

    /// The local time of the last tick; `None` before the first one.
    fn reminder_clock(&self) -> Option<DateTime<Local>> {
        let now = self.message_reminders.now;
        (now > 0)
            .then(|| Local.timestamp_opt(now, 0).single())
            .flatten()
    }

    /// The choices of «Erinnern», each with the time it lands on.
    pub(super) fn reminder_choices(&self) -> Vec<(ReminderChoice, String)> {
        let Some(now) = self.reminder_clock() else {
            return Vec::new();
        };
        let english = self.interface_language == InterfaceLanguage::English;
        [
            (
                ReminderChoice::LaterToday,
                "Later today",
                "Später heute",
                "",
            ),
            (ReminderChoice::Tomorrow, "Tomorrow", "Morgen", ""),
            (
                ReminderChoice::NextWeek,
                "Next week",
                "Nächste Woche",
                if english { "Monday " } else { "Montag " },
            ),
        ]
        .into_iter()
        .filter_map(|(choice, in_english, in_german, day)| {
            let at = choice.at(now)?.format("%H:%M");
            let name = if english { in_english } else { in_german };
            Some((choice, format!("{name} ({day}{at})")))
        })
        .collect()
    }

    /// Set the reminder on `line` of the open `row`, or move it.
    pub(super) fn remind_about(
        &mut self,
        row: (AccountId, String),
        line: &ChatLine,
        choice: ReminderChoice,
    ) -> Result<(), ProviderError> {
        let Some(at) = self.reminder_clock().and_then(|now| choice.at(now)) else {
            return Ok(());
        };
        let due_epoch_secs = at.timestamp();
        let mut reminder = reminder_on(&row.1, line);
        reminder.due_epoch_secs = due_epoch_secs;
        let change = ReminderChange::Due { due_epoch_secs };
        self.start_reminder_change(&row.0, reminder, change)
    }

    /// Take the reminder on `line` of the open `row` away.
    pub(super) fn remove_reminder(
        &mut self,
        row: (AccountId, String),
        line: &ChatLine,
    ) -> Result<(), ProviderError> {
        self.start_reminder_change(&row.0, reminder_on(&row.1, line), ReminderChange::Remove)
    }

    /// The service answered a change: keep it, or show the refused «erledigt» again.
    pub(super) fn note_reminder_change(
        &mut self,
        account_id: &AccountId,
        reminder: MessageReminder,
        change: ReminderChange,
        taken: bool,
    ) {
        let until = self.message_reminders.now + SETTLE_SECS;
        let Some(state) = self.message_reminders.accounts.get_mut(account_id) else {
            return;
        };
        let key = key_of(&reminder);
        state.finishing.remove(&key);
        if taken {
            let kept = matches!(change, ReminderChange::Due { .. }).then_some(reminder);
            state.refused.remove(&key);
            state.put(&key, kept.clone());
            state.written.insert(key, (kept, until));
        } else if change == ReminderChange::Done {
            state.refused.insert(key);
        }
    }

    /// The reminders of a removed **Account** go with it.
    pub(super) fn purge_message_reminders(&mut self, account_id: &AccountId) {
        self.message_reminders.accounts.remove(account_id);
    }
}

fn reminder_on(conversation_id: &str, line: &ChatLine) -> MessageReminder {
    MessageReminder {
        conversation_id: conversation_id.to_owned(),
        root_id: line.root_id.clone().unwrap_or_else(|| line.id.clone()),
        message_id: line.id.clone(),
        author_name: line.sender_name.clone(),
        preview: message_actions::quote_preview(&line.body),
        due_epoch_secs: 0,
    }
}
