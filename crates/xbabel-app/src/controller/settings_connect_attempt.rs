//! Which connect form is on the right, and the background connects started from it: the
//! form generation the shell repaints its inputs for, one running connect per **Provider**,
//! and whether a finished one may still move the pane.

use std::collections::HashSet;

use super::*;

/// Form and connect state behind the **Accounts** pane.
#[derive(Debug, Default)]
pub(crate) struct ConnectForms {
    /// Rises with every change of the pane, the catalog tile or the **Settings** area.
    generation: u64,
    /// **Provider**s whose background connect has not finished.
    pending: HashSet<OnboardingProviderKind>,
    /// The running Slack paste; the tick settles it.
    slack_paste: Option<ConnectAttempt>,
    /// A connect is being applied whose form the user has left.
    pub(super) applying_stale_result: bool,
}

/// One background connect: the **Provider** and the form it was started from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectAttempt {
    kind: OnboardingProviderKind,
    generation: u64,
}

impl HubController {
    /// Puts `pane` on the right. Opening the catalog or changing the pane empties the
    /// connect fields; the shell then empties its painted secret inputs too.
    pub(crate) fn show_settings_pane(&mut self, pane: SettingsStudioPaneMode) {
        let opens_catalog = matches!(pane, SettingsStudioPaneMode::AddProviderCatalog(_));
        let changed = self.settings_studio_pane != pane;
        self.settings_studio_pane = pane;
        if opens_catalog || changed {
            self.renew_settings_form();
        }
    }

    /// Empties the connect fields of the pane on the right.
    pub(crate) fn renew_settings_form(&mut self) {
        self.connect_forms.generation += 1;
        let kind = self.settings_onboarding_form().kind;
        self.clear_onboarding_connect_fields(kind);
    }

    /// The shell repaints its inputs when this differs from what it painted.
    pub(crate) fn settings_form_generation(&self) -> u64 {
        self.connect_forms.generation
    }

    /// `true` while the **Provider** of the shown form still connects; its button is off.
    pub fn connect_pending(&self) -> bool {
        matches!(
            self.settings_studio_pane,
            SettingsStudioPaneMode::AddProviderCatalog(kind)
                if self.connect_forms.pending.contains(&kind)
        )
    }

    /// Marks the shown **Provider** as connecting. `None` when the pane is no connect form
    /// or that **Provider** already connects.
    pub fn begin_connect_attempt(&mut self) -> Option<ConnectAttempt> {
        let SettingsStudioPaneMode::AddProviderCatalog(kind) = self.settings_studio_pane else {
            return None;
        };
        self.connect_forms
            .pending
            .insert(kind)
            .then_some(ConnectAttempt {
                kind,
                generation: self.connect_forms.generation,
            })
    }

    /// `true` while the form this connect was started from is still on the right.
    pub fn connect_attempt_is_open(&self, attempt: ConnectAttempt) -> bool {
        attempt.generation == self.connect_forms.generation
    }

    /// Takes the result of a background connect and frees its button. `apply` stores the
    /// **Account** either way; it moves the pane only when the form is still open, which the
    /// second value tells.
    pub fn settle_connect<T>(
        &mut self,
        attempt: ConnectAttempt,
        apply: impl FnOnce(&mut Self) -> T,
    ) -> (T, bool) {
        self.connect_forms.pending.remove(&attempt.kind);
        let open = self.connect_attempt_is_open(attempt);
        self.connect_forms.applying_stale_result = !open;
        let applied = apply(self);
        self.connect_forms.applying_stale_result = false;
        (applied, open)
    }

    /// Keeps the attempt of a started Slack paste until the tick takes its result.
    pub(crate) fn hold_slack_paste_attempt(&mut self, attempt: ConnectAttempt) {
        self.connect_forms.slack_paste = Some(attempt);
    }

    /// Frees the Slack button after a finished paste; `true` while its form is still open.
    pub(crate) fn release_slack_paste_attempt(&mut self) -> bool {
        let Some(attempt) = self.connect_forms.slack_paste.take() else {
            return false;
        };
        self.settle_connect(attempt, |_| ()).1
    }
}
