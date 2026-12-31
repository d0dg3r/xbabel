//! Short lines on the live Teams Org **Call**: speaking while muted, muted by someone, and who
//! started a recording, and what the organizer turned off.

use super::*;
use xbabel_core::TurnedOffForMe;

/// The notice bar of the **Call Cockpit**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallNoticeView {
    pub text: String,
    /// «Schliessen» / «Close».
    pub dismiss_label: &'static str,
}

/// What the live **Call** has to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CallNotice {
    SpeakingWhileMuted,
    MutedBySomeone,
    /// The organizer turned these off for me.
    TurnedOff(TurnedOffForMe),
    /// These may be turned on again.
    AllowedAgain(TurnedOffForMe),
    CaptureStarted {
        capture: Capture,
        by: Option<String>,
    },
}

/// What a **Participant** started on the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Capture {
    Recording,
    Transcription,
    Both,
}

impl HubController {
    /// The notice of the live **Call**, if there is one.
    pub fn call_notice_view(&self) -> Option<CallNoticeView> {
        let (account_id, notice) = self.call_notice.as_ref()?;
        if self.active_call_account() != Some(account_id) {
            return None;
        }
        let text = match notice {
            CallNotice::SpeakingWhileMuted => self.call_speaking_while_muted_line().to_owned(),
            CallNotice::MutedBySomeone => self.call_muted_by_someone_line().to_owned(),
            CallNotice::TurnedOff(what) => self.call_turned_off_line(*what).to_owned(),
            CallNotice::AllowedAgain(what) => self.call_allowed_again_line(*what).to_owned(),
            CallNotice::CaptureStarted { capture, by } => {
                let name = by.as_deref().and_then(|id| self.call_tile_name(id));
                self.call_capture_started_line(*capture, name.as_deref())
            }
        };
        Some(CallNoticeView {
            text,
            dismiss_label: self.call_notice_dismiss_label(),
        })
    }

    /// Close the notice bar.
    pub fn dismiss_call_notice(&mut self) {
        self.call_notice = None;
    }

    /// Keep a mute notice of the engine; other notices have their own surfaces.
    pub(crate) fn note_call_mute_notice(&mut self, account_id: AccountId, notice: &str) {
        if self.turned_off_for_me(&account_id).microphone {
            // The organizer turned it off: that is the reason, and unmuting does not help.
            return;
        }
        let kept = match notice.split('\u{1f}').next().unwrap_or(notice) {
            "calls.notice.speaking_while_muted" => CallNotice::SpeakingWhileMuted,
            "calls.notice.muted_by_someone" => CallNotice::MutedBySomeone,
            _ => return,
        };
        self.call_notice = Some((account_id, kept));
    }

    /// The microphone is on again, so no mute notice is true any more.
    pub(crate) fn forget_call_mute_notice(&mut self) {
        self.call_notice.take_if(|(_, notice)| match notice {
            CallNotice::SpeakingWhileMuted | CallNotice::MutedBySomeone => true,
            CallNotice::AllowedAgain(what) => what.microphone,
            CallNotice::TurnedOff(_) | CallNotice::CaptureStarted { .. } => false,
        });
    }

    /// Someone started the cloud recording, the transcription, or both.
    pub(crate) fn note_capture_started(
        &mut self,
        account_id: AccountId,
        recording: bool,
        transcription: bool,
        by: Option<String>,
    ) {
        let capture = match (recording, transcription) {
            (true, true) => Capture::Both,
            (true, false) => Capture::Recording,
            (false, true) => Capture::Transcription,
            (false, false) => return,
        };
        self.call_notice = Some((account_id, CallNotice::CaptureStarted { capture, by }));
    }

    /// The recording stopped, so the line that names its starter goes.
    pub(crate) fn forget_recording_started(&mut self) {
        self.call_notice.take_if(|(_, notice)| {
            matches!(
                notice,
                CallNotice::CaptureStarted {
                    capture: Capture::Recording | Capture::Both,
                    ..
                }
            )
        });
    }

    /// Forget the notice of a **Call** that ended.
    pub(crate) fn forget_call_notice(&mut self, account_id: &AccountId) {
        self.call_notice
            .take_if(|(noted_in, _)| noted_in == account_id);
    }

    fn call_tile_name(&self, participant_id: &str) -> Option<String> {
        self.call
            .call_media_override
            .as_ref()?
            .tiles
            .iter()
            .map(|tile| &tile.participant)
            .find(|participant| participant.id == participant_id)
            .map(|participant| participant.display_name.clone())
            .filter(|name| !name.is_empty())
    }
}

#[cfg(test)]
#[path = "call_notice_tests.rs"]
pub(super) mod tests;
