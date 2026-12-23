use super::*;
use crate::controller::google_grants::GrantedScopes;

/// Re-authentication form for an **Account** whose secret can be replaced.
/// Identity text is fixed; the commit replaces only the keyring secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsAccountReauthenticationForm {
    pub identity: String,
    pub kind: SettingsAccountReauthenticationKind,
    /// Name of the secret the shell asks for; `None` when no field is pasted.
    pub secret_label: Option<String>,
}

/// How the shell signs an **Account** in again. `Debug` prints the client secret redacted.
#[derive(Clone, PartialEq, Eq)]
pub enum SettingsAccountReauthenticationKind {
    /// The shell asks for a new keyring secret (CalDAV, IMAP, SIP, …).
    Secret,
    /// The shell runs the Google browser sign-in with the OAuth client stored in the grant.
    GoogleBrowserSignIn {
        client_id: String,
        client_secret: Option<String>,
    },
}

impl std::fmt::Debug for SettingsAccountReauthenticationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Secret => f.write_str("Secret"),
            Self::GoogleBrowserSignIn {
                client_id,
                client_secret,
            } => f
                .debug_struct("GoogleBrowserSignIn")
                .field("client_id", client_id)
                .field(
                    "client_secret",
                    &client_secret.as_ref().map(|_| "<redacted>"),
                )
                .finish(),
        }
    }
}

impl HubController {
    /// Fixed-identity form when this **Account** can replace a keyring secret or OAuth grant.
    pub fn settings_account_reauthentication_form(
        &self,
        account_id: &AccountId,
    ) -> Option<SettingsAccountReauthenticationForm> {
        if !self.account_offers_reauthentication(account_id) {
            return None;
        }
        let identity = self.shown_account_identity(account_id)?;
        let kind = match self.stored_google_grant(account_id) {
            Some(grant) => SettingsAccountReauthenticationKind::GoogleBrowserSignIn {
                client_id: grant.client_id,
                client_secret: grant.client_secret,
            },
            None => SettingsAccountReauthenticationKind::Secret,
        };
        let secret_label = (kind == SettingsAccountReauthenticationKind::Secret)
            .then(|| self.reauthentication_secret_label(account_id))
            .flatten()
            .map(str::to_string);
        Some(SettingsAccountReauthenticationForm {
            identity,
            kind,
            secret_label,
        })
    }

