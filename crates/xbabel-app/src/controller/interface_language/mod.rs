mod copy_calendar;
mod copy_call_cockpit;
mod copy_chat_accounts;
mod copy_chat_request;
mod copy_google;
mod copy_hub;
mod copy_hub_2;
mod copy_hub_3;
pub(crate) use copy_hub_3::chat_provider_missing;
mod copy_invitations;
mod copy_jitsi;
mod copy_policy_mark;
mod copy_status_error;
mod copy_teams;
mod copy_transcript;
mod copy_voice;

use super::*;

pub use xbabel_core::InterfaceLanguage;

const TEAMS_BROWSER_TARGET_MISSING_DE: &str = "Kein aktives Teams-Browser-Target gefunden";
const TEAMS_BINARY_MISSING_DE: &str = "Kein Chromium/Chrome-Binary für Teams-Session gefunden";
const TEAMS_PAGE_NOT_READY_DE: &str = "Teams-Seite nicht bereit";
const TEAMS_PRESENCE_MISSING_DE: &str = "Teams-Presence fehlt";
const TEAMS_CALL_FAILED_DE: &str = "Teams-Anruf fehlgeschlagen";
const TEAMS_CALL_STATUS_MISSING_DE: &str = "Teams-Call-Status fehlt";
const TEAMS_COMMAND_FAILED_DE: &str = "Teams-Befehl fehlgeschlagen";
const OAUTH_CALLBACK_REQUEST_INVALID_DE: &str = "Ungültiger OAuth-Callback-HTTP-Request";
const OAUTH_STATE_MISMATCH_DE: &str = "OAuth State-Parameter stimmt nicht überein (CSRF-Schutz)";
const OAUTH_CALLBACK_MISSING_CODE_DE: &str = "OAuth-Callback enthält keinen Authorization Code";
const GOOGLE_OAUTH_TIMEOUT_DE: &str = "Zeitüberschreitung beim Warten auf Google OAuth-Callback";
const INVALID_START_TIMESTAMP_DE: &str = "Ungültiger Start-Timestamp";
const INVALID_END_TIMESTAMP_DE: &str = "Ungültiger End-Timestamp";
const CALDAV_HOME_SET_MISSING: &str = "CalDAV server did not return calendar-home-set";
const CALDAV_PRINCIPAL_MISSING: &str = "CalDAV server did not return current-user-principal";
const CALDAV_DISCOVERY_401_HINT_DE: &str = " (bei iCloud: primäre Apple-ID + 19-stelliges App-Passwort xxxx-xxxx-xxxx-xxxx von account.apple.com nutzen)";
const TEAMS_GRAPH_TOKEN_CONNECT_SUFFIX_DE: &str = " aktiv (bitte Teams-Session verbinden)";

/// Visible copy for the **InterfaceLanguage** control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceLanguageControl {
    pub label: String,
    pub german_option: String,
    pub english_option: String,
}

fn looks_like_raw_json_or_http_body(message: &str) -> bool {
    let trimmed = message.trim();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        return true;
    }
    trimmed.contains("\"error\"") && trimmed.contains('{')
}

fn hub_backup_quoted_name<'a>(message: &'a str, suffix: &str) -> Option<&'a str> {
    message
        .strip_prefix("Sicherung '")
        .and_then(|rest| rest.strip_suffix(suffix))
}

#[cfg(test)]
mod tests;
