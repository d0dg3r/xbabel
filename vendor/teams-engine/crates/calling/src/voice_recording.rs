//! Records a voice message from the microphone of the calls, straight into the file that is sent.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::devices::DeviceChoice;
use crate::pcm::{Downmix, SampleQueue, i16_to_f32};
use crate::voice_file::VoiceFile;

pub use crate::voice_file::RATE;

/// Longer ones are cut here, what was said until then stays.
pub const LONGEST: Duration = Duration::from_secs(10 * 60);
const IDLE: Duration = Duration::from_millis(5);
/// A microphone that gives nothing for this long is not there or not allowed.
const SILENT_START: Duration = Duration::from_secs(4);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceClip {
    pub bytes: Vec<u8>,
    pub seconds: u32,
}

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    ended: AtomicBool,
    samples: AtomicU64,
    /// The loudest sample of the last frame.
    peak: AtomicU16,
}

/// Dropped without [`VoiceRecording::finish`], the microphone stops and nothing is kept.
pub struct VoiceRecording {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<Result<VoiceClip, String>>>,
}

impl VoiceRecording {
    pub fn start(microphone: DeviceChoice) -> VoiceRecording {
        VoiceRecording::run(move |shared| {
            let queue = SampleQueue::default();
            // Kept on this thread: the stream of the microphone must not move.
            let _capture = crate::sound_capture::start_microphone(
                &microphone,
                None,
                queue.clone(),
                Downmix::Speech,
            )
            .map_err(|error| error.to_string())?;
            record(shared, || Ok(queue.next_frame()))
        })
    }

    /// Records nothing from anywhere, at the pace of a real one. For the demo.
    pub fn silence() -> VoiceRecording {
        VoiceRecording::run(|shared| {
            let started = Instant::now();
            let mut given = Duration::ZERO;
            record(shared, move || {
                Ok((given < started.elapsed()).then(|| {
                    given += Duration::from_millis(10);
                    vec![0; crate::audio::FRAME_SAMPLES]
                }))
            })
        })
    }

    /// Records from a source of the caller, mono at [`RATE`]. `next` does not wait: it gives `None`
    /// while nothing new is there. Its error ends the recording, and what was said until then stays.
    pub fn from_source(
        next: impl FnMut() -> Result<Option<Vec<i16>>, String> + Send + 'static,
    ) -> VoiceRecording {
        VoiceRecording::run(move |shared| record(shared, next))
    }

    fn run(
        work: impl FnOnce(&Shared) -> Result<VoiceClip, String> + Send + 'static,
    ) -> VoiceRecording {
        let shared = Arc::new(Shared::default());
        let state = shared.clone();
        let worker = std::thread::spawn(move || {
            let clip = work(&state);
            state.ended.store(true, Ordering::SeqCst);
            clip
        });
        VoiceRecording {
            shared,
            worker: Some(worker),
        }
    }

    pub fn elapsed(&self) -> Duration {
        let samples = self.shared.samples.load(Ordering::SeqCst);
        Duration::from_millis(samples * 1000 / u64::from(RATE))
    }

    /// How loud the last frame was, from 0 to 1.
    pub fn level(&self) -> f32 {
        let peak = self.shared.peak.load(Ordering::SeqCst);
        (f32::from(peak) / f32::from(i16::MAX)).min(1.)
    }

    /// It ended by itself: the longest time is over or the microphone failed. `finish` tells which.
    pub fn ended(&self) -> bool {
        self.shared.ended.load(Ordering::SeqCst)
    }

    /// Waits a moment for the end of the file, so not for the UI thread.
    pub fn finish(mut self) -> Result<VoiceClip, String> {
        self.shared.stop.store(true, Ordering::SeqCst);
        match self.worker.take().map(JoinHandle::join) {
            Some(Ok(clip)) => clip,
            _ => Err("the recording stopped unexpectedly".to_owned()),
        }
    }
}

impl Drop for VoiceRecording {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
    }
}

