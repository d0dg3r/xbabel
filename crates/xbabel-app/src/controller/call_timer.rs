//! The **MeetingTimer** of the live **Call**: the time left, starting one and cancelling it.

use super::*;
use xbabel_core::{CallCommand, CallEvent, MeetingTimer};

/// The minutes the cockpit offers for a new timer.
const TIMER_MINUTES: [u64; 5] = [1, 5, 10, 15, 30];
const MINUTE_MS: u64 = 60_000;

/// What the **Hub** knows of the timer of one **Call**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CallTimer {
    account_id: AccountId,
    timer: Option<MeetingTimer>,
    may_run: bool,
    /// Teams refused the last change.
    refused: bool,
}

/// The timer as the **Call Cockpit** draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallTimerView {
    pub account_id: AccountId,
    /// «Timer» / «Timer».
    pub heading: &'static str,
    /// Time left, `+` in front once the timer ran over. `None`: no timer runs.
    pub time: Option<String>,
    pub over: bool,
    /// «Pausiert» / «Paused».
    pub paused: Option<&'static str>,
    /// «Timer abbrechen» / «Cancel timer», for those who may.
    pub cancel_label: Option<&'static str>,
    /// Minutes and label of each timer this **Account** can start now.
    pub choices: Vec<(u64, String)>,
    pub failure: Option<&'static str>,
}

/// Minutes and seconds of `left_ms`, rounded up as Teams does; `+` for the time run over.
fn time_text(left_ms: i64) -> String {
    let (sign, seconds) = if left_ms < 0 {
        ("+", left_ms.unsigned_abs() / 1000)
    } else {
        ("", left_ms.unsigned_abs().div_ceil(1000))
    };
    let sign = if seconds == 0 { "" } else { sign };
    format!("{sign}{:02}:{:02}", seconds / 60, seconds % 60)
}

impl HubController {
    /// The timer of the live **Call** at `now_ms` (Unix milliseconds). `None` without a timer
    /// when this **Account** may not start one.
    pub fn call_timer_view(&self, now_ms: i64) -> Option<CallTimerView> {
        let active = self.active_call_account()?;
        let known = self
            .call_timer
            .as_ref()
            .filter(|known| &known.account_id == active)?;
        if known.timer.is_none() && !known.may_run {
            return None;
        }
        let left = known.timer.map(|timer| timer.left_at(now_ms));
        Some(CallTimerView {
            account_id: active.clone(),
            heading: self.call_timer_heading(),
            time: left.map(time_text),
            over: left.is_some_and(|left| left <= 0),
            paused: known
                .timer
                .filter(|timer| !timer.running)
                .map(|_| self.call_timer_paused_label()),
            cancel_label: (known.timer.is_some() && known.may_run)
                .then(|| self.call_timer_cancel_label()),
            choices: if known.timer.is_none() {
                TIMER_MINUTES
                    .map(|minutes| (minutes, self.call_timer_minutes_label(minutes)))
                    .into()
            } else {
                Vec::new()
            },
            failure: known.refused.then(|| self.call_timer_failed_line()),
        })
    }

    /// Start a timer of `minutes` for everybody in the meeting.
    pub fn start_call_timer(&mut self, minutes: u64) -> Result<(), ProviderError> {
        self.change_call_timer(CallCommand::StartMeetingTimer(
            minutes.saturating_mul(MINUTE_MS),
        ))
    }

    /// Cancel the running timer for everybody in the meeting.
    pub fn cancel_call_timer(&mut self) -> Result<(), ProviderError> {
        self.change_call_timer(CallCommand::CancelMeetingTimer)
    }

    fn change_call_timer(&mut self, command: CallCommand) -> Result<(), ProviderError> {
        let Some(account_id) = self.active_call_account().cloned() else {
            return Err(ProviderError::new(self.settings_call_provider_missing()));
        };
        if !self.call_timer_of(&account_id).may_run {
            return Ok(());
        }
        self.call_timer_of(&account_id).refused = false;
        let events = {
            let provider = self.call_provider_mut(&account_id)?;
            provider.dispatch_call_command(command)?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Keep what the **Provider** says about the timer of `account_id`'s **Call**.
    pub(crate) fn note_call_timer(&mut self, account_id: &AccountId, event: &CallEvent) {
        match event {
            CallEvent::MeetingTimer(timer) => self.call_timer_of(account_id).timer = *timer,
            CallEvent::MayRunMeetingTimer(may) => self.call_timer_of(account_id).may_run = *may,
            CallEvent::Notice(notice)
                if notice.split('\u{1f}').next() == Some("calls.notice.meeting_timer_failed") =>
            {
                self.call_timer_of(account_id).refused = true;
            }
            _ => {}
        }
    }

    /// Forget the timer of a **Call** that ended.
    pub(crate) fn forget_call_timer(&mut self, account_id: &AccountId) {
        self.call_timer
            .take_if(|known| &known.account_id == account_id);
    }

    fn call_timer_of(&mut self, account_id: &AccountId) -> &mut CallTimer {
        self.call_timer
            .take_if(|known| &known.account_id != account_id);
        self.call_timer.get_or_insert_with(|| CallTimer {
            account_id: account_id.clone(),
            timer: None,
            may_run: false,
            refused: false,
        })
    }
}

#[cfg(test)]
#[path = "call_timer_tests.rs"]
mod tests;
