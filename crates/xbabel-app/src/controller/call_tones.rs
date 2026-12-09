//! The **Hub** call-sound model (ADR-0034): which sound plays for a **Call**, on which speaker.
//! The **Hub** renders the PCM. The computer seam from ADR-0029 plays it and stops it.

use super::*;

/// The one sound the **Hub** plays for a **Call**. Only one plays at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallSound {
    /// The incoming **Ringtone**. It repeats while the **Call** rings.
    Ringtone,
    /// The CEPT ringback while the other side of an outgoing **Call** rings.
    Ringback,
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
    /// `true` loops the cycle until the **Hub** asks to stop.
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
        }
    }

    fn repeats(self) -> bool {
        match self {
            Self::Ringtone | Self::Ringback => true,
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
    fn wanted_call_sound(&self) -> Option<(CallSound, xbabel_core::DeviceChoice)> {
        let sound = if self.ringtone_allowed() {
            CallSound::Ringtone
        } else if self.remote_rings() {
            CallSound::Ringback
        } else {
            return None;
        };
        Some((sound, self.hub_call_devices().speaker))
    }

    /// The other side of an outgoing **Call** rings and the **Call** has not connected yet.
    /// A **CallTone** reports on a **Call** the user chose, so neither the notification sound
    /// switch nor **QuietHours** silence it (ADR-0034).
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
        let wanted = self.wanted_call_sound();
        if wanted == self.playing_call_sound || self.computer_call_devices.is_none() {
            return;
        }
        // ADR-0029: a **DeviceCheck** lets go of its devices before a **Call** sound takes the speaker.
        if wanted.is_some() && self.device_check_running {
            self.stop_device_check();
        }
        let Some(source) = self.computer_call_devices.as_mut() else {
            return;
        };
        if self.playing_call_sound.take().is_some() {
            source.stop_call_sound();
        }
        if let Some((sound, speaker)) = wanted {
            source.play_call_sound(&CallSoundPlayback {
                sound,
                speaker: speaker.clone(),
                samples: sound.render(),
                repeats: sound.repeats(),
            });
            self.playing_call_sound = Some((sound, speaker));
        }
    }
}

#[cfg(test)]
mod tests;
