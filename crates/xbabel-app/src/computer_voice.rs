//! The microphone and the speaker for voice messages, both through `pw-cat`: the saved device
//! keys are PipeWire node names. The Hub start installs it; headless tests of the **Hub** use a
//! stand-in, tests here a shell in place of `pw-cat`.

mod playback;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use calling::voice_recording::{RATE, VoiceRecording};
use xbabel_core::{DeviceChoice, VoiceClip};

use crate::controller::HubController;
use crate::controller::voice_message::{VoiceComputer, VoicePlayback, VoiceTake};

/// 10 ms of the microphone, two bytes a sample.
const FRAME_BYTES: usize = RATE as usize / 100 * 2;

pub fn install_at_hub_start(hub: &mut HubController) {
    hub.install_voice_computer(Box::new(PipeWireVoice::new()));
}

/// The program that records and plays raw sound. `pw-cat` outside tests.
#[derive(Clone)]
struct SoundProgram {
    program: OsString,
    /// Arguments before the sound options. Tests put a shell script here.
    leading_args: Vec<OsString>,
}

impl SoundProgram {
    fn command(&self, direction: &str, rate: u32, device: &DeviceChoice) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.leading_args);
        command.args([direction, "--raw", "--format=s16", "--channels=1"]);
        // A short latency keeps the level and the place on the track close to what is heard.
        command.args([format!("--rate={rate}"), "--latency=40ms".into()]);
        if let DeviceChoice::Device(key) = device {
            command.arg(format!("--target={key}"));
        }
        command.arg("-").stderr(Stdio::null());
        command
    }
}

struct PipeWireVoice(SoundProgram);

impl PipeWireVoice {
    fn new() -> Self {
        Self(SoundProgram {
            program: "pw-cat".into(),
            leading_args: Vec::new(),
        })
    }
}

/// A child that ends with its owner.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl VoiceComputer for PipeWireVoice {
    fn record(&mut self, microphone: DeviceChoice) -> Box<dyn VoiceTake> {
        let command = self.0.command("--record", RATE, &microphone);
        Box::new(Take::Records(record(command)))
    }

    fn play(
        &mut self,
        recording: Arc<[u8]>,
        from: Duration,
        speaker: DeviceChoice,
    ) -> Box<dyn VoicePlayback> {
        let program = self.0.clone();
        Box::new(playback::Playback::start(recording, from, move |rate| {
            program.command("--playback", rate, &speaker)
        }))
    }
}

/// Records what `command` writes. The program ends with the recording.
fn record(mut command: Command) -> VoiceRecording {
    command.stdin(Stdio::null()).stdout(Stdio::piped());
    let started = command.spawn().map_err(|error| error.to_string());
    let mut source = started.map(|mut child| {
        let output = child.stdout.take();
        (Running(child), frames(output))
    });
    VoiceRecording::from_source(move || match &mut source {
        Ok((_program, frames)) => match frames.try_recv() {
            Ok(frame) => Ok(Some(frame)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err("the microphone closed".to_owned()),
        },
        Err(error) => Err(error.clone()),
    })
}

/// Reads frames on a thread of its own, because a read waits. It ends with the program.
fn frames(output: Option<impl Read + Send + 'static>) -> Receiver<Vec<i16>> {
    let (send, frames) = channel();
    std::thread::spawn(move || {
        let Some(mut output) = output else {
            return;
        };
        let mut bytes = [0; FRAME_BYTES];
        while output.read_exact(&mut bytes).is_ok() {
            let samples = bytes.as_chunks::<2>().0.iter();
            let frame = samples.map(|pair| i16::from_le_bytes(*pair));
            if send.send(frame.collect()).is_err() {
                return;
            }
        }
    });
    frames
}

enum Take {
    Records(VoiceRecording),
    /// The end of the file is written on a thread of its own.
    Finishes(Receiver<Result<VoiceClip, String>>),
}

impl VoiceTake for Take {
    fn elapsed(&self) -> Duration {
        match self {
            Take::Records(recording) => recording.elapsed(),
            Take::Finishes(_) => Duration::ZERO,
        }
    }

    fn level(&self) -> f32 {
        match self {
            Take::Records(recording) => recording.level(),
            Take::Finishes(_) => 0.,
        }
    }

    fn ended(&self) -> bool {
        match self {
            Take::Records(recording) => recording.ended(),
            Take::Finishes(_) => true,
        }
    }

    fn stop(&mut self) {
        if matches!(self, Take::Finishes(_)) {
            return;
        }
        let (send, file) = channel();
        if let Take::Records(recording) = std::mem::replace(self, Take::Finishes(file)) {
            std::thread::spawn(move || {
                let clip = recording.finish();
                let _ = send.send(clip.map(|clip| VoiceClip::new(clip.bytes, clip.seconds)));
            });
        }
    }

    fn clip(&mut self) -> Option<Result<VoiceClip, String>> {
        let Take::Finishes(file) = self else {
            return None;
        };
        match file.try_recv() {
            Ok(clip) => Some(clip),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("the recording broke off".to_owned())),
        }
    }
}
