//! The **Hub** call-sound model (ADR-0035): which sound plays for a **Call**, on which speaker.
//! The **Hub** renders the PCM. The computer seam from ADR-0029 plays it and stops it.

use super::*;

/// The one sound the **Hub** plays for a **Call**. Only one plays at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallSound {
    /// The incoming **Ringtone**. It repeats while the **Call** rings.
    Ringtone,
    /// The CEPT ringback while the other side of an outgoing **Call** rings.
    Ringback,
    /// The CEPT busy tone after an outgoing **Call** that never connected was declined,
    /// not answered, could not reach the other side, or failed. It plays three cycles once.
    BusyTone,
    /// Three short 425 Hz pips after a connected **Call** ended, whoever hung up.
    EndTone,
}

/// What the call-sound model remembers between two looks at the **Call**.
#[derive(Debug, Default)]
pub(crate) struct CallSounds {
    /// The sound the computer is playing, and on which speaker.
    playing: Option<(CallSound, xbabel_core::DeviceChoice)>,
    /// The **Call** banner at the last look. How far the **Call** got decides the sound after it.
    last_banner: Option<CallBanner>,
    /// How the **Provider** said the **Call** ended.
    end_kind: Option<xbabel_core::CallEndKind>,
    /// The speaker the user switched to during the **Call**. The saved one stays as it was.
    switched_speaker: Option<xbabel_core::DeviceChoice>,
    /// The sound after the last **Call**. It plays once and is over when the next **Call** starts.
    after_call: Option<(CallSound, xbabel_core::DeviceChoice)>,
}

/// Sample rate of every sound the **Hub** renders: mono, signed 16-bit.
pub const CALL_SOUND_RATE: u32 = 48_000;

/// A **Hub**-rendered sound the computer plays on a speaker until it is stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallSoundPlayback {
    pub sound: CallSound,
    pub speaker: xbabel_core::DeviceChoice,
    /// One cycle of mono signed 16-bit PCM at [`CALL_SOUND_RATE`].
    pub samples: Vec<i16>,
    /// `true` loops the cycle until the **Hub** asks to stop. `false` plays it once.
    pub repeats: bool,
}

/// Fixed, moderate level: a quarter of full scale.
const LEVEL: f32 = 0.25 * i16::MAX as f32;

impl CallSound {
    /// One cycle of this sound. The **Ringtone** is a 784/988 Hz trill for 1 s, then 2 s quiet,
    /// so it never sounds like the 425 Hz CEPT ringback.
    fn render(self) -> Vec<i16> {
        match self {
            Self::Ringtone => {
                let rate = CALL_SOUND_RATE as f32;
                let burst = CALL_SOUND_RATE as usize;
                let quiet = 2 * CALL_SOUND_RATE as usize;
                let step = (CALL_SOUND_RATE / 20) as usize;
                let fade = (CALL_SOUND_RATE / 100) as usize;
                let mut phase = 0.0_f32;
                let mut samples = Vec::with_capacity(burst + quiet);
                for index in 0..burst {
                    let frequency = if (index / step).is_multiple_of(2) {
                        784.0
                    } else {
                        988.0
                    };
                    phase =
                        (phase + std::f32::consts::TAU * frequency / rate) % std::f32::consts::TAU;
                    // Ramp in and out so the burst does not click.
                    let ramp = (index.min(burst - 1 - index) as f32 / fade as f32).min(1.0);
                    samples.push((phase.sin() * LEVEL * ramp) as i16);
                }
                samples.resize(burst + quiet, 0);
                samples
            }
            // CEPT: 425 Hz, 1 s on, 4 s off.
            Self::Ringback => cept_cycle(CALL_SOUND_RATE as usize, 4 * CALL_SOUND_RATE as usize),
            // CEPT: 425 Hz, 0.5 s on, 0.5 s off, three cycles.
            Self::BusyTone => {
                let half = (CALL_SOUND_RATE / 2) as usize;
                cept_cycle(half, half).repeat(3)
            }
            // Three pips: 425 Hz, 0.15 s on, 0.15 s off.
            Self::EndTone => {
                let pip = (CALL_SOUND_RATE / 20 * 3) as usize;
                cept_cycle(pip, pip).repeat(3)
            }
        }
    }

