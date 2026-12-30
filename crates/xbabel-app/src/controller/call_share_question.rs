//! Starting a screen share, and the question before it takes the presentation from another
//! **Participant** (teams-engine-upstream-wave-3 02). The engine replaces whoever presents.

use super::*;
use xbabel_core::{CallCommand, ShareKind, ShareSource};

/// What the user picked in the share menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ShareStart {
    /// The picker of the system asks for the screen or window.
    Portal(ShareKind),
    Source(ShareSource),
}

/// A share that waits for the answer to «Stattdessen präsentieren?».
pub(crate) struct PendingShare {
    account_id: AccountId,
    start: ShareStart,
}

/// What a share started now would end: a screen, or `content`.
struct Replaced<'a> {
    presenter: Option<&'a str>,
    content: Option<&'a xbabel_core::PresentedContent>,
}

/// The question over the media stage while a share would end the presentation of another
/// **Participant**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallShareQuestionViewModel {
    /// Who presents, and what sharing now does.
    pub detail: String,
    /// «Stattdessen präsentieren» / «Present instead».
    pub confirm_label: &'static str,
    /// «Abbrechen» / «Cancel».
    pub cancel_label: &'static str,
}

impl HubController {
    /// Start mid-call Wayland/macOS portal screen sharing (`Screen` or `Window`).
    pub fn start_portal_screen_share(
        &mut self,
        account_id: &AccountId,
        kind: ShareKind,
    ) -> Result<(), ProviderError> {
        self.ask_or_start_share(account_id, ShareStart::Portal(kind))
    }

    /// Start mid-call X11 screen sharing for an enumerated `ShareSource`.
    pub fn start_screen_share_source(
        &mut self,
        account_id: &AccountId,
        source: ShareSource,
    ) -> Result<(), ProviderError> {
        self.ask_or_start_share(account_id, ShareStart::Source(source))
    }

    fn ask_or_start_share(
        &mut self,
        account_id: &AccountId,
        start: ShareStart,
    ) -> Result<(), ProviderError> {
        if self.presenter_to_replace().is_none() {
            return self.start_share_now(account_id, start);
        }
        self.call_share_question = Some(PendingShare {
            account_id: account_id.clone(),
            start,
        });
        Ok(())
    }

    /// Whoever a share started now would replace. `None` while we present ourselves: then only
    /// the source changes.
    fn presenter_to_replace(&self) -> Option<Replaced<'_>> {
        if self.call.active_call_local_share.is_some() {
            return None;
        }
        if let Some(presenter) = self.call.active_call_remote_share.as_deref() {
            return Some(Replaced {
                presenter: Some(presenter),
                content: None,
            });
        }
        let (presented_in, content) = self.call_presented_content.as_ref()?;
        (self.active_call_account() == Some(presented_in)).then_some(Replaced {
            presenter: content.presenter.as_deref(),
            content: Some(content),
        })
    }

    fn start_share_now(
        &mut self,
        account_id: &AccountId,
        start: ShareStart,
    ) -> Result<(), ProviderError> {
        let command = match start {
            ShareStart::Portal(kind) => CallCommand::StartPortalShare(kind),
            ShareStart::Source(source) => CallCommand::StartShare(source),
        };
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(command)?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Keep who presents in the live **Call**.
    pub(crate) fn note_call_presenter(&mut self, presenter: Option<String>) {
        if self.call.active_call_remote_share != presenter {
            // The question named somebody else.
            self.call_share_question = None;
        }
        self.call.active_call_remote_share = presenter;
    }

    /// Keep the whiteboard or file somebody presents in `account_id`'s **Call**.
    pub(crate) fn note_presented_content(
        &mut self,
        account_id: AccountId,
        content: Option<xbabel_core::PresentedContent>,
    ) {
        let presented = content.map(|content| (account_id, content));
        if self.call_presented_content != presented {
            // The question was about something else.
            self.call_share_question = None;
        }
        self.call_presented_content = presented;
    }

    /// Forget what was presented in a **Call** that ended.
    pub(crate) fn forget_presented_content(&mut self, account_id: &AccountId) {
        self.call_presented_content
            .take_if(|(presented_in, _)| presented_in == account_id);
    }

    /// The open question, while the share it is about would still replace somebody.
    pub fn call_share_question_view(&self) -> Option<CallShareQuestionViewModel> {
        let pending = self.call_share_question.as_ref()?;
        if self.active_call_account() != Some(&pending.account_id) {
            return None;
        }
        let replaced = self.presenter_to_replace()?;
        let presenter = replaced.presenter.unwrap_or_default();
        let name = self
            .call_stage_view_model()
            .and_then(|stage| {
                stage
                    .remote_tiles
                    .into_iter()
                    .find(|tile| tile.participant_id == presenter)
            })
            .map(|tile| tile.display_name)
            .filter(|name| !name.is_empty() && name != presenter);
        Some(CallShareQuestionViewModel {
            detail: self.call_share_question_detail(name.as_deref(), replaced.content),
            confirm_label: self.call_share_question_confirm_label(),
            cancel_label: self.call_share_question_cancel_label(),
        })
    }

    /// «Stattdessen präsentieren»: start the share that waits for the answer.
    pub fn confirm_call_share_question(&mut self) -> Result<(), ProviderError> {
        match self.call_share_question.take() {
            Some(pending) => self.start_share_now(&pending.account_id, pending.start),
            None => Ok(()),
        }
    }

    /// «Abbrechen»: the other **Participant** goes on presenting.
    pub fn cancel_call_share_question(&mut self) {
        self.call_share_question = None;
    }
}

#[cfg(test)]
#[path = "call_share_question_tests.rs"]
mod tests;
