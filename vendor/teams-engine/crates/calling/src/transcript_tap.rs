//! Capture tap for a local **Transcript** (ADR-0036).
//!
//! Copies the microphone after the mic chain, resampled to 16 kHz mono i16, into memory.
//! The tap is off until the **Hub** starts it, stops by itself at the cap, and never writes
//! to disk. A silenced tap (mute, hold) keeps the clock with zeros.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// The rate the speech model wants.
pub const TAP_SAMPLE_RATE: u32 = 16_000;
/// Four hours of 16 kHz samples, about 230 MB.
pub const TAP_CAP_SAMPLES: usize = 4 * 60 * 60 * TAP_SAMPLE_RATE as usize;

#[derive(Default)]
struct Decimator {
    rate: u32,
    seen: u64,
    written: u64,
    sum: i64,
    count: i64,
}

impl Decimator {
    /// Box-filter decimation for any input rate; a slower input holds each sample.
    fn feed(&mut self, sample: i16, rate: u32, out: &mut Vec<i16>) {
        if rate != self.rate {
            *self = Decimator {
                rate,
                ..Decimator::default()
            };
        }
        self.seen += 1;
        self.sum += i64::from(sample);
        self.count += 1;
        let due = self.seen * u64::from(TAP_SAMPLE_RATE) / u64::from(rate.max(1));
        if self.written < due {
            let value = (self.sum / self.count) as i16;
            while self.written < due {
                out.push(value);
                self.written += 1;
            }
            self.sum = 0;
            self.count = 0;
        }
    }
}

struct TapState {
    on: bool,
    silenced: bool,
    cap: usize,
    samples: Vec<i16>,
    decimator: Decimator,
}

/// One side of a **Call**, as 16 kHz mono samples in memory.
#[derive(Clone)]
pub struct TranscriptTap {
    state: Arc<Mutex<TapState>>,
}

impl Default for TranscriptTap {
    fn default() -> Self {
        TranscriptTap::with_cap(TAP_CAP_SAMPLES)
    }
}

impl TranscriptTap {
    /// A tap that stops after `cap` samples.
    pub fn with_cap(cap: usize) -> Self {
        TranscriptTap {
            state: Arc::new(Mutex::new(TapState {
                on: false,
                silenced: false,
                cap,
                samples: Vec::new(),
                decimator: Decimator::default(),
            })),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, TapState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Start copying frames.
    pub fn start(&self) {
        self.lock().on = true;
    }

    /// Stop copying frames. What was captured stays until [`TranscriptTap::take`].
    pub fn stop(&self) {
        self.lock().on = false;
    }

    /// Whether frames are copied now. A full tap is off.
    pub fn is_on(&self) -> bool {
        self.lock().on
    }

    /// Mute or hold: frames arrive as zeros, so the clock keeps running.
    pub fn set_silenced(&self, silenced: bool) {
        self.lock().silenced = silenced;
    }

    /// The samples so far. The tap is empty afterwards.
    pub fn take(&self) -> Vec<i16> {
        let mut state = self.lock();
        state.decimator = Decimator::default();
        std::mem::take(&mut state.samples)
    }

    /// One frame of `rate` Hz mono PCM. Ignored while off.
    pub fn push(&self, frame: &[i16], rate: u32) {
        let mut state = self.lock();
        if !state.on {
            return;
        }
        let silenced = state.silenced;
        let TapState {
            samples, decimator, ..
        } = &mut *state;
        for sample in frame {
            decimator.feed(if silenced { 0 } else { *sample }, rate, samples);
        }
        if state.samples.len() >= state.cap {
            let cap = state.cap;
            state.samples.truncate(cap);
            state.on = false;
        }
    }

    /// How many 16 kHz samples the tap holds now.
    pub fn len(&self) -> usize {
        self.lock().samples.len()
    }

    /// Whether the tap holds no samples.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// One frame of the remote side, on the clock of `leader` (the microphone tap): a tap that
    /// started later or missed frames is filled with silence so this frame ends where the
    /// leader is now. A tap ahead of the leader just appends.
    pub fn push_following(&self, frame: &[i16], rate: u32, leader: &TranscriptTap) {
        let leader_len = leader.len();
        {
            let mut state = self.lock();
            if !state.on {
                return;
            }
            let incoming = frame.len() * TAP_SAMPLE_RATE as usize / rate.max(1) as usize;
            let target = leader_len.saturating_sub(incoming).min(state.cap);
            if state.samples.len() < target {
                state.samples.resize(target, 0);
            }
        }
        self.push(frame, rate);
    }

    /// One frame of float PCM in the 16-bit range, as WebRTC's audio processing hands it over.
    pub fn push_float(&self, frame: &[f32], rate: u32) {
        let pcm: Vec<i16> = frame
            .iter()
            .map(|sample| sample.clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16)
            .collect();
        self.push(&pcm, rate);
    }
}

/// The microphone tap the running engine feeds. One microphone, one live **Call** at a time.
pub fn microphone_tap() -> &'static TranscriptTap {
    static TAP: OnceLock<TranscriptTap> = OnceLock::new();
    TAP.get_or_init(TranscriptTap::default)
}

/// Tests share the process-wide microphone tap. A **Call** that mutes would otherwise
/// silence a capture that another test is checking.
#[cfg(test)]
pub fn lock_microphone_tap_tests() -> std::sync::RwLockWriteGuard<'static, ()> {
    MICROPHONE_TAP_TESTS
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// For a test that silences the tap but does not read it. Many of them run at the same time.
#[cfg(test)]
pub fn share_microphone_tap_tests() -> std::sync::RwLockReadGuard<'static, ()> {
    MICROPHONE_TAP_TESTS
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
static MICROPHONE_TAP_TESTS: std::sync::RwLock<()> = std::sync::RwLock::new(());

/// The remote side of the live **Call**, on the clock of [`microphone_tap`]. The **Hub** starts
/// it only after every remote **Participant** agreed.
pub fn remote_tap() -> &'static TranscriptTap {
    static TAP: OnceLock<TranscriptTap> = OnceLock::new();
    TAP.get_or_init(TranscriptTap::default)
}

