//! Slack **Account** paste in **Settings**: identity from `auth.test`, token in `SecretStore`.

use super::*;
use std::sync::{Arc, Mutex};
use xbabel_slack::SlackAuthIdentity;
use xbabel_slack::SlackHttpChatProvider;
use xbabel_slack::SlackOauthPkce;
use xbabel_slack::slack_secret_key;

/// Slack paste whose `auth.test` runs off the caller.
pub(crate) struct SlackUserTokenPaste {
    name: String,
    token: String,
    context: ContextKind,
    result: Arc<Mutex<Option<Result<SlackAuthIdentity, String>>>>,
}

/// Slack reauth whose `auth.test` runs off the caller.
pub(crate) struct SlackReauthentication {
    account_id: AccountId,
    token: String,
    result: Arc<Mutex<Option<Result<SlackAuthIdentity, String>>>>,
}

/// Boot probe of a stored Slack secret. `auth.test` runs off the caller.
pub(crate) struct SlackBootProbe {
    account_id: AccountId,
    token: String,
    context: ContextKind,
    result: Arc<Mutex<Option<SessionHealth>>>,
}

impl HubController {
    /// URL `oauth` starts Slack loopback PKCE; any other Settings URL uses token paste.
    pub fn slack_settings_url_starts_oauth(&self, url: &str) -> bool {
        url.trim().eq_ignore_ascii_case("oauth")
    }

    /// Slack client id and secret already available to start browser sign-in.
    pub fn set_slack_oauth_client_credentials(
        &mut self,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) {
        self.slack_oauth_client_id = client_id.into();
        self.slack_oauth_client_secret = client_secret.into();
    }

    /// Browser Slack sign-in is offered only when both client id and secret are present.
    pub fn slack_browser_sign_in_offered(&self) -> bool {
        !self.slack_oauth_client_id.trim().is_empty()
            && !self.slack_oauth_client_secret.trim().is_empty()
    }

    /// The Slack connect form offers browser sign-in only with client credentials already held.
    pub fn settings_onboarding_slack_browser_sign_in_offered(&self) -> bool {
        self.settings_onboarding_form().kind == OnboardingProviderKind::Slack
            && self.slack_browser_sign_in_offered()
    }

    /// Slack OAuth v2 PKCE session for Desktop loopback (ADR-0011).
    pub fn begin_slack_oauth_pkce(
        &self,
        client_id: impl Into<String>,
        redirect_uri: impl Into<String>,
    ) -> SlackOauthPkce {
        SlackOauthPkce::generate(client_id, redirect_uri)
    }

    /// Start Slack browser sign-in only when client id and secret are already available.
    pub fn begin_slack_browser_sign_in(
        &self,
        redirect_uri: impl Into<String>,
    ) -> Result<SlackOauthPkce, StoreError> {
        if !self.slack_browser_sign_in_offered() {
            return Err(StoreError::new(self.settings_slack_need_client()));
        }
        Ok(self.begin_slack_oauth_pkce(self.slack_oauth_client_id.clone(), redirect_uri))
    }

    /// Slack OAuth client id already held by the **Hub**.
    pub fn slack_oauth_client_id(&self) -> &str {
        &self.slack_oauth_client_id
    }

    /// Slack OAuth client secret already held by the **Hub**. Never log this value.
    pub fn slack_oauth_client_secret(&self) -> &str {
        &self.slack_oauth_client_secret
    }

    /// Points Slack Web API calls at mock HTTP in tests. Production keeps the Slack host.
    #[cfg(test)]
    pub fn set_slack_api_base(&mut self, api_base: &str) {
        self.slack_api_base = api_base.trim().trim_end_matches('/').to_string();
    }

    pub fn slack_user_token_refused(&self, token: &str) -> bool {
        let token = token.trim();
        token.starts_with("xapp-") || token.starts_with("xoxb-") || token.starts_with("xoxe.")
    }

    /// Start paste of a classic Slack user token. `auth.test` runs off the caller.
    pub fn begin_slack_user_token_paste(
        &mut self,
        name: &str,
        token: &str,
        context: ContextKind,
    ) -> Result<(), StoreError> {
        let token = token.trim();
        if token.is_empty() {
            return Err(StoreError::new(self.settings_slack_credentials_required()));
        }
        if self.slack_user_token_refused(token) {
            return Err(StoreError::new(self.settings_slack_token_type_refused()));
        }
        let probe = SlackHttpChatProvider::with_context(
            AccountId("slack-probe".into()),
            token.to_string(),
            self.slack_api_base.clone(),
            context,
        );
        let result = Arc::new(Mutex::new(None));
        let slot = Arc::clone(&result);
        std::thread::spawn(move || {
            let probed = probe.auth_identity().map_err(|err| err.message);
            if let Ok(mut stored) = slot.lock() {
                *stored = Some(probed);
            }
        });
        self.slack_user_token_paste = Some(SlackUserTokenPaste {
            name: name.to_string(),
            token: token.to_string(),
            context,
            result,
        });
        Ok(())
    }

