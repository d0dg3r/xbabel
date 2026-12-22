//! Slack **Account** paste in **Settings**: identity from `auth.test`, token in `SecretStore`.

use super::*;
use xbabel_slack::SlackHttpChatProvider;
use xbabel_slack::SlackOauthPkce;
use xbabel_slack::slack_secret_key;

impl HubController {
    /// URL `oauth` starts Slack loopback PKCE; any other Settings URL uses token paste.
    pub fn slack_settings_url_starts_oauth(&self, url: &str) -> bool {
        url.trim().eq_ignore_ascii_case("oauth")
    }

    /// Slack OAuth v2 PKCE session for Desktop loopback (ADR-0011).
    pub fn begin_slack_oauth_pkce(
        &self,
        client_id: impl Into<String>,
        redirect_uri: impl Into<String>,
    ) -> SlackOauthPkce {
        SlackOauthPkce::generate(client_id, redirect_uri)
    }

    /// Points Slack Web API calls at mock HTTP in tests. Production keeps the Slack host.
    #[cfg(test)]
    pub fn set_slack_api_base(&mut self, api_base: &str) {
        self.slack_api_base = api_base.trim().trim_end_matches('/').to_string();
    }

    pub fn slack_api_base(&self) -> &str {
        &self.slack_api_base
    }

    pub fn slack_user_token_refused(&self, token: &str) -> bool {
        let token = token.trim();
        token.starts_with("xapp-") || token.starts_with("xoxb-") || token.starts_with("xoxe.")
    }

    /// Paste a classic Slack user token. Team id, team name, and user id come from `auth.test`.
    #[cfg(test)]
    pub fn paste_slack_user_token(
        &mut self,
        name: &str,
        token: &str,
        context: ContextKind,
    ) -> Result<String, StoreError> {
        let token = token.trim();
        if token.is_empty() {
            return Err(StoreError::new(self.settings_slack_credentials_required()));
        }
        if token.starts_with("xapp-") || token.starts_with("xoxb-") || token.starts_with("xoxe.") {
            return Err(StoreError::new(self.settings_slack_credentials_required()));
        }
        let probe = SlackHttpChatProvider::with_context(
            AccountId("slack-probe".into()),
            token.to_string(),
            self.slack_api_base.clone(),
            context,
        );
        let identity = probe
            .auth_identity()
            .map_err(|err| StoreError::new(err.message))?;
        self.add_slack_account(
            name,
            &identity.team_id,
            &identity.team_name,
            &identity.user_id,
            token,
            context,
        )
    }

    /// Re-attaches enabled Slack **Account**s from config + keyring after Hub boot.
    pub(crate) fn restore_persisted_slack_accounts(&mut self) -> Result<(), StoreError> {
        for account in self.config.slack_accounts.clone() {
            if !account.enabled {
                continue;
            }
            let Some(token) = self
                .secrets
                .get_secret(&slack_secret_key(&account.account_id, &account.id))
                .map_err(|err| StoreError::new(err.message))?
            else {
                continue;
            };
            let provider = SlackHttpChatProvider::with_context(
                account.account_id.clone(),
                token.clone(),
                self.slack_api_base.clone(),
                account.context,
            );
            let refused = self.slack_user_token_refused(&token);
            let health = if refused {
                SessionHealth::Offline
            } else {
                provider.session_health()
            };
            if health != SessionHealth::Connected {
                // Keep list refresh from replacing the reconnect sentence with a token-type
                // or list error: an Offline restore is not a live Slack Session.
                self.attach_chat_provider(Box::new(SlackReconnectChatProvider {
                    account_id: account.account_id.clone(),
                }));
                self.observed_health
                    .insert(account.account_id.clone(), SessionHealth::Offline);
                self.chat_error = Some("Slack Session needs reconnect".into());
            } else {
                self.attach_chat_provider(Box::new(provider));
            }
            self.call
                .session_use
                .insert(account.account_id.clone(), SessionUse::TeamsClient);
        }
        Ok(())
    }

    /// Refuse a second Slack **Account** for the same team id and user id.
    pub(crate) fn refuse_duplicate_slack_account(
        &self,
        team_id: &str,
        user_id: &str,
    ) -> Result<(), StoreError> {
        if self
            .config
            .slack_accounts
            .iter()
            .any(|account| account.team_id == team_id && account.user_id == user_id)
        {
            return Err(StoreError::new("Slack Account already connected; reauth"));
        }
        Ok(())
    }

    /// Classic user token reauth: prove with `auth.test`, replace keyring secret, rewrite ids,
    /// attach a fresh live Slack **Provider**, and start background list refresh.
    pub(crate) fn reauthenticate_slack_account(
        &mut self,
        account_id: &AccountId,
        token: &str,
    ) -> Result<(), StoreError> {
        let Some(account) = self
            .config
            .slack_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
            .cloned()
        else {
            return Err(StoreError::new(
                self.settings_reauthentication_unavailable(),
            ));
        };
        if self.slack_user_token_refused(token) {
            return Err(StoreError::new("Slack Session needs a classic user token"));
        }
        let probe = SlackHttpChatProvider::with_context(
            AccountId("slack-probe".into()),
            token.to_string(),
            self.slack_api_base.clone(),
            account.context,
        );
        let identity = probe
            .auth_identity()
            .map_err(|err| StoreError::new(err.message))?;
        self.secrets
            .set_secret(&slack_secret_key(account_id, &account.id), token)?;
        if let Some(stored) = self
            .config
            .slack_accounts
            .iter_mut()
            .find(|stored| stored.account_id == *account_id)
        {
            stored.team_id = identity.team_id;
            stored.team_name = identity.team_name;
            stored.user_id = identity.user_id;
        }
        self.persist_config()?;
        self.attach_chat_provider(Box::new(SlackHttpChatProvider::with_context(
            account_id.clone(),
            token.to_string(),
            self.slack_api_base.clone(),
            account.context,
        )));
        self.observed_health.remove(account_id);
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::TeamsClient);
        self.refresh_live_inbox_at(12);
        Ok(())
    }
}

/// Boot restore of a Slack **Account** whose stored secret is not a usable user **Session**.
struct SlackReconnectChatProvider {
    account_id: AccountId,
}

impl ChatProvider for SlackReconnectChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Offline
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Err(ProviderError::new("Slack Session needs reconnect"))
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Err(ProviderError::new("Slack Session needs reconnect"))
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new("Slack Session needs reconnect"))
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new("Slack Session needs reconnect"))
    }
}
