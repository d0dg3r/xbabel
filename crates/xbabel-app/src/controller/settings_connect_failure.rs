//! The one sentence a failed connect or «Erneut anmelden» shows. The **Provider** text goes
//! to the log without its secrets and never to the screen.

use super::*;
use xbabel_core::web_credentials::{OTHER_ORIGIN_REFUSED, PLAIN_HTTP_REFUSED};
use xbabel_mail::google::GoogleApiDisabled;

/// What the browser loopback reports when the consent did not come back.
const SIGN_IN_NOT_FINISHED: [&str; 4] = [
    "Google OAuth abgebrochen oder fehlgeschlagen: ",
    "Zeitüberschreitung beim Warten auf Google OAuth",
    "OAuth State-Parameter stimmt nicht",
    "OAuth-Callback enthält",
];

impl HubController {
    /// A catalog sentence for a failed connect of `kind`. `raw` is logged, never shown.
    pub(crate) fn settings_connect_failure(
        &self,
        kind: OnboardingProviderKind,
        raw: &str,
        secrets: &[&str],
    ) -> String {
        if let Some(sentence) = self.settings_known_failure(raw) {
            return sentence;
        }
        crate::controller::chats::write_error_log_line(format!(
            "xbabel-connect-error {kind:?} {}",
            without_secrets(raw, secrets)
        ));
        let rejected = ["HTTP 401", "HTTP 403", "invalid_auth", "not_authed"];
        if rejected.iter().any(|code| raw.contains(code)) {
            return self.settings_sign_in_rejected().into();
        }
        let incomplete = [
            "relative URL without a base",
            "invalid CalDAV URL ",
            "invalid base URL ",
            "builder error",
        ];
        if incomplete.iter().any(|part| raw.contains(part)) {
            return self.settings_address_incomplete().into();
        }
        if raw.starts_with("Matrix MXID ungültig") {
            return self.settings_mxid_invalid().into();
        }
        self.settings_connect_failed_for(kind).into()
    }

    /// Sentences that are safe to show: already translated by the **Hub**, or a known text
    /// that carries no **Provider** payload.
    pub(crate) fn settings_known_failure(&self, raw: &str) -> Option<String> {
        let translated = [
            self.settings_reauthentication_unavailable().to_string(),
            self.settings_reauthentication_secret_missing().to_string(),
            self.settings_google_no_refresh().to_string(),
            self.settings_slack_token_type_refused(),
        ];
        if translated.iter().any(|sentence| sentence == raw) {
            return Some(raw.to_string());
        }
        if let Some(sentence) = self.slack_catalog_shown_message(raw)
            && (raw == "Slack Session needs a classic user token"
                || raw == "Slack Account already connected; reauth")
        {
            return Some(sentence);
        }
        if let Some(disabled) = GoogleApiDisabled::from_message(raw) {
            return Some(self.settings_google_api_disabled(&disabled));
        }
        // Neither the field nor the environment named a client id.
        if raw.starts_with("Google OAuth Client-ID fehlt") {
            let kind = OnboardingProviderKind::GoogleWorkspace;
            let field = OnboardingConnectFieldId::Username;
            return Some(self.settings_missing_connect_field(kind, field).into());
        }
        if raw.contains(PLAIN_HTTP_REFUSED) {
            return Some(self.settings_https_required().into());
        }
        if raw.contains(OTHER_ORIGIN_REFUSED) {
            return Some(self.settings_other_host_refused().into());
        }
        if SIGN_IN_NOT_FINISHED
            .iter()
            .any(|start| raw.starts_with(start))
        {
            return Some(self.settings_browser_sign_in_not_finished().into());
        }
        None
    }
}

/// `raw` with every typed secret and every Slack token cut out, for the log.
fn without_secrets(raw: &str, secrets: &[&str]) -> String {
    let mut line = raw.to_string();
    for secret in secrets.iter().map(|secret| secret.trim()) {
        if !secret.is_empty() {
            line = line.replace(secret, "<redacted>");
        }
    }
    line.split(' ')
        .map(|word| {
            if ["xox", "xapp-"].iter().any(|start| word.contains(start)) {
                "<redacted>"
            } else {
                word
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::without_secrets;

    #[test]
    fn the_log_line_drops_typed_secrets_and_slack_tokens() {
        assert_eq!(
            without_secrets("401 for secret-words and xoxp-example", &["secret-words"]),
            "401 for <redacted> and <redacted>"
        );
    }
}