/// Which remote audio track feeds [`remote_tap`]; a newer track ends the older feed.
fn remote_feed_generation() -> &'static AtomicU64 {
    static GENERATION: AtomicU64 = AtomicU64::new(0);
    &GENERATION
}

/// Copies the remote audio track of the live **Call** into [`remote_tap`] until a newer track
/// replaces it or the track ends. Nothing is kept while the tap is off.
pub async fn feed_remote_tap(track: libwebrtc::prelude::RtcAudioTrack) {
    use futures_util::StreamExt;
    use libwebrtc::audio_stream::native::NativeAudioStream;

    let generation = remote_feed_generation().fetch_add(1, Ordering::SeqCst) + 1;
    let rate = crate::audio::SAMPLE_RATE;
    let mut stream = NativeAudioStream::new(track, rate as i32, 1);
    while let Some(frame) = stream.next().await {
        if remote_feed_generation().load(Ordering::SeqCst) != generation {
            break;
        }
        remote_tap().push_following(&frame.data, frame.sample_rate, microphone_tap());
    }
    stream.close();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_that_was_not_started_keeps_nothing() {
        let tap = TranscriptTap::default();
        tap.push(&[1000; 480], 48_000);
        assert!(tap.take().is_empty());
    }

    #[test]
    fn a_48_khz_frame_becomes_160_samples_at_16_khz() {
        let tap = TranscriptTap::default();
        tap.start();
        tap.push(&[1000; 480], 48_000);
        assert_eq!(tap.take(), vec![1000; 160]);
    }

    #[test]
    fn a_silenced_tap_keeps_the_clock_with_zeros() {
        let tap = TranscriptTap::default();
        tap.start();
        tap.set_silenced(true);
        tap.push(&[1000; 480], 48_000);
        assert_eq!(tap.take(), vec![0; 160]);
    }

    #[test]
    fn the_remote_tap_delivers_16_khz_on_the_microphone_clock() {
        let (microphone, remote) = (TranscriptTap::default(), TranscriptTap::default());
        microphone.start();
        microphone.push(&[1000; 480], 48_000);
        microphone.push(&[1000; 480], 48_000);
        remote.start();
        remote.push_following(&[500; 480], 48_000, &microphone);
        let mut expected = vec![0; 160];
        expected.extend([500; 160]);
        assert_eq!(remote.take(), expected);
    }

    #[test]
    fn a_full_tap_stops_at_its_cap() {
        let tap = TranscriptTap::with_cap(200);
        tap.start();
        tap.push(&[1000; 480], 48_000);
        tap.push(&[1000; 480], 48_000);
        tap.push(&[1000; 480], 48_000);
        assert_eq!((tap.take().len(), tap.is_on()), (200, false));
    }
}
