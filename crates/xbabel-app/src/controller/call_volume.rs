//! Volume of the live Teams Org **Call**: how loud the others are, 0 mutes the speaker.
//! The engine starts every **Call** at 100 %, so nothing is saved.

use super::*;

#[path = "call_room_sound.rs"]
pub mod room_sound;

const FULL_VOLUME: u8 = 100;
const VOLUME_STEP: u8 = 10;

/// The volume set on one **Call**, and the one the speaker comes back to after a mute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CallVolume {
    account_id: AccountId,
    percent: u8,
    audible: u8,
    /// The room has its own microphone and speaker: this computer is muted and plays nothing.
    from_room: bool,
}

/// The volume row of the **Call Cockpit**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallVolumeView {
    pub percent: u8,
    pub muted: bool,
    /// «Lautstärke» / «Volume».
    pub heading: &'static str,
    pub percent_label: String,
    pub mute_label: &'static str,
    /// «Leiser» and «Lauter»; the buttons show only «−» and «+».
    pub quieter_label: &'static str,
    pub louder_label: &'static str,
}

impl HubController {
    /// The volume of the live **Call**, if its **Provider** can change it.
    pub fn call_volume_view(&self) -> Option<CallVolumeView> {
        let account_id = self.active_call_account()?;
        let connected = self
            .call_banner()
            .is_some_and(|banner| banner.state == CallState::Connected);
        if !connected
            || self.has_room_sound(account_id)
            || self.provider_of_account(account_id) != ProviderKind::TeamsOrg
        {
            return None;
        }
        let percent = self.call_volume_percent(account_id);
        Some(CallVolumeView {
            percent,
            muted: percent == 0,
            heading: self.call_volume_heading(),
            percent_label: format!("{percent} %"),
            mute_label: self.call_speaker_mute_label(percent == 0),
            quieter_label: self.phrase("Leiser", "Quieter"),
            louder_label: self.phrase("Lauter", "Louder"),
        })
    }

    /// Set how loud the others are on `account_id`'s **Call**; 0 mutes the speaker.
    pub fn set_call_volume(
        &mut self,
        account_id: &AccountId,
        percent: u8,
    ) -> Result<(), ProviderError> {
        if self.has_room_sound(account_id) {
            return Ok(());
        }
        let percent = percent.min(FULL_VOLUME);
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::SetSpeakerVolume(percent))?;
            provider.drain_call_events()
        };
        let audible = if percent == 0 {
            self.audible_call_volume(account_id)
        } else {
            percent
        };
        self.call_volume = Some(CallVolume {
            account_id: account_id.clone(),
            percent,
            audible,
            from_room: false,
        });
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// One step louder or quieter.
    pub fn step_call_volume(
        &mut self,
        account_id: &AccountId,
        louder: bool,
    ) -> Result<(), ProviderError> {
        let now = self.call_volume_percent(account_id);
        let next = if louder {
            now.saturating_add(VOLUME_STEP)
        } else {
            now.saturating_sub(VOLUME_STEP)
        };
        self.set_call_volume(account_id, next)
    }

    /// Mute the speaker, or bring back the volume it had before.
    pub fn toggle_call_speaker(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        let next = if self.call_volume_percent(account_id) == 0 {
            self.audible_call_volume(account_id)
        } else {
            0
        };
        self.set_call_volume(account_id, next)
    }

    /// Forget the volume of a **Call** that ended.
    pub(crate) fn forget_call_volume(&mut self, account_id: &AccountId) {
        self.call_volume
            .take_if(|volume| &volume.account_id == account_id);
    }

    fn volume_of_call(&self, account_id: &AccountId) -> Option<&CallVolume> {
        self.call_volume
            .as_ref()
            .filter(|volume| &volume.account_id == account_id)
    }

    fn call_volume_percent(&self, account_id: &AccountId) -> u8 {
        self.volume_of_call(account_id)
            .map_or(FULL_VOLUME, |volume| volume.percent)
    }

    fn audible_call_volume(&self, account_id: &AccountId) -> u8 {
        self.volume_of_call(account_id)
            .map_or(FULL_VOLUME, |volume| volume.audible)
    }
}

#[cfg(test)]
#[path = "call_volume_tests.rs"]
pub(super) mod tests;
