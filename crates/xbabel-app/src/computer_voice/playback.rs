//! Plays one recording with pause and seek. Reading the file and feeding the speaker run on a
//! thread of their own.

use std::io::{Cursor, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::controller::voice_message::VoicePlayback;

/// What is written to the speaker at once.
const PIECES_PER_SECOND: usize = 20;
const IDLE: Duration = Duration::from_millis(20);
/// No voice message of Teams is longer; it bounds the memory of the decoded sound.
const LONGEST_SECONDS: usize = 30 * 60;
const UNCHANGED: usize = usize::MAX;
/// The smallest pipe Linux gives. A full one would hold over half a second, and the place on
/// the track would run ahead of the sound.
const PIPE_BYTES: libc::c_int = 4096;

/// One channel of decoded sound.
pub(super) struct Sound {
    pub(super) rate: u32,
    pub(super) samples: Vec<i16>,
}

impl Sound {
    /// `file` is the whole file, usually AAC in an MP4.
    pub(super) fn decode(file: Arc<[u8]>) -> Result<Sound, String> {
        let refused = |error: Error| error.to_string();
        let source = MediaSourceStream::new(Box::new(Cursor::new(file)), Default::default());
        let options = (FormatOptions::default(), MetadataOptions::default());
        let mut format = symphonia::default::get_probe()
            .format(&Hint::new(), source, &options.0, &options.1)
            .map_err(refused)?
            .format;
        let track = format.default_track().ok_or("no sound in the file")?;
        let track_id = track.id;
        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(refused)?;
        let mut sound = Sound {
            rate: 0,
            samples: Vec::new(),
        };
        // The end of the file comes as an error too.
        while let Ok(packet) = format.next_packet() {
            if packet.track_id() != track_id {
                continue;
            }
            let decoded = match decoder.decode(&packet) {
                Ok(decoded) => decoded,
                Err(Error::DecodeError(_)) => continue,
                Err(error) => return Err(refused(error)),
            };
            let spec = *decoded.spec();
            let mut samples = SampleBuffer::<i16>::new(decoded.capacity() as u64, spec);
            samples.copy_interleaved_ref(decoded);
            sound.rate = spec.rate;
            let channels = spec.channels.count().max(1);
            let mono = samples.samples().chunks_exact(channels).map(|frame| {
                let sum: i32 = frame.iter().map(|sample| i32::from(*sample)).sum();
                (sum / channels as i32) as i16
            });
            sound.samples.extend(mono);
            if sound.samples.len() > sound.rate as usize * LONGEST_SECONDS {
                break;
            }
        }
        if sound.samples.is_empty() || sound.rate == 0 {
            return Err("the recording is empty".to_owned());
        }
        Ok(sound)
    }

    fn sample_at(&self, time: Duration) -> usize {
        sample_at(self.rate, time).min(self.samples.len())
    }
}

fn sample_at(rate: u32, time: Duration) -> usize {
    (time.as_secs_f64() * f64::from(rate)) as usize
}

/// Shared by the window and the thread that plays.
#[derive(Default)]
struct Control {
    paused: AtomicBool,
    stopped: AtomicBool,
    ended: AtomicBool,
    failed: AtomicBool,
    /// 0 until the file is read.
    rate: AtomicU32,
    length: AtomicUsize,
    position: AtomicUsize,
    jump: AtomicUsize,
    speaker: Mutex<Option<Child>>,
    /// The speaker was closed on purpose: a pause, or the end of the player.
    closed: AtomicBool,
}

impl Control {
    /// Also ends a write that waits for a speaker nobody reads.
    fn close_speaker(&self) {
        let mut speaker = self.speaker.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(mut child) = speaker.take() {
            self.closed.store(true, Ordering::SeqCst);
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn open_speaker(&self, mut command: Command) -> Result<ChildStdin, String> {
        command.stdin(Stdio::piped()).stdout(Stdio::null());
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        let pipe = child.stdin.take().ok_or("no pipe to the speaker")?;
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd;
            // SAFETY: `pipe` is open here; the call changes only its size. A refusal keeps it.
            unsafe { libc::fcntl(pipe.as_raw_fd(), libc::F_SETPIPE_SZ, PIPE_BYTES) };
        }
        self.closed.store(false, Ordering::SeqCst);
        *self.speaker.lock().unwrap_or_else(PoisonError::into_inner) = Some(child);
        Ok(pipe)
    }

    /// The program plays what it still holds and ends by itself.
    fn drain_speaker(&self) {
        while !self.stopped.load(Ordering::SeqCst) && !self.paused.load(Ordering::SeqCst) {
            let mut speaker = self.speaker.lock().unwrap_or_else(PoisonError::into_inner);
            let over = speaker
                .as_mut()
                .is_none_or(|child| !matches!(child.try_wait(), Ok(None)));
            if over {
                *speaker = None;
                return;
            }
            drop(speaker);
            std::thread::sleep(IDLE);
        }
    }

    fn time_at(&self, sample: usize) -> Duration {
        match self.rate.load(Ordering::SeqCst) {
            0 => Duration::ZERO,
            rate => Duration::from_secs_f64(sample as f64 / f64::from(rate)),
        }
    }
}

/// Stops when it is dropped.
pub(super) struct Playback(Arc<Control>);

impl Playback {
    /// `speaker` gives the program that plays one channel of this rate from its input.
    pub(super) fn start(
        file: Arc<[u8]>,
        from: Duration,
        speaker: impl Fn(u32) -> Command + Send + 'static,
    ) -> Playback {
        Playback::start_with(move || Sound::decode(file), from, speaker)
    }

    pub(super) fn start_with(
        read: impl FnOnce() -> Result<Sound, String> + Send + 'static,
        from: Duration,
        speaker: impl Fn(u32) -> Command + Send + 'static,
    ) -> Playback {
        let control = Arc::new(Control {
            jump: AtomicUsize::new(UNCHANGED),
            ..Control::default()
        });
        let state = Arc::clone(&control);
        std::thread::spawn(move || {
            // A decoder that panics on a crafted file refuses it.
            let played = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                play(&state, &read()?, from, speaker)
            }));
            if !matches!(played, Ok(Ok(()))) {
                state.failed.store(true, Ordering::SeqCst);
            }
            state.ended.store(true, Ordering::SeqCst);
        });
        Playback(control)
    }
}

