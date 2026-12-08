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
}