    fn repeats(self) -> bool {
        match self {
            Self::Ringtone | Self::Ringback => true,
            Self::BusyTone | Self::EndTone => false,
        }
    }
}

/// One CEPT cycle: `on` samples of 425 Hz with soft edges, then `off` samples of quiet.
fn cept_cycle(on: usize, off: usize) -> Vec<i16> {
    let step = std::f32::consts::TAU * 425.0 / CALL_SOUND_RATE as f32;
    let fade = (CALL_SOUND_RATE / 100) as usize;
    let mut samples: Vec<i16> = (0..on)
        .map(|index| {
            // Ramp in and out so the tone does not click.
            let ramp = (index.min(on - 1 - index) as f32 / fade as f32).min(1.0);
            ((index as f32 * step).sin() * LEVEL * ramp) as i16
        })
        .collect();
    samples.resize(on + off, 0);
    samples
}

impl HubController {
    /// The sound the **Call** wants now and its speaker, or none.
    /// A **Call** that just ended leaves the sound after it; a new **Call** ends that sound.
    fn wanted_call_sound(&mut self) -> Option<(CallSound, xbabel_core::DeviceChoice)> {
        let banner = self.call.call_banner.clone();
        let before = std::mem::replace(&mut self.call_sounds.last_banner, banner.clone());
        match (before, banner) {
            (before, Some(now)) => {
                self.call_sounds.after_call = None;
                if before.is_some_and(|before| Self::another_call(&before, &now)) {
                    self.call_sounds.end_kind = None;
                    self.call_sounds.switched_speaker = None;
                }
            }
            (Some(CallBanner { state: reached, .. }), None) => {
                let end_kind = self.call_sounds.end_kind.take();
                let speaker = self.call_speaker();
                self.call_sounds.switched_speaker = None;
                self.call_sounds.after_call =
                    Self::sound_after_call(reached, end_kind).map(|sound| (sound, speaker));
            }
            (None, None) => {}
        }
        if self.page_plays_ringing() {
            None
        } else if self.ringtone_allowed() {
            // An incoming **Call** has no speaker chosen during it yet.
            Some((CallSound::Ringtone, self.hub_call_devices().speaker))
        } else if self.remote_rings() {
            Some((CallSound::Ringback, self.call_speaker()))
        } else {
            self.call_sounds.after_call.clone()
        }
    }

    /// The banner moved from one **Call** to another without a gap, for example to an offer
    /// that rings on a busy **Account**. What the model remembers about a **Call** stays with it.
    fn another_call(before: &CallBanner, now: &CallBanner) -> bool {
        before.account_id != now.account_id
            || (before.state != now.state
                && matches!(now.state, CallState::RingingIncoming | CallState::Dialing))
    }

    /// The sound after a **Call** that got as far as `reached` and ended with `end_kind`.
    fn sound_after_call(
        reached: CallState,
        end_kind: Option<xbabel_core::CallEndKind>,
    ) -> Option<CallSound> {
        use xbabel_core::CallEndKind::{Declined, NoAnswer, Other, Unavailable};
        match (reached, end_kind) {
            // `Other` covers a **Call** that failed before it connected.
            (CallState::Dialing, Some(Declined | NoAnswer | Unavailable | Other)) => {
                Some(CallSound::BusyTone)
            }
            // Whoever hung up and whyever it dropped. A hang-up in the **Hub** ends the **Call**
            // before any end kind arrives.
            (CallState::Connected, _) => Some(CallSound::EndTone),
            _ => None,
        }
    }

    /// A **CallTone** plays on the speaker the user switched to during the **Call**, also before
    /// it connects, otherwise on the saved **HubCallDevices** speaker (ADR-0035).
    fn call_speaker(&self) -> xbabel_core::DeviceChoice {
        self.call_sounds
            .switched_speaker
            .clone()
            .unwrap_or_else(|| self.hub_call_devices().speaker)
    }

