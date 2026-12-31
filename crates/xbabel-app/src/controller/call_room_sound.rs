//! «Ton des Raums»: a room with its own meeting device. This computer joins muted and plays
//! nothing, so nothing echoes. It holds for one **Call** (hub-upstream-ui-ports 35).

use super::*;

/// Whose microphone and speaker a meeting is joined with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MeetingSound {
    #[default]
    Computer,
    Room,
}

/// The line on the media stage while the sound comes from the room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSoundView {
    pub account_id: AccountId,
    pub text: &'static str,
    pub use_computer_label: &'static str,
}

impl HubController {
    /// Whether joining this event can leave the sound to the room: its first link is a Teams
    /// meeting that an **Account** here joins as a **Call**.
    pub fn event_offers_room_sound(&self, event: &UnifiedEvent) -> bool {
        let Some(link) = event.meeting_links.first() else {
            return false;
        };
        let context = self.resolve_event_context(event);
        let account_id = self.resolve_stage_account(event, link.platform, context);
        self.joins_teams_org_as_call(link.platform, &account_id)
    }

    /// Whether some **Account** here joins a Teams meeting as a **Call**.
    pub fn meeting_link_offers_room_sound(&self) -> bool {
        let mut accounts = self.config.accounts.iter();
        accounts.any(|account| self.joins_teams_org_as_call(MeetingPlatform::Teams, &account.id))
    }

    /// Keep that the **Call** of `account_id` leaves the sound to the room.
    pub(in crate::controller) fn note_room_sound(&mut self, account_id: &AccountId) {
        self.call_volume = Some(CallVolume {
            account_id: account_id.clone(),
            percent: 0,
            audible: FULL_VOLUME,
            from_room: true,
        });
        self.call.call_muted = true;
    }

    pub(in crate::controller) fn has_room_sound(&self, account_id: &AccountId) -> bool {
        self.volume_of_call(account_id)
            .is_some_and(|volume| volume.from_room)
    }

    /// The line and the way back to this computer.
    pub fn room_sound_view(&self) -> Option<RoomSoundView> {
        let account_id = self.active_call_account()?;
        self.has_room_sound(account_id).then(|| RoomSoundView {
            account_id: account_id.clone(),
            text: self.call_room_sound_line(),
            use_computer_label: self.call_use_computer_sound_label(),
        })
    }

    /// The **Call** plays on this computer from now on. The microphone stays muted until the
    /// user opens it.
    pub fn use_computer_sound(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        if !self.has_room_sound(account_id) {
            return Ok(());
        }
        self.call_provider_mut(account_id)?
            .dispatch_call_command(xbabel_core::CallCommand::SetRoomSound(false))?;
        self.forget_call_volume(account_id);
        Ok(())
    }
}

#[cfg(test)]
#[path = "call_room_sound_tests.rs"]
mod tests;