fn play(
    control: &Control,
    sound: &Sound,
    from: Duration,
    speaker: impl Fn(u32) -> Command,
) -> Result<(), String> {
    let piece = (sound.rate as usize / PIECES_PER_SECOND).max(1);
    let mut at = sound.sample_at(from);
    control.position.store(at, Ordering::SeqCst);
    control.length.store(sound.samples.len(), Ordering::SeqCst);
    // The rate last: with it the length is known.
    control.rate.store(sound.rate, Ordering::SeqCst);
    let mut pipe: Option<ChildStdin> = None;
    while !control.stopped.load(Ordering::SeqCst) {
        let jump = control.jump.swap(UNCHANGED, Ordering::SeqCst);
        if jump != UNCHANGED {
            at = jump.min(sound.samples.len());
        }
        if control.paused.load(Ordering::SeqCst) {
            // Without a speaker nothing else on this computer waits for this player.
            pipe = None;
            control.close_speaker();
            std::thread::sleep(IDLE);
            continue;
        }
        if at >= sound.samples.len() {
            drop(pipe.take());
            control.drain_speaker();
            // A pause or a jump in the last moment goes on from there.
            let moved = control.jump.load(Ordering::SeqCst) != UNCHANGED;
            if moved || control.paused.load(Ordering::SeqCst) {
                continue;
            }
            return Ok(());
        }
        let open = match &mut pipe {
            Some(open) => open,
            None => pipe.insert(control.open_speaker(speaker(sound.rate))?),
        };
        let end = (at + piece).min(sound.samples.len());
        let samples = sound.samples[at..end].iter();
        let bytes: Vec<u8> = samples.flat_map(|sample| sample.to_le_bytes()).collect();
        if let Err(error) = open.write_all(&bytes) {
            pipe = None;
            if control.closed.swap(false, Ordering::SeqCst) {
                continue;
            }
            return Err(error.to_string());
        }
        at = end;
        if control.jump.load(Ordering::SeqCst) == UNCHANGED {
            control.position.store(at, Ordering::SeqCst);
        }
    }
    Ok(())
}

impl VoicePlayback for Playback {
    fn set_paused(&self, paused: bool) {
        self.0.paused.store(paused, Ordering::SeqCst);
        if paused {
            self.0.close_speaker();
        }
    }

    fn paused(&self) -> bool {
        self.0.paused.load(Ordering::SeqCst)
    }

    fn seek(&self, to: Duration) {
        let sample = sample_at(self.0.rate.load(Ordering::SeqCst), to);
        self.0.position.store(sample, Ordering::SeqCst);
        self.0.jump.store(sample, Ordering::SeqCst);
    }

    fn position(&self) -> Duration {
        self.0.time_at(self.0.position.load(Ordering::SeqCst))
    }

    fn length(&self) -> Option<Duration> {
        let known = self.0.rate.load(Ordering::SeqCst) != 0;
        known.then(|| self.0.time_at(self.0.length.load(Ordering::SeqCst)))
    }

    fn ended(&self) -> bool {
        self.0.ended.load(Ordering::SeqCst)
    }

    fn failed(&self) -> bool {
        self.0.failed.load(Ordering::SeqCst)
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        self.0.stopped.store(true, Ordering::SeqCst);
        self.0.close_speaker();
    }
}
