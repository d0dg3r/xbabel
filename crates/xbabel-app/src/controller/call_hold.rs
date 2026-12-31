//! **Hold** on a connected Teams Org 1:1 **Call**.

use super::*;

/// What the cockpit says about **Hold** on the live 1:1 **Call**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHoldViewModel {
    pub status: Option<&'static str>,
    pub button_label: &'static str,
    /// This side holds the **Call**.
    pub held_here: bool,
    pub failure: Option<&'static str>,
}

impl HubController {
    /// Keep the engine **Hold** state of `account_id`'s **Call**.
    pub(crate) fn note_call_hold(
        &mut self,
        account_id: AccountId,
        state: xbabel_core::CallHoldState,
    ) {
        self.call_hold = Some((account_id, state));
    }

    /// Forget **Hold** of a **Call** that ended.
    pub(crate) fn forget_call_hold(&mut self, account_id: &AccountId) {
        self.call_hold.take_if(|(held_in, _)| held_in == account_id);
        self.call_hold_failure = None;
    }

    /// The **Hold** surface of the live **Call**, if this is a Teams Org 1:1.
    pub fn call_hold_view(&self) -> Option<CallHoldViewModel> {
        if !self.offers_org_hold() {
            return None;
        }
        let state = self.call_hold.as_ref().map(|(_, state)| *state);
        let local = matches!(state, Some(xbabel_core::CallHoldState::Local));
        let status = match state {
            Some(xbabel_core::CallHoldState::Local) => Some(self.call_hold_local_status()),
            Some(xbabel_core::CallHoldState::Remote) => Some(self.call_hold_remote_status()),
            _ => None,
        };
        let button_label = if local {
            self.call_hold_resume_label()
        } else {
            self.call_hold_hold_label()
        };
        Some(CallHoldViewModel {
            held_here: local,
            status,
            button_label,
            failure: self.call_hold_failure,
        })
    }

    /// Keep a hold or resume failure for the cockpit; other notices stay silent.
    pub(crate) fn note_call_hold_notice(&mut self, notice: &str) {
        let key = notice.split('\u{1f}').next().unwrap_or(notice);
        self.call_hold_failure = match key {
            "calls.notice.hold_failed" | "calls.notice.hold_change_failed" => {
                Some(self.call_hold_failed_line())
            }
            "calls.notice.resume_failed" => Some(self.call_resume_failed_line()),
            _ => self.call_hold_failure,
        };
    }

    /// Whether the live **Call** is a connected Teams Org 1:1 that can go on **Hold**.
    fn offers_org_hold(&self) -> bool {
        let Some(account_id) = self.active_call_account() else {
            return false;
        };
        let teams_org =
            self.config.accounts.iter().any(|account| {
                &account.id == account_id && account.provider == ProviderKind::TeamsOrg
            });
        if !teams_org {
            return false;
        }
        let connected = self
            .call_banner()
            .is_some_and(|banner| banner.state == CallState::Connected);
        if !connected {
            return false;
        }
        self.call
            .active_call_conversation_id
            .as_deref()
            .and_then(|id| self.conversation_for(id))
            .is_some_and(|chat| chat.kind == ConversationKind::Direct)
    }

    /// Put the live Teams Org 1:1 **Call** on **Hold** (`true`) or resume it (`false`).
    pub fn hold_call(&mut self, on: bool) -> Result<(), ProviderError> {
        if !self.offers_org_hold() {
            return Ok(());
        }
        self.call_hold_failure = None;
        let Some(account_id) = self.active_call_account().cloned() else {
            return Err(ProviderError::new(self.settings_call_provider_missing()));
        };
        let events = {
            let provider = self.call_provider_mut(&account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::Hold(on))?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "call_hold_tests.rs"]
mod tests;
