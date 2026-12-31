//! Who in a **Call** or its **Lobby** is external, a guest, or not verified.

use super::*;
use xbabel_core::ParticipantOrigin;

impl HubController {
    /// Keep what the **Provider** learned. It says it once, so it outlives the **Call**.
    pub(crate) fn note_participant_origins(
        &mut self,
        account_id: AccountId,
        origins: Vec<(String, ParticipantOrigin)>,
    ) {
        let known = self.participant_origins.entry(account_id).or_default();
        known.extend(origins);
    }

    /// The mark behind the name of `participant_id` in the live **Call**.
    pub(crate) fn participant_origin_mark(&self, participant_id: &str) -> Option<&'static str> {
        let known = self.participant_origins.get(self.active_call_account()?)?;
        self.call_origin_mark(*known.get(participant_id)?)
    }
}

#[cfg(test)]
#[path = "call_origins_tests.rs"]
mod tests;
