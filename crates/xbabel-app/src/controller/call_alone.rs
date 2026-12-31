//! Alone in a meeting: the **Hub** asks whether to stay and hangs up without an answer, so no
//! microphone stays open unseen (hub-upstream-ui-ports 29).

use std::time::{Duration, Instant};

use super::*;

/// Microsoft announced 10 and 3 minutes for its own client.
const ASK_AFTER: Duration = Duration::from_secs(10 * 60);
const LEAVE_AFTER: Duration = Duration::from_secs(3 * 60);

/// The company in one meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CallAlone {
    account_id: AccountId,
    /// Somebody else is there now.
    others: bool,
    /// Somebody else was there since the user came or decided to stay.
    had_company: bool,
    alone_since: Option<Instant>,
    /// The user is asked: the minutes left to answer.
    minutes_left: Option<u64>,
}

/// The question on the media stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallAloneView {
    pub account_id: AccountId,
    pub text: String,
    /// «Bleiben» / «Stay».
    pub stay_label: &'static str,
    /// «Auflegen» / «Hang up».
    pub hangup_label: &'static str,
}

impl CallAlone {
    /// Whether nobody answered in time.
    fn is_over(&mut self, now: Instant) -> bool {
        self.minutes_left = None;
        if self.others || !self.had_company {
            self.alone_since = None;
            return false;
        }
        let alone = now.saturating_duration_since(*self.alone_since.get_or_insert(now));
        let Some(asked) = alone.checked_sub(ASK_AFTER) else {
            return false;
        };
        let left = LEAVE_AFTER.saturating_sub(asked);
        self.minutes_left = (!left.is_zero()).then(|| left.as_secs().div_ceil(60).max(1));
        left.is_zero()
    }
}

impl HubController {
    /// Keep whether somebody else is in the meeting of `account_id`.
    pub(crate) fn note_others_in_meeting(&mut self, account_id: AccountId, others: bool) {
        self.call_alone
            .take_if(|known| known.account_id != account_id);
        let known = self.call_alone.get_or_insert(CallAlone {
            account_id,
            others,
            had_company: false,
            alone_since: None,
            minutes_left: None,
        });
        known.others = others;
        if others {
            known.had_company = true;
            known.alone_since = None;
            known.minutes_left = None;
        }
    }

    /// Ask somebody who is alone in a meeting at `now`, or hang up without an answer. Returns
    /// whether the question changed.
    pub fn check_alone_in_meeting(&mut self, now: Instant) -> bool {
        let applies = self.may_be_left_alone();
        let Some(known) = self.call_alone.as_mut() else {
            return false;
        };
        let before = known.minutes_left;
        if !applies {
            // On **Hold** or in the **Lobby** nobody is asked, and the time starts over.
            known.alone_since = None;
            known.minutes_left = None;
            return before.is_some();
        }
        if known.is_over(now) {
            let account_id = known.account_id.clone();
            if self.hangup_call(&account_id).is_ok() {
                self.meeting_notice = Some(self.call_alone_left_notice().into());
            }
            return true;
        }
        before != known.minutes_left
    }

    /// The user stays. The **Hub** asks again only after somebody was there in between.
    pub fn stay_alone_in_meeting(&mut self) {
        if let Some(known) = self.call_alone.as_mut() {
            known.had_company = known.others;
            known.alone_since = None;
            known.minutes_left = None;
        }
    }

    /// The question, while it waits for an answer.
    pub fn call_alone_view(&self) -> Option<CallAloneView> {
        let known = self.call_alone.as_ref()?;
        if self.active_call_account() != Some(&known.account_id) {
            return None;
        }
        Some(CallAloneView {
            account_id: known.account_id.clone(),
            text: self.call_alone_line(known.minutes_left?),
            stay_label: self.call_alone_stay_label(),
            hangup_label: self.calls_hangup_label(),
        })
    }

    /// Forget the company of a **Call** that ended.
    pub(crate) fn forget_call_alone(&mut self, account_id: &AccountId) {
        self.call_alone
            .take_if(|known| &known.account_id == account_id);
    }

    fn may_be_left_alone(&self) -> bool {
        let Some(known) = self.call_alone.as_ref() else {
            return false;
        };
        let on_hold = self.call_hold.as_ref().is_some_and(|(held_in, state)| {
            held_in == &known.account_id && *state != xbabel_core::CallHoldState::Active
        });
        let connected = self.call.call_banner.as_ref().is_some_and(|banner| {
            banner.account_id == known.account_id && banner.state == CallState::Connected
        });
        connected && !on_hold && self.call_lobby_wait.as_ref() != Some(&known.account_id)
    }
}

#[cfg(test)]
#[path = "call_alone_tests.rs"]
mod tests;
