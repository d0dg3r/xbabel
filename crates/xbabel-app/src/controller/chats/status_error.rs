//! The status error above Chats, Calls and the **Call** cockpit: one sentence per failure kind.
//! The raw **Provider** or browser text stays here for the log; the screen never shows it.

use super::*;
use crate::controller::session_lifecycle::{
    teams_browser_gap_needs_sign_in, teams_no_fresh_token_needs_sign_in,
};

/// What failed, as far as the Hub can tell from where the error was set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusErrorKind {
    DirectorySearchFailed,
    InboxFailed,
    /// The Teams page is gone or holds no fresh token: only a new sign-in helps.
    SignInNeeded,
    /// The Teams page or **Session** failed for another reason: open the window or sign in again.
    SessionFailed,
    /// A link of the stream did not open in the browser.
    LinkNotOpened,
    /// A link names a message the loaded history does not hold.
    LinkedMessageNotLoaded,
    /// A send, a **Call** or another action failed with a text the catalog does not know.
    ActionFailed,
}

/// What the log reads when a link names a message outside the loaded history.
const LINKED_MESSAGE_NOT_LOADED: &str = "linked message is not in the loaded history";

/// Which **Account** each status error came from.
#[derive(Debug, Default)]
pub(in crate::controller) struct StatusErrorOrigin {
    pub(super) directory_account: Option<AccountId>,
    /// The raw inbox text the last refresh set, and the **Account** whose list failed.
    pub(super) inbox: Option<(AccountId, String)>,
    /// The raw text of the last failed Teams session, and its **Account**.
    pub(in crate::controller) session: Option<(AccountId, String)>,
    /// The raw text of the last link that did not open.
    link: Option<String>,
    /// The raw text of the last **DirectoryPerson** whose **Conversation** did not open.
    pub(super) opening: Option<String>,
    /// The raw text the log saw last, so a steady error is written once, not every tick.
    logged: Option<String>,
    /// The raw **Account** card errors the log saw last, sorted by **Account**.
    pub(in crate::controller) logged_accounts: Vec<(AccountId, String)>,
}

impl HubController {
    /// Calls and Chats show a directory search failure ahead of an inbox error.
    pub fn shown_status_error(&self) -> Option<String> {
        if self.directory_search_error().is_some() {
            let provider =
                self.status_error_provider(self.status_error_origin.directory_account.as_ref());
            return Some(
                self.status_error_sentence(StatusErrorKind::DirectorySearchFailed, &provider),
            );
        }
        let message = self.chat_error()?;
        if teams_browser_gap_needs_sign_in(message) || teams_no_fresh_token_needs_sign_in(message) {
            let provider = self.status_error_provider(None);
            return Some(self.status_error_sentence(StatusErrorKind::SignInNeeded, &provider));
        }
        let origin = &self.status_error_origin;
        if let Some((account_id, _)) = [&origin.inbox, &origin.session]
            .into_iter()
            .flatten()
            .find(|(_, raw)| raw == message)
        {
            if let Some(sentence) = self.slack_catalog_shown_message(message) {
                return Some(sentence);
            }
            let provider = self.status_error_provider(Some(account_id));
            return Some(self.status_error_sentence(StatusErrorKind::InboxFailed, &provider));
        }
        if origin.link.as_deref() == Some(message) {
            let provider = self.status_error_provider(None);
            return Some(self.status_error_sentence(StatusErrorKind::LinkNotOpened, &provider));
        }
        if message == LINKED_MESSAGE_NOT_LOADED {
            let provider = self.status_error_provider(None);
            let kind = StatusErrorKind::LinkedMessageNotLoaded;
            return Some(self.status_error_sentence(kind, &provider));
        }
        if let Some(sentence) = self.catalog_shown_message(message) {
            return Some(sentence);
        }
        let provider = self.status_error_provider(None);
        Some(self.status_error_sentence(StatusErrorKind::ActionFailed, &provider))
    }

    /// Puts a link that did not open on the status line.
    pub(in crate::controller) fn note_link_not_opened(&mut self, raw: String) {
        self.status_error_origin.link = Some(raw.clone());
        self.chat_error = Some(raw);
    }

    /// Puts a linked message the loaded history does not hold on the status line.
    pub(in crate::controller) fn note_linked_message_not_loaded(&mut self) {
        self.chat_error = Some(LINKED_MESSAGE_NOT_LOADED.to_string());
    }

    /// Another link was clicked: the word about the last one goes.
    pub(in crate::controller) fn clear_linked_message_not_loaded(&mut self) {
        if self.chat_error.as_deref() == Some(LINKED_MESSAGE_NOT_LOADED) {
            self.chat_error = None;
        }
    }

    /// The one-second tick writes the raw text to the log when it changes; the screen never shows it.
    pub(crate) fn log_status_error_change(&mut self) {
        self.log_account_error_change();
        let raw = self
            .directory_search_error
            .clone()
            .or_else(|| self.chat_error.clone());
        if raw == self.status_error_origin.logged {
            return;
        }
        if let Some(raw) = &raw {
            // Host only, never path, query or e-mail (audit B9).
            let redacted = xbabel_core::diagnostics::redact_text(raw);
            write_error_log_line(format!("xbabel-status-error {redacted}"));
        }
        self.status_error_origin.logged = raw;
    }

    /// The **Provider** in plain words: both Teams kinds read «Teams».
    pub(in crate::controller) fn status_error_provider(
        &self,
        account_id: Option<&AccountId>,
    ) -> String {
        let Some(account_id) = account_id else {
            return "Teams".to_string();
        };
        provider_plain_name(&self.provider_of_account(account_id))
    }
}

/// The **Provider** in plain words. Both Teams kinds read «Teams»; the open **Conversation**
/// header names the Teams kind itself and takes every other name from here.
pub(in crate::controller) fn provider_plain_name(kind: &ProviderKind) -> String {
    match kind {
        ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal => "Teams".to_string(),
        ProviderKind::Slack => "Slack".to_string(),
        ProviderKind::Matrix => "Matrix".to_string(),
        ProviderKind::NextcloudTalk => "Nextcloud Talk".to_string(),
        ProviderKind::Sip => "SIP".to_string(),
        ProviderKind::Jitsi => "Jitsi".to_string(),
        ProviderKind::GoogleMeet => "Google Meet".to_string(),
        ProviderKind::Zoom => "Zoom".to_string(),
        ProviderKind::BigBlueButton => "BigBlueButton".to_string(),
        ProviderKind::ExternalPlugin(name) => name.clone(),
    }
}

/// Writes one raw error line to the diagnostics log. The Hub has no logger; stderr is that
/// log (like the frame probe). Tests read back exactly the lines written.
pub(in crate::controller) fn write_error_log_line(line: String) {
    eprintln!("{line}");
    #[cfg(test)]
    WRITTEN_ERROR_LOG_LINES.with(|lines| lines.borrow_mut().push(line));
}

#[cfg(test)]
thread_local! {
    static WRITTEN_ERROR_LOG_LINES: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The lines this test thread wrote since the last call, oldest first.
#[cfg(test)]
pub(in crate::controller) fn take_written_error_log_lines() -> Vec<String> {
    WRITTEN_ERROR_LOG_LINES.with(|lines| std::mem::take(&mut *lines.borrow_mut()))
}
