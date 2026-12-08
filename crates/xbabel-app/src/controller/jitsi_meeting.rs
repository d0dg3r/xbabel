//! A Jitsi meeting joined natively as a **Call** (ADR-0031). The Jitsi `CallProvider`
//! lives under a reserved, Hub-owned `AccountId` that is not an **Account** in **Settings**.

use super::*;

/// The reserved, Hub-owned `AccountId` of the Jitsi `CallProvider`.
pub fn jitsi_hub_account_id() -> AccountId {
    AccountId("hub:jitsi".into())
}

impl HubController {
    /// The Jitsi `CallProvider` is attached, so a Jitsi link joins as a **Call**.
    pub(crate) fn jitsi_call_ready(&self) -> bool {
        let account_id = jitsi_hub_account_id();
        self.call_providers
            .iter()
            .any(|provider| provider.account_id() == &account_id)
    }

    /// Jitsi meeting → native **Call** via `CallProvider::join_meeting`.
    pub(crate) fn join_jitsi_meeting_as_call(
        &mut self,
        meeting_url: &str,
    ) -> Result<(), ProviderError> {
        if self.active_call_media() {
            return Err(ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Aktiver Call blockiert den MeetingStage-Join",
                InterfaceLanguage::English => "An active Call blocks joining the MeetingStage",
            }));
        }
        let account_id = jitsi_hub_account_id();
        self.join_meeting_as_call(&account_id, meeting_url)
    }

    /// Apply what the Jitsi `CallProvider` reported since the last poll.
    pub fn poll_jitsi_call_events(&mut self) {
        let account_id = jitsi_hub_account_id();
        let Some(provider) = self
            .call_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return;
        };
        for event in provider.drain_call_events() {
            self.apply_call_event(account_id.clone(), event);
        }
    }

    /// The native **Call** was refused: end it and open the same meeting in the **MeetingStage**.
    pub(crate) fn fall_back_to_meeting_stage(
        &mut self,
        account_id: &AccountId,
        refusal: &xbabel_core::MeetingRefusal,
    ) {
        self.end_call(account_id);
        let Some(stage) = self.jitsi_fallback.take() else {
            return;
        };
        let opened =
            self.stage
                .open_stage_in_context(&stage.account_id, stage.context, &stage.link, None);
        self.meeting_notice = Some(match opened {
            Ok(()) => {
                self.active_stage = Some(stage);
                self.meeting_fallback_notice(refusal)
            }
            // The **MeetingStage** stays inactive; the shell shows why.
            Err(err) => err.message,
        });
    }

    /// The fallback notice for the shell, once.
    pub fn take_meeting_notice(&mut self) -> Option<String> {
        self.meeting_notice.take()
    }
}