    /// The secret under the same **Provider** name the connect form uses.
    fn reauthentication_secret_label(&self, account_id: &AccountId) -> Option<&'static str> {
        let summary = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)?;
        match self.studio_provider_for_summary(&summary) {
            StudioProvider::AppleIcloud => Some(self.settings_apple_secret_label()),
            StudioProvider::Nextcloud | StudioProvider::Talk => {
                Some(self.settings_app_password_label())
            }
            StudioProvider::CustomCaldav | StudioProvider::Imap | StudioProvider::CardDav => {
                Some(self.settings_password_label())
            }
            StudioProvider::Sip => Some(self.settings_sip_secret_label()),
            StudioProvider::Matrix => Some(self.settings_matrix_token_label()),
            StudioProvider::Slack => Some(self.settings_slack_reauthentication_label()),
            StudioProvider::Google
            | StudioProvider::TeamsOrg
            | StudioProvider::TeamsPersonal
            | StudioProvider::Ics
            | StudioProvider::Plugin => None,
        }
    }

    /// One catalog sentence for a failed «Erneut anmelden». The raw text goes to the log.
    pub(crate) fn settings_reauthentication_failure(&self, raw: &str) -> String {
        if let Some(sentence) = self.settings_known_failure(raw) {
            return sentence;
        }
        crate::controller::chats::write_error_log_line(format!("xbabel-reauth-error {raw}"));
        self.settings_reauthentication_failed().to_string()
    }

    /// Replace the keyring secret or OAuth grant for an existing **Account** id.
    pub fn commit_settings_account_reauthentication(
        &mut self,
        account_id: &AccountId,
        secret: &str,
    ) -> Result<(), StoreError> {
        let secret = secret.trim();
        if secret.is_empty() {
            return Err(StoreError::new(
                self.settings_reauthentication_secret_missing(),
            ));
        }
        if !self.account_offers_reauthentication(account_id) {
            return Err(StoreError::new(
                self.settings_reauthentication_unavailable(),
            ));
        }
        if self
            .config
            .accounts
            .iter()
            .any(|account| &account.id == account_id && account.provider == ProviderKind::Slack)
        {
            return self.begin_slack_reauthentication(account_id, secret);
        }
        for key in self.credential_secret_keys(account_id) {
            let Some(existing) = self
                .secrets
                .get_secret(&key)?
                .filter(|value| !value.is_empty())
            else {
                continue;
            };
            if let Some(grant) = replaced_oauth_grant(&existing, secret) {
                self.secrets.set_secret(&key, &grant)?;
            } else {
                self.secrets.set_secret(&key, secret)?;
            }
        }
        Ok(())
    }

    /// Store the refresh token of a Google browser sign-in, the permissions Google reported,
    /// and the time Google granted it in this **Account**'s grant. The shell passes that
    /// time; the controller reads no clock. The client of the grant, the **Account**, and
    /// its sources stay. The expired Google **Session** of this **Account** and its
    /// refused-grant sync errors clear at once.
    pub fn commit_settings_account_google_reauthentication(
        &mut self,
        account_id: &AccountId,
        refresh_token: &str,
        granted_scopes: &[String],
        granted_at_epoch_secs: i64,
    ) -> Result<(), StoreError> {
        let refresh_token = refresh_token.trim();
        if refresh_token.is_empty() {
            return Err(StoreError::new(self.settings_google_no_refresh()));
        }
        let grant = self
            .stored_google_grant(account_id)
            .ok_or_else(|| StoreError::new(self.settings_reauthentication_unavailable()))?;
        self.record_google_grant(
            account_id,
            grant,
            refresh_token.to_string(),
            GrantedScopes::Reported(granted_scopes),
            granted_at_epoch_secs,
        )?;
        self.clear_google_session_refusals(account_id);
        Ok(())
    }

    pub(super) fn account_offers_reauthentication(&self, account_id: &AccountId) -> bool {
        let Some(summary) = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
        else {
            return false;
        };
        let provider = self.studio_provider_for_summary(&summary);
        if matches!(
            provider,
            StudioProvider::TeamsOrg
                | StudioProvider::TeamsPersonal
                | StudioProvider::Ics
                | StudioProvider::Plugin
        ) {
            return false;
        }
        self.credential_secret_keys(account_id)
            .iter()
            .any(|key| self.secret_is_present(key))
    }

    /// The one keyring credential this **Account** can replace.
    /// A Google grant is that one secret; client id and client secret stay inside it.
    fn credential_secret_keys(&self, account_id: &AccountId) -> Vec<String> {
        let Some(summary) = self
            .collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
        else {
            return Vec::new();
        };
        match self.studio_provider_for_summary(&summary) {
            StudioProvider::Google => vec![google_secret_key(account_id)],
            StudioProvider::AppleIcloud
            | StudioProvider::Nextcloud
            | StudioProvider::CustomCaldav => {
                vec![caldav_secret_key(account_id)]
            }
            StudioProvider::Sip => self
                .config
                .sip_endpoints
                .iter()
                .filter(|endpoint| &endpoint.account_id == account_id)
                .map(|endpoint| sip_secret_key(account_id, &endpoint.id))
                .collect(),
            StudioProvider::Imap => self
                .config
                .mail_sources
                .iter()
                .filter(|source| &source.account_id == account_id)
                .map(|source| imap_secret_key(account_id, &source.id))
                .collect(),
            StudioProvider::CardDav => self
                .config
                .address_book_sources
                .iter()
                .filter(|source| &source.account_id == account_id)
                .map(|source| carddav_secret_key(account_id, &source.id))
                .collect(),
            StudioProvider::Matrix => self
                .config
                .matrix_accounts
                .iter()
                .filter(|account| &account.account_id == account_id)
                .map(|account| matrix_secret_key(account_id, &account.id))
                .collect(),
            StudioProvider::Slack => self
                .config
                .slack_accounts
                .iter()
                .filter(|account| &account.account_id == account_id)
                .map(|account| slack_secret_key(account_id, &account.id))
                .collect(),
            StudioProvider::Talk => self
                .config
                .talk_accounts
                .iter()
                .filter(|account| &account.account_id == account_id)
                .map(|account| talk_secret_key(account_id, &account.id))
                .collect(),
            StudioProvider::TeamsOrg
            | StudioProvider::TeamsPersonal
            | StudioProvider::Ics
            | StudioProvider::Plugin => Vec::new(),
        }
    }

    /// The stored grant of a Google **Account**; `None` for every other **Provider**.
    pub(in crate::controller) fn stored_google_grant(
        &self,
        account_id: &AccountId,
    ) -> Option<GoogleOAuthSecret> {
        if !self.is_google_account(account_id) {
            return None;
        }
        let stored = self
            .secrets
            .get_secret(&google_secret_key(account_id))
            .ok()
            .flatten()?;
        serde_json::from_str::<GoogleOAuthSecret>(&stored)
            .ok()
            .filter(|grant| !grant.client_id.is_empty())
    }

    /// Whether this **Account** signs in to Google; reads no keyring.
    pub(in crate::controller) fn is_google_account(&self, account_id: &AccountId) -> bool {
        self.collect_settings_account_summaries()
            .into_iter()
            .find(|summary| &summary.account_id == account_id)
            .is_some_and(|summary| {
                self.studio_provider_for_summary(&summary) == StudioProvider::Google
            })
    }

    fn secret_is_present(&self, key: &str) -> bool {
        self.secrets.is_present(key)
    }
}

fn replaced_oauth_grant(existing: &str, refresh_token: &str) -> Option<String> {
    let mut grant: GoogleOAuthSecret = serde_json::from_str(existing).ok()?;
    if grant.client_id.is_empty() {
        return None;
    }
    grant.refresh_token = refresh_token.to_string();
    serde_json::to_string(&grant).ok()
}
