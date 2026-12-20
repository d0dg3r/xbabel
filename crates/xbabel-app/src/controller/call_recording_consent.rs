//! **RecordingConsent** and the recording hint of a Teams Org meeting **Call**.

use super::*;

/// The **RecordingConsent** strip of the live meeting **Call**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingConsentView {
    /// «Zustimmen» / «Agree».
    pub agree_label: &'static str,
    /// Consent failure or «consent first», shown on the strip.
    pub failure: Option<&'static str>,
}

impl HubController {
    /// Keep whether `account_id`'s meeting requires **RecordingConsent**.
    pub(crate) fn note_recording_consent_required(
        &mut self,
        account_id: AccountId,
        required: bool,
    ) {
        self.call_recording_consent = required.then_some(account_id);
        if !required {
            self.call_recording_consent_failure = None;
        }
    }

    /// Forget **RecordingConsent** of a **Call** that ended.
    pub(crate) fn forget_recording_consent(&mut self, account_id: &AccountId) {
        self.call_recording_consent
            .take_if(|required_in| required_in == account_id);
        self.call_recording_consent_failure = None;
    }

    /// Keep a consent failure for the strip; other notices stay silent.
    pub(crate) fn note_recording_consent_notice(&mut self, notice: &str) {
        let key = notice.split('\u{1f}').next().unwrap_or(notice);
        self.call_recording_consent_failure = match key {
            "calls.notice.confirm_recording_failed" => Some(self.recording_consent_failed_line()),
            "calls.notice.consent_first" => Some(self.recording_consent_first_line()),
            _ => self.call_recording_consent_failure,
        };
    }

    /// The **RecordingConsent** strip of the live **Call**, if consent is required.
    pub fn recording_consent_view(&self) -> Option<RecordingConsentView> {
        let account_id = self.call_recording_consent.as_ref()?;
        if self.active_call_account() != Some(account_id) {
            return None;
        }
        Some(RecordingConsentView {
            agree_label: self.recording_consent_agree_label(),
            failure: self.call_recording_consent_failure,
        })
    }

    /// Whether unmute and camera stay blocked until **RecordingConsent**.
    pub(crate) fn recording_consent_blocks_media(&self) -> bool {
        self.recording_consent_view().is_some()
    }

    /// Keep whether the cloud recording of `account_id`'s **Call** is running.
    pub(crate) fn note_recording_running(&mut self, account_id: AccountId, running: bool) {
        self.call_recording_running = running.then_some(account_id);
    }

    /// Forget the recording hint of a **Call** that ended.
    pub(crate) fn forget_recording_running(&mut self, account_id: &AccountId) {
        self.call_recording_running
            .take_if(|running_in| running_in == account_id);
    }

    /// «Aufzeichnung» / «Recording» while the cloud recording of the live **Call** runs.
    pub fn recording_hint(&self) -> Option<&'static str> {
        let account_id = self.call_recording_running.as_ref()?;
        if self.active_call_account() != Some(account_id) {
            return None;
        }
        Some(self.recording_running_hint())
    }

    /// Give **RecordingConsent** for the live meeting **Call**.
    pub fn agree_recording_consent(&mut self) -> Result<(), ProviderError> {
        if self.recording_consent_view().is_none() {
            return Ok(());
        }
        let Some(account_id) = self.active_call_account().cloned() else {
            return Err(ProviderError::new(self.settings_call_provider_missing()));
        };
        let events = {
            let provider = self.call_provider_mut(&account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::RecordingConsent)?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "call_recording_consent_tests.rs"]
mod tests;
