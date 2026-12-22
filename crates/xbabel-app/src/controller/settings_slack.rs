//! Slack **Account** paste in **Settings**: identity from `auth.test`, token in `SecretStore`.

use super::*;
#[cfg(test)]
use xbabel_slack::SlackHttpChatProvider;
use xbabel_slack::SlackOauthPkce;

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
}