fn record(
    shared: &Shared,
    mut next: impl FnMut() -> Result<Option<Vec<i16>>, String>,
) -> Result<VoiceClip, String> {
    let mut file = VoiceFile::new();
    let mut samples = 0u64;
    let longest = LONGEST.as_secs() * u64::from(RATE);
    let started = Instant::now();
    loop {
        // Read before the stop, so the last word is in it.
        let mut stop = shared.stop.load(Ordering::SeqCst);
        loop {
            let frame = match next() {
                Ok(Some(frame)) => frame,
                Ok(None) => break,
                Err(error) if samples == 0 => return Err(error),
                Err(_) => {
                    stop = true;
                    break;
                }
            };
            file.push(&i16_to_f32(&frame))?;
            samples += frame.len() as u64;
            let peak = frame.iter().map(|sample| sample.unsigned_abs()).max();
            shared
                .peak
                .store(peak.unwrap_or_default(), Ordering::SeqCst);
            shared.samples.store(samples, Ordering::SeqCst);
            if samples >= longest {
                break;
            }
        }
        if stop || samples >= longest {
            break;
        }
        if samples == 0 && started.elapsed() > SILENT_START {
            return Err("the microphone gives no sound".to_owned());
        }
        std::thread::sleep(IDLE);
    }
    if samples == 0 {
        return Err("nothing was recorded".to_owned());
    }
    Ok(VoiceClip {
        bytes: file.finish(),
        // Teams shows a length of zero as nothing.
        seconds: (samples.div_ceil(u64::from(RATE)) as u32).max(1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::FRAME_SAMPLES;

    fn speaking(frames: usize) -> VoiceRecording {
        let mut left = frames;
        VoiceRecording::run(move |shared| {
            record(shared, move || {
                Ok(left.checked_sub(1).map(|rest| {
                    left = rest;
                    vec![1000; FRAME_SAMPLES]
                }))
            })
        })
    }

    fn wait(what: impl Fn() -> bool) {
        let started = Instant::now();
        while !what() {
            assert!(started.elapsed() < Duration::from_secs(20), "took too long");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn a_recording_becomes_an_mp4_with_its_length() {
        let recording = speaking(150);
        wait(|| recording.elapsed() == Duration::from_millis(1500));
        assert!(!recording.ended());
        let clip = recording.finish().unwrap();
        assert_eq!((clip.seconds, &clip.bytes[4..8]), (2, &b"ftyp"[..]));
    }

    #[test]
    fn a_source_of_the_caller_is_recorded_with_its_level() {
        let (give, given) = std::sync::mpsc::channel::<Vec<i16>>();
        let recording = VoiceRecording::from_source(move || Ok(given.try_recv().ok()));
        assert_eq!(recording.level(), 0.);
        for (sample, level, millis) in [(i16::MIN, 1., 10), (0, 0., 20)] {
            give.send(vec![sample; FRAME_SAMPLES]).unwrap();
            wait(|| recording.elapsed() == Duration::from_millis(millis));
            assert_eq!(recording.level(), level);
        }
        assert!(recording.finish().is_ok());
    }

    #[test]
    fn a_source_that_breaks_ends_the_recording_and_keeps_what_was_said() {
        for (frames, kept) in [(0, false), (100, true)] {
            let mut left = frames;
            let recording = VoiceRecording::from_source(move || match left {
                0 => Err("unplugged".to_owned()),
                _ => {
                    left -= 1;
                    Ok(Some(vec![1000; FRAME_SAMPLES]))
                }
            });
            wait(|| recording.ended());
            assert_eq!(
                recording.finish().map(|clip| clip.seconds).ok(),
                kept.then_some(1)
            );
        }
    }

    #[test]
    fn a_stop_before_the_first_sound_sends_nothing() {
        assert!(speaking(0).finish().is_err());
    }

    #[test]
    fn a_very_long_recording_ends_by_itself_and_is_kept() {
        let recording = speaking(usize::MAX);
        wait(|| recording.ended());
        assert_eq!(recording.finish().unwrap().seconds, 600);
    }
}
