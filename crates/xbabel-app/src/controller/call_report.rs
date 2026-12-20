//! **CallReport** of a Teams Org **Call** after hangup.

use super::*;

/// The **CallReport** card on idle **Calls**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallReportView {
    pub title: &'static str,
    pub codec_label: &'static str,
    pub codec: String,
    pub bitrate_label: &'static str,
    pub bitrate: String,
    pub loss_label: &'static str,
    pub loss: String,
    pub dropouts_label: &'static str,
    pub dropouts: String,
    pub close_label: &'static str,
}

impl HubController {
    /// Keep the latest audio sample of `account_id`'s live Teams Org **Call**.
    pub(crate) fn note_call_audio_sample(
        &mut self,
        account_id: AccountId,
        sample: xbabel_core::CallAudioSample,
    ) {
        if !self.account_is_teams_org(&account_id) {
            return;
        }
        self.call_audio_sample = Some((account_id, sample));
    }

    /// After hangup, turn collected samples into a session-only **CallReport**.
    pub(crate) fn publish_call_report_after_hangup(&mut self, account_id: &AccountId) {
        if !self.account_is_teams_org(account_id) {
            self.call_audio_sample = None;
            return;
        }
        let Some((sampled, sample)) = self.call_audio_sample.take() else {
            return;
        };
        if &sampled != account_id {
            self.call_audio_sample = Some((sampled, sample));
            return;
        }
        self.call_report = Some(call_report_from_sample(&sample));
    }

    /// The **CallReport** of the last Teams Org **Call**, until close or the next **Call**.
    pub fn call_report(&self) -> Option<xbabel_core::CallReport> {
        self.call_report.clone()
    }

    /// The **CallReport** card on idle **Calls**, if a report is open.
    pub fn call_report_view(&self) -> Option<CallReportView> {
        let report = self.call_report.as_ref()?;
        Some(CallReportView {
            title: self.call_report_title(),
            codec_label: self.call_report_codec_label(),
            codec: report.codec.clone(),
            bitrate_label: self.call_report_bitrate_label(),
            bitrate: format!("{} bit/s", report.bitrate_bps),
            loss_label: self.call_report_loss_label(),
            loss: report.loss.to_string(),
            dropouts_label: self.call_report_dropouts_label(),
            dropouts: report.dropouts.to_string(),
            close_label: self.call_report_close_label(),
        })
    }

    /// Close the session-only **CallReport** card.
    pub fn close_call_report(&mut self) {
        self.call_report = None;
    }

    /// The next **Call** clears the previous **CallReport** and any leftover samples.
    pub(crate) fn clear_call_report_for_next_call(&mut self) {
        self.call_report = None;
        self.call_audio_sample = None;
    }

    fn account_is_teams_org(&self, account_id: &AccountId) -> bool {
        self.config
            .accounts
            .iter()
            .any(|account| &account.id == account_id && account.provider == ProviderKind::TeamsOrg)
    }
}

fn call_report_from_sample(sample: &xbabel_core::CallAudioSample) -> xbabel_core::CallReport {
    let bitrate_bps = if sample.collected_ms == 0 {
        0
    } else {
        ((sample.bytes.saturating_mul(8).saturating_mul(1_000)) / sample.collected_ms) as u32
    };
    xbabel_core::CallReport {
        codec: sample.codec.clone(),
        bitrate_bps,
        loss: sample.loss,
        dropouts: sample.concealed_samples,
    }
}

#[cfg(test)]
#[path = "call_report_tests.rs"]
mod tests;
