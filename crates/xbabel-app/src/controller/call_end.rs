//! Hanging up and rejecting a **Call**. The **Hub** ends the **Call** here first: a
//! **Provider** that does not reach its service leaves a notice, never a stuck **Call**.

use super::*;

impl HubController {
    pub fn reject_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        let rejected = self
            .call_provider_mut(account_id)
            .and_then(|provider| provider.reject());
        self.finish_unanswered_incoming(account_id);
        self.incoming_offer = None;
        self.call.incoming_on_stage = false;
        if self.session_use(account_id) == SessionUse::InCall {
            self.set_call_banner(Some(CallBanner {
                account_id: account_id.clone(),
                state: CallState::Connected,
            }));
        } else {
            self.set_call_banner(None);
        }
        if let Err(err) = &rejected {
            self.meeting_notice = Some(self.reject_failed_notice(err));
        }
        rejected
    }

    pub fn hangup_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        let hung_up = self
            .call_provider_mut(account_id)
            .and_then(|provider| provider.hangup());
        self.forget_call_lobby(account_id);
        self.forget_call_hold(account_id);
        self.forget_call_volume(account_id);
        self.forget_call_timer(account_id);
        self.forget_call_notice(account_id);
        self.forget_presented_content(account_id);
        self.forget_recording_consent(account_id);
        self.forget_recording_running(account_id);
        self.end_call(account_id);
        self.publish_call_report_after_hangup(account_id);
        if let Err(err) = &hung_up {
            self.meeting_notice = Some(self.hangup_failed_notice(err));
        }
        hung_up
    }
}

#[cfg(test)]
#[path = "call_end_tests.rs"]
mod call_end_tests;
