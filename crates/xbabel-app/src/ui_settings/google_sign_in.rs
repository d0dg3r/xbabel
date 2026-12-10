//! Google browser sign-in: loopback listener, consent page in the browser, authorization
//! code, token exchange. Connecting a Google **Account** and «Erneut anmelden» both run it.

use super::*;

/// How long the loopback listener waits for Google's callback.
const GOOGLE_SIGN_IN_TIMEOUT: StdDuration = StdDuration::from_secs(120);

/// A Google browser sign-in whose consent page is open and whose callback is pending.
pub(super) struct GoogleBrowserSignIn {
    listener: OAuthLoopbackListener,
    pkce: PkceSession,
    redirect_uri: String,
    client_id: String,
    client_secret: Option<String>,
    no_refresh: String,
}

/// Tokens of a finished Google browser sign-in. They stay in memory until the **Hub**
/// stores the refresh token in the OS keyring, together with the time Google granted it.
pub(super) struct GoogleSignInTokens {
    pub(super) access_token: String,
    pub(super) refresh_token: String,
    /// When the token exchange answered, in epoch seconds. Connecting and «Erneut anmelden»
    /// both store it in the grant; the **Hub** compares it with the sync time of a refusal.
    pub(super) granted_at_epoch_secs: i64,
    /// The permissions Google reported at the code exchange.
    pub(super) granted_scopes: Vec<String>,
}

impl XbabelHubView {
    /// Binds the loopback listener and opens Google's calendar consent page for this OAuth
    /// client. The error is the shown line of a listener that could not bind.
    pub(super) fn start_google_browser_sign_in(
        &self,
        client_id: String,
        client_secret: Option<String>,
    ) -> Result<GoogleBrowserSignIn, String> {
        let calendar = [xbabel_calendar::google::GOOGLE_CALENDAR_SCOPE];
        self.start_google_browser_consent(client_id, client_secret, &calendar)
    }

    /// Like [`Self::start_google_browser_sign_in`], for exactly `scopes`; Google keeps the
    /// permissions this client already holds.
    pub(super) fn start_google_browser_consent(
        &self,
        client_id: String,
        client_secret: Option<String>,
        scopes: &[&str],
    ) -> Result<GoogleBrowserSignIn, String> {
        let mut listener =
            OAuthLoopbackListener::bind().map_err(|err| self.hub.settings_shown_message(&err))?;
        listener.set_connected_page(self.hub.settings_google_oauth_connected_page());
        listener.set_failed_page(self.hub.settings_google_oauth_failed_page());
        let redirect_uri = listener.redirect_uri();
        let pkce = PkceSession::generate();
        let auth_url = pkce.consent_url(&client_id, &redirect_uri, scopes);
        let _ = XdgUrlOpener.open_url(&auth_url);
        Ok(GoogleBrowserSignIn {
            listener,
            pkce,
            redirect_uri,
            client_id,
            client_secret,
            no_refresh: self.hub.settings_google_no_refresh().to_string(),
        })
    }
}

impl GoogleBrowserSignIn {
    /// Waits for Google's callback and exchanges the code. Blocks; run it on the
    /// background executor. A sign-in without a refresh token fails.
    pub(super) fn finish(self) -> Result<GoogleSignInTokens, String> {
        let code = self
            .listener
            .wait_for_code(&self.pkce.state, GOOGLE_SIGN_IN_TIMEOUT)?;
        let tokens = exchange_pkce_code(
            GOOGLE_TOKEN_URL,
            &self.client_id,
            self.client_secret.as_deref(),
            &code,
            &self.redirect_uri,
            &self.pkce.verifier,
        )?;
        let granted_scopes = tokens.granted_scopes();
        let refresh_token = tokens.refresh_token.ok_or(self.no_refresh)?;
        Ok(GoogleSignInTokens {
            access_token: tokens.access_token,
            refresh_token,
            granted_at_epoch_secs: Utc::now().timestamp(),
            granted_scopes,
        })
    }
}
