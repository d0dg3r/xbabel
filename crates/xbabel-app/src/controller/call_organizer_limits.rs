//! The microphone or camera the organizer of the live meeting turned off for this **Account**.

use super::call_notice::CallNotice;
use super::*;
use xbabel_core::TurnedOffForMe;

impl HubController {
    /// What the organizer turned off in the live **Call** of `account_id`.
    pub(crate) fn turned_off_for_me(&self, account_id: &AccountId) -> TurnedOffForMe {
        self.call_turned_off
            .as_ref()
            .filter(|(told_in, _)| told_in == account_id)
            .map(|(_, off)| *off)
            .unwrap_or_default()
    }

    /// The same for the **Call** that is up.
    pub fn active_call_turned_off(&self) -> TurnedOffForMe {
        self.active_call_account()
            .map(|account_id| self.turned_off_for_me(account_id))
            .unwrap_or_default()
    }

    /// The organizer changed it: what is off now stops here too, and nothing starts by itself.
    pub(crate) fn note_turned_off_for_me(&mut self, account_id: AccountId, now: TurnedOffForMe) {
        let before = self.turned_off_for_me(&account_id);
        self.call_turned_off = Some((account_id.clone(), now));
        if now.microphone && !self.call.call_muted {
            // A mute that fails is already on the error line.
            let _ = self.mute_call(&account_id, true);
        }
        if now.camera
            && self.call.active_call_camera
            && let Err(err) = self.set_call_camera(&account_id, false)
        {
            self.chat_error = Some(err.message);
        }
        let newly_off = TurnedOffForMe {
            microphone: now.microphone && !before.microphone,
            camera: now.camera && !before.camera,
        };
        let allowed = TurnedOffForMe {
            microphone: before.microphone && !now.microphone,
            camera: before.camera && !now.camera,
        };
        if newly_off != TurnedOffForMe::default() {
            self.call_notice = Some((account_id, CallNotice::TurnedOff(newly_off)));
        } else if allowed != TurnedOffForMe::default() {
            self.call_notice = Some((account_id, CallNotice::AllowedAgain(allowed)));
        }
    }

    /// Whether the organizer turned the microphone off. Then the notice says so again.
    pub(crate) fn microphone_is_turned_off(&mut self, account_id: &AccountId) -> bool {
        let microphone = self.turned_off_for_me(account_id).microphone;
        let what = TurnedOffForMe {
            microphone,
            ..TurnedOffForMe::default()
        };
        self.say_what_is_turned_off(account_id, what)
    }

    /// Whether the organizer turned the camera off. Then the notice says so again.
    pub(crate) fn camera_is_turned_off(&mut self, account_id: &AccountId) -> bool {
        let camera = self.turned_off_for_me(account_id).camera;
        let what = TurnedOffForMe {
            camera,
            ..TurnedOffForMe::default()
        };
        self.say_what_is_turned_off(account_id, what)
    }

    fn say_what_is_turned_off(&mut self, account_id: &AccountId, what: TurnedOffForMe) -> bool {
        let off = what != TurnedOffForMe::default();
        if off {
            self.call_notice = Some((account_id.clone(), CallNotice::TurnedOff(what)));
        }
        off
    }

    /// Forget the limits of a **Call** that ended.
    pub(crate) fn forget_turned_off_for_me(&mut self, account_id: &AccountId) {
        self.call_turned_off
            .take_if(|(told_in, _)| told_in == account_id);
    }
}

#[cfg(test)]
#[path = "call_organizer_limits_tests.rs"]
mod tests;