    /// The user switched the speaker of the running **Call**. A sound that plays moves with it.
    pub(super) fn note_call_speaker(&mut self, speaker: xbabel_core::DeviceChoice) {
        if self.call.call_banner.is_some() {
            self.call_sounds.switched_speaker = Some(speaker);
            self.sync_call_sound();
        }
    }

    /// The **Provider** said how the **Call** ends. A stray end kind without a **Call** is ignored.
    pub(super) fn note_call_end_kind(&mut self, kind: xbabel_core::CallEndKind) {
        if self.call.call_banner.is_some() {
            self.call_sounds.end_kind = Some(kind);
        }
    }

    /// The page of a Teams Personal **Account** plays its own **Ringtone** (live check
    /// 2026-12-09), and the ringback of a **Call** it placed itself (live probe 2026-12-10). So
    /// the **Hub** stays quiet and the user never hears two at once. No page rings for a **Call**
    /// the engine placed.
    fn page_plays_ringing(&self) -> bool {
        let Some(banner) = self.call.call_banner.as_ref() else {
            return false;
        };
        match banner.state {
            CallState::RingingIncoming => {
                self.provider_of_account(&banner.account_id) == ProviderKind::TeamsPersonal
            }
            CallState::Dialing => self.call_providers.iter().any(|provider| {
                provider.account_id() == &banner.account_id && provider.page_plays_ringback()
            }),
            _ => false,
        }
    }

    /// The other side of an outgoing **Call** rings and the **Call** has not connected yet.
    /// A **CallTone** reports on a **Call** the user chose, so neither the notification sound
    /// switch nor **QuietHours** silence it (ADR-0035).
    fn remote_rings(&self) -> bool {
        self.call
            .call_banner
            .as_ref()
            .is_some_and(|banner| banner.state == CallState::Dialing)
            && self.call.outgoing_call_progress == Some(xbabel_core::CallProgress::Ringing)
    }

    /// An incoming **Call** rings, the **Hub** notification sound is on, and **QuietHours**
    /// for the ringing **Account**'s **Context** do not apply (telephony-live 02).
    fn ringtone_allowed(&self) -> bool {
        let Some(banner) = self.call.call_banner.as_ref() else {
            return false;
        };
        if banner.state != CallState::RingingIncoming || !self.hub_notification_sound() {
            return false;
        }
        let Some(hour) = self.ringing_local_hour else {
            return false;
        };
        let context = self
            .config
            .accounts
            .iter()
            .find(|account| account.id == banner.account_id)
            .map(|account| account.context)
            .unwrap_or(ContextKind::Work);
        self.quiet_allows(context, hour)
    }

    /// Asks the computer to play the wanted sound. A new sound replaces the one before.
    pub(super) fn sync_call_sound(&mut self) {
        let rings = self
            .call_banner()
            .is_some_and(|banner| banner.state == CallState::RingingIncoming);
        if self.device_check_camera_kept && !rings {
            self.stop_device_check();
        }
        let wanted = self.wanted_call_sound();
        if wanted == self.call_sounds.playing || self.computer_call_devices.is_none() {
            return;
        }
        // ADR-0029: a **DeviceCheck** lets go of its devices before a **Call** sound takes the speaker.
        if wanted.is_some() && rings {
            self.end_device_check_for_ring();
        } else if wanted.is_some() && self.device_check_running {
            self.stop_device_check();
        }
        let Some(source) = self.computer_call_devices.as_mut() else {
            return;
        };
        if self.call_sounds.playing.take().is_some() {
            source.stop_call_sound();
        }
        if let Some((sound, speaker)) = wanted {
            source.play_call_sound(&CallSoundPlayback {
                sound,
                speaker: speaker.clone(),
                samples: sound.render(),
                repeats: sound.repeats(),
            });
            self.call_sounds.playing = Some((sound, speaker));
        }
    }
}

#[cfg(test)]
mod tests;