    /// Apply a finished paste: identity from `auth.test`, then add the Slack **Account**.
    pub fn take_slack_user_token_paste(&mut self) -> Option<Result<String, StoreError>> {
        let pending = self.slack_user_token_paste.as_ref()?;
        let probed = pending.result.lock().ok()?.clone()?;
        let pending = self.slack_user_token_paste.take()?;
        Some(match probed {
            Ok(identity) => {
                let added = self.add_slack_account(
                    &pending.name,
                    &identity.team_id,
                    &identity.team_name,
                    &identity.user_id,
                    &pending.token,
                    pending.context,
                );
                if added.is_ok() {
                    self.refresh_live_inbox_at(self.last_stream_local_hour.unwrap_or(12));
                }
                added
            }
            Err(message) => Err(StoreError::new(message)),
        })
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
            if self.slack_user_token_refused(&token) {
                self.attach_chat_provider(Box::new(SlackReconnectChatProvider {
                    account_id: account.account_id.clone(),
                }));
                self.observed_health
                    .insert(account.account_id.clone(), SessionHealth::Offline);
                self.chat_error = Some("Slack Session needs reconnect".into());
            } else {
                self.attach_chat_provider(Box::new(provider));
                self.observed_health
                    .insert(account.account_id.clone(), SessionHealth::Offline);
                let probe = SlackHttpChatProvider::with_context(
                    account.account_id.clone(),
                    token.clone(),
                    self.slack_api_base.clone(),
                    account.context,
                );
                let result = Arc::new(Mutex::new(None));
                let slot = Arc::clone(&result);
                std::thread::spawn(move || {
                    let health = probe.session_health();
                    if let Ok(mut stored) = slot.lock() {
                        *stored = Some(health);
                    }
                });
                self.slack_boot_probes.push(SlackBootProbe {
                    account_id: account.account_id.clone(),
                    token,
                    context: account.context,
                    result,
                });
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

    /// Start Slack reauth. Prefix refusal is immediate; `auth.test` runs off the caller.
    pub(crate) fn begin_slack_reauthentication(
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
        let result = Arc::new(Mutex::new(None));
        let slot = Arc::clone(&result);
        std::thread::spawn(move || {
            let probed = probe.auth_identity().map_err(|err| err.message);
            if let Ok(mut stored) = slot.lock() {
                *stored = Some(probed);
            }
        });
        self.slack_reauthentication = Some(SlackReauthentication {
            account_id: account_id.clone(),
            token: token.to_string(),
            result,
        });
        Ok(())
    }

    /// Apply a finished Slack reauth: secret, ids, live **Provider**, list refresh.
    pub fn take_slack_reauthentication(&mut self) -> Option<Result<(), StoreError>> {
        let pending = self.slack_reauthentication.as_ref()?;
        let probed = pending.result.lock().ok()?.clone()?;
        let pending = self.slack_reauthentication.take()?;
        Some(self.apply_slack_reauthentication(pending, probed))
    }

    fn apply_slack_reauthentication(
        &mut self,
        pending: SlackReauthentication,
        probed: Result<SlackAuthIdentity, String>,
    ) -> Result<(), StoreError> {
        let identity = probed.map_err(StoreError::new)?;
        let Some(account) = self
            .config
            .slack_accounts
            .iter()
            .find(|account| account.account_id == pending.account_id)
            .cloned()
        else {
            return Err(StoreError::new(
                self.settings_reauthentication_unavailable(),
            ));
        };
        self.secrets.set_secret(
            &slack_secret_key(&pending.account_id, &account.id),
            &pending.token,
        )?;
        if let Some(stored) = self
            .config
            .slack_accounts
            .iter_mut()
            .find(|stored| stored.account_id == pending.account_id)
        {
            stored.team_id = identity.team_id;
            stored.team_name = identity.team_name;
            stored.user_id = identity.user_id;
        }
        self.persist_config()?;
        self.attach_chat_provider(Box::new(SlackHttpChatProvider::with_context(
            pending.account_id.clone(),
            pending.token,
            self.slack_api_base.clone(),
            account.context,
        )));
        self.observed_health.remove(&pending.account_id);
        self.call
            .session_use
            .insert(pending.account_id, SessionUse::TeamsClient);
        self.refresh_live_inbox_at(self.last_stream_local_hour.unwrap_or(12));
        Ok(())
    }

    /// Apply finished boot probes: Connected keeps the live **Provider**; otherwise Offline
    /// and the reconnect sentence. The **Account** stays.
    pub fn take_slack_boot_probes(&mut self) -> bool {
        let mut changed = false;
        let mut remaining = Vec::new();
        let pending = std::mem::take(&mut self.slack_boot_probes);
        for probe in pending {
            let health = probe.result.lock().ok().and_then(|stored| *stored);
            let Some(health) = health else {
                remaining.push(probe);
                continue;
            };
            changed = true;
            if health == SessionHealth::Connected {
                self.attach_chat_provider(Box::new(SlackHttpChatProvider::with_context(
                    probe.account_id.clone(),
                    probe.token,
                    self.slack_api_base.clone(),
                    probe.context,
                )));
                self.observed_health.remove(&probe.account_id);
            } else {
                self.attach_chat_provider(Box::new(SlackReconnectChatProvider {
                    account_id: probe.account_id.clone(),
                }));
                self.observed_health
                    .insert(probe.account_id, SessionHealth::Offline);
                self.chat_error = Some("Slack Session needs reconnect".into());
            }
        }
        self.slack_boot_probes = remaining;
        changed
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
