//! «Pro Account»: transcription allowed or forbidden per **Account**. A forbidden **Account**
//! behaves as off for its **Call**s: the cockpit shows no «Transkript» control.

use super::*;

impl HubController {
    /// Whether `account_id` may transcribe. Every **Account** may until the user forbids it.
    pub fn transcript_account_allowed(&self, account_id: &AccountId) -> bool {
        !self
            .config
            .transcription
            .forbidden_accounts
            .contains(account_id)
    }

    /// «Pro Account»: one row per **Account**, with its name and whether it may transcribe.
    pub fn transcript_account_rows(&self) -> Vec<(AccountId, String, bool)> {
        self.config
            .accounts
            .iter()
            .map(|account| {
                (
                    account.id.clone(),
                    account.display_name.clone(),
                    self.transcript_account_allowed(&account.id),
                )
            })
            .collect()
    }

    /// Stores «Pro Account» for one **Account** at once.
    pub fn set_transcript_account_allowed(
        &mut self,
        account_id: &AccountId,
        allowed: bool,
    ) -> Result<(), StoreError> {
        if self.transcript_account_allowed(account_id) == allowed {
            return Ok(());
        }
        let forbidden = &mut self.config.transcription.forbidden_accounts;
        if allowed {
            forbidden.retain(|id| id != account_id);
        } else {
            forbidden.push(account_id.clone());
            self.drop_call_capture(Some(account_id));
        }
        self.persist_config()
    }
}

#[cfg(test)]
mod tests;
