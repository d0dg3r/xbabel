//! The grant of each Google **Account**, kept in memory. The shell reads the grants from the
//! keyring in the background; every **Hub** write of a grant updates the memory too. Settings
//! and the connect step answer from it without a keyring read.

use super::*;

/// The grants the **Hub** knows, per Google **Account**.
#[derive(Default)]
pub(super) struct GoogleGrants {
    grants: HashMap<AccountId, GoogleOAuthSecret>,
    /// A background read started since the start or the last reset.
    read_begun: bool,
    /// Counts resets; a read that began before the last one lands nowhere.
    generation: u64,
}

/// How a new Google refresh token changes the grant's permission record.
pub(super) enum GrantedScopes<'a> {
    /// «Erneut anmelden»: the record becomes what Google reported. Google reporting nothing
    /// keeps the record as it was.
    Reported(&'a [String]),
    /// A consent for one more permission: Google keeps what it granted before
    /// (`include_granted_scopes`), so the record keeps it too and adds what Google reported.
    Added(&'a [String]),
}

/// A background read of the grants of these Google **Account**s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleGrantRead {
    generation: u64,
    pub account_ids: Vec<AccountId>,
}

/// Runs off the UI side, with the shell's own keyring: the stored grant of each **Account**
/// of `read`. A missing or unreadable grant is left out.
pub fn read_google_grants(
    secrets: &dyn SecretStore,
    read: &GoogleGrantRead,
) -> Vec<(AccountId, GoogleOAuthSecret)> {
    read.account_ids
        .iter()
        .filter_map(|account_id| {
            let stored = secrets
                .get_secret(&google_secret_key(account_id))
                .ok()
                .flatten()?;
            serde_json::from_str::<GoogleOAuthSecret>(&stored)
                .ok()
                .filter(|grant| !grant.client_id.is_empty())
                .map(|grant| (account_id.clone(), grant))
        })
        .collect()
}

impl HubController {
    /// Once after the start, and again after a reset: the Google **Account**s whose grant
    /// the shell reads in the background. `None` while nothing is to read.
    pub fn begin_google_grant_read(&mut self) -> Option<GoogleGrantRead> {
        if self.google_grants.read_begun {
            return None;
        }
        self.google_grants.read_begun = true;
        let mut account_ids: Vec<AccountId> = Vec::new();
        let candidates = self
            .config
            .accounts
            .iter()
            .map(|account| &account.id)
            .chain(
                self.config
                    .calendar_sources
                    .iter()
                    .map(|source| &source.account_id),
            );
        for account_id in candidates {
            if !account_ids.contains(account_id)
                && !self.google_grants.grants.contains_key(account_id)
            {
                account_ids.push(account_id.clone());
            }
        }
        account_ids.retain(|account_id| self.is_google_account(account_id));
        (!account_ids.is_empty()).then_some(GoogleGrantRead {
            generation: self.google_grants.generation,
            account_ids,
        })
    }

    /// The keyring was replaced (a **HubBackup** import): the known grants are forgotten and
    /// the next tick reads them again.
    pub(super) fn forget_google_grants(&mut self) {
        self.google_grants.grants.clear();
        self.google_grants.read_begun = false;
        self.google_grants.generation += 1;
    }

    /// The background read landed. A grant the **Hub** wrote since stays; a read that
    /// began before the last reset is dropped.
    pub fn apply_google_grant_read(
        &mut self,
        read: GoogleGrantRead,
        grants: Vec<(AccountId, GoogleOAuthSecret)>,
    ) {
        if read.generation != self.google_grants.generation {
            return;
        }
        for (account_id, grant) in grants {
            self.google_grants.grants.entry(account_id).or_insert(grant);
        }
    }

    /// The grant of this Google **Account** as the **Hub** knows it; no keyring read.
    pub(super) fn known_google_grant(&self, account_id: &AccountId) -> Option<GoogleOAuthSecret> {
        self.google_grants.grants.get(account_id).cloned()
    }

    /// Stores a new refresh token Google granted into `grant`: its permission record by
    /// `scopes`, and the time Google granted it. Writes the keyring and keeps the memory.
    pub(super) fn record_google_grant(
        &mut self,
        account_id: &AccountId,
        mut grant: GoogleOAuthSecret,
        refresh_token: String,
        scopes: GrantedScopes<'_>,
        granted_at_epoch_secs: i64,
    ) -> Result<(), StoreError> {
        match scopes {
            GrantedScopes::Reported(reported) if !reported.is_empty() => {
                grant.scopes = reported.to_vec();
            }
            GrantedScopes::Reported(_) => {}
            GrantedScopes::Added(added) => {
                let mut record = grant.granted_scopes();
                for scope in added {
                    if !record.contains(scope) {
                        record.push(scope.clone());
                    }
                }
                grant.scopes = record;
            }
        }
        grant.refresh_token = refresh_token;
        grant.granted_at_epoch_secs = Some(granted_at_epoch_secs);
        self.store_google_grant(account_id, grant)
    }

    /// Writes this Google **Account**'s grant to the keyring and keeps it in memory.
    pub(super) fn store_google_grant(
        &mut self,
        account_id: &AccountId,
        grant: GoogleOAuthSecret,
    ) -> Result<(), StoreError> {
        let serialized = serde_json::to_string(&grant).map_err(|err| {
            StoreError::new(self.settings_google_secret_serialize_failed(&err.to_string()))
        })?;
        self.secrets
            .set_secret(&google_secret_key(account_id), &serialized)?;
        self.google_grants.grants.insert(account_id.clone(), grant);
        Ok(())
    }
}

#[cfg(test)]
#[path = "google_grants_tests.rs"]
mod tests;
