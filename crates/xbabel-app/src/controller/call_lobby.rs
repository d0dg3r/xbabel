//! The meeting lobby of the live **Call**: who waits, and letting them in
//! (call-end-and-signaling 06).

use super::*;
use xbabel_core::Participant;

/// One **Participant** waiting in the lobby, as the cockpit draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLobbyRow {
    pub participant_id: String,
    pub display_name: String,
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
                    waiting_label,
                    admit_label,
                })
                .collect(),
            admit_all_label,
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
