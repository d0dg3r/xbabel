//! The status error above Chats, Calls and the **Call** cockpit: one sentence per failure kind.
//! The raw **Provider** or browser text stays here for the log; the screen never shows it.

use super::*;

/// What failed, as far as the Hub can tell from where the error was set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusErrorKind {
    DirectorySearchFailed,
}

/// Which **Account** each status error came from.
#[derive(Debug, Default)]
pub(in crate::controller) struct StatusErrorOrigin {
    pub(super) directory_account: Option<AccountId>,
}

impl HubController {
    /// Calls and Chats show a directory search failure ahead of an inbox error.
    pub fn shown_status_error(&self) -> Option<String> {
        if self.directory_search_error.is_some() {
            let provider =
                self.status_error_provider(self.status_error_origin.directory_account.as_ref());
            return Some(
                self.status_error_sentence(StatusErrorKind::DirectorySearchFailed, &provider),
            );
        }
        self.chat_error()
            .map(|message| self.settings_shown_message(message))
    }

    /// The **Provider** in plain words: both Teams kinds read «Teams».
    fn status_error_provider(&self, account_id: Option<&AccountId>) -> String {
        let Some(account_id) = account_id else {
            return "Teams".to_string();
        };
        match self.provider_of_account(account_id) {
            ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal => "Teams".to_string(),
            ProviderKind::Slack => "Slack".to_string(),
            ProviderKind::Matrix => "Matrix".to_string(),
            ProviderKind::NextcloudTalk => "Nextcloud Talk".to_string(),
            ProviderKind::Sip => "SIP".to_string(),
            ProviderKind::Jitsi => "Jitsi".to_string(),
            ProviderKind::GoogleMeet => "Google Meet".to_string(),
            ProviderKind::Zoom => "Zoom".to_string(),
            ProviderKind::BigBlueButton => "BigBlueButton".to_string(),
            ProviderKind::ExternalPlugin(name) => name,
        }
    }
}
