//! The meeting lobby of the live **Call**: who waits, and letting them in
//! (call-end-and-signaling 06).

use super::*;
use xbabel_core::Participant;

/// One **Participant** waiting in the lobby, as the cockpit draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLobbyRow {
    pub participant_id: String,
    pub display_name: String,
    /// «Extern», «Gast» or «Nicht verifiziert», drawn apart from the name.
    pub origin_mark: Option<&'static str>,
    /// «Wartet» / «Waiting».
    pub waiting_label: &'static str,
    /// «Zulassen» / «Admit».
    pub admit_label: &'static str,
}

/// The lobby of the live **Call** while one or more **Participant**s wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLobbyViewModel {
    pub rows: Vec<CallLobbyRow>,
    /// «Alle zulassen» / «Admit all».
    pub admit_all_label: &'static str,
    /// Admit failure line, shown once on the bar.
    pub failure: Option<&'static str>,
}

/// This **Account** waiting in the meeting **Lobby**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLobbyWaitViewModel {
    pub account_id: AccountId,
    /// «Warten auf einen Moderator» / «Waiting for a moderator».
    pub title: &'static str,
    /// «Auflegen» / «Hang up».
    pub hangup_label: &'static str,
}

impl HubController {
    /// Keep who waits in the lobby of `account_id`'s **Call**; an empty list clears it.
    pub(crate) fn note_call_lobby(&mut self, account_id: AccountId, waiting: Vec<Participant>) {
        self.call_lobby = (!waiting.is_empty()).then_some((account_id, waiting));
    }

    /// Forget the lobby of a **Call** that ended.
    pub(crate) fn forget_call_lobby(&mut self, account_id: &AccountId) {
        self.call_lobby
            .take_if(|(waiting_in, _)| waiting_in == account_id);
        self.call_lobby_wait
            .take_if(|waiting_in| waiting_in == account_id);
        self.call_lobby_failure = None;
    }

    /// Keep an admit failure for the **Lobby** bar; other notices stay silent.
    pub(crate) fn note_call_lobby_notice(&mut self, notice: &str) {
        let key = notice.split('\u{1f}').next().unwrap_or(notice);
        self.call_lobby_failure = match key {
            "calls.notice.admit_failed" => Some(self.call_lobby_admit_failed_line()),
            "calls.notice.admit_all_failed" => Some(self.call_lobby_admit_all_failed_line()),
            _ => self.call_lobby_failure,
        };
    }

    /// Keep whether this **Account** waits in the **Lobby** of `account_id`'s **Call**.
    pub(crate) fn note_call_lobby_wait(&mut self, account_id: AccountId, waiting: bool) {
        self.call_lobby_wait = waiting.then_some(account_id);
    }

    /// The wait surface of the live **Call**, if this **Account** is in the **Lobby**.
    pub fn call_lobby_wait_view(&self) -> Option<CallLobbyWaitViewModel> {
        let account_id = self.call_lobby_wait.as_ref()?;
        if self.active_call_account() != Some(account_id) {
            return None;
        }
        Some(CallLobbyWaitViewModel {
            account_id: account_id.clone(),
            title: self.call_lobby_wait_title(),
            hangup_label: self.calls_hangup_label(),
        })
    }

    /// The waiting **Participant**s of the live **Call**, if any wait.
    pub fn call_lobby_view(&self) -> Option<CallLobbyViewModel> {
        let (account_id, waiting) = self.call_lobby.as_ref()?;
        if self.active_call_account() != Some(account_id) {
            return None;
        }
        let english = self.interface_language == InterfaceLanguage::English;
        let (waiting_label, admit_label, admit_all_label) = if english {
            ("Waiting", "Admit", "Admit all")
        } else {
            ("Wartet", "Zulassen", "Alle zulassen")
        };
        Some(CallLobbyViewModel {
            rows: waiting
                .iter()
                .map(|participant| CallLobbyRow {
                    participant_id: participant.id.clone(),
                    display_name: participant.display_name.clone(),
                    origin_mark: self.participant_origin_mark(&participant.id),
                    waiting_label,
                    admit_label,
                })
                .collect(),
            admit_all_label,
            failure: self.call_lobby_failure,
        })
    }

    /// Let one waiting **Participant** into the live **Call**.
    pub fn admit_call_participant(&mut self, participant_id: &str) -> Result<(), ProviderError> {
        self.send_lobby_command(xbabel_core::CallCommand::Admit {
            participant_id: participant_id.to_owned(),
        })
    }

    /// Let everyone in the lobby into the live **Call**.
    pub fn admit_all_call_participants(&mut self) -> Result<(), ProviderError> {
        self.send_lobby_command(xbabel_core::CallCommand::AdmitAll)
    }

    fn send_lobby_command(
        &mut self,
        command: xbabel_core::CallCommand,
    ) -> Result<(), ProviderError> {
        let Some(account_id) = self.active_call_account().cloned() else {
            return Err(ProviderError::new(self.settings_call_provider_missing()));
        };
        self.call_lobby_failure = None;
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
}

#[cfg(test)]
#[path = "call_lobby_tests.rs"]
mod tests;
