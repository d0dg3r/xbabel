//! The computer that lists call devices. The Hub start installs it.
//! Headless tests pass a stand-in into [`install_at_hub_start`] and do not run `pw-dump`,
//! `pw-loopback`, or a camera pipeline. A **Call** sound streams through `pw-cat`.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;

use crate::controller::{
    CALL_SOUND_RATE, CallSoundPlayback, ComputerCallDeviceList, ComputerCallDeviceSource,
    HubCallDeviceRole, HubController,
};
use xbabel_core::{AudioDevice, CameraDevice, DeviceChoice};

/// Installs the computer list the Hub reads. The source is queried when Geräte opens.
pub fn install_at_hub_start(hub: &mut HubController, source: Box<dyn ComputerCallDeviceSource>) {
    hub.install_computer_call_devices(source);
}

/// Installs PipeWire as the computer list at the Hub start.
pub fn install_pipewire_at_hub_start(hub: &mut HubController) {
    install_at_hub_start(hub, Box::new(PipeWireComputerCallDevices::new()));
}

/// The program that plays raw PCM from stdin on a speaker. `pw-cat` outside tests.
struct SoundPlayer {
    program: OsString,
    /// Arguments before the playback options. Tests put a recording shell here.
    leading_args: Vec<OsString>,
}

/// A **Call** sound that is playing: the player and the thread feeding it the PCM.
struct PlayingSound {
    player: Child,
    feeder: JoinHandle<()>,
}

/// PipeWire on Linux. `list` runs `pw-dump`. A **DeviceCheck** plays the microphone
/// through the speaker with `pw-loopback` and holds the camera open. The page picture
/// stays the Hub mirror model; this source does not draw frames.
pub struct PipeWireComputerCallDevices {
    audio: Option<Child>,
    camera: Option<Child>,
    microphone: Option<DeviceChoice>,
    speaker: Option<DeviceChoice>,
    sound_player: SoundPlayer,
    sound: Option<PlayingSound>,
}

impl PipeWireComputerCallDevices {
    pub fn new() -> Self {
        Self {
            audio: None,
            camera: None,
            microphone: None,
            speaker: None,
            sound_player: SoundPlayer {
                program: "pw-cat".into(),
                leading_args: Vec::new(),
            },
            sound: None,
        }
    }

    #[cfg(test)]
    fn with_sound_player(mut self, player: SoundPlayer) -> Self {
        self.sound_player = player;
        self
    }

    fn stop_sound(sound: &mut Option<PlayingSound>) {
        if let Some(mut playing) = sound.take() {
            let _ = playing.player.kill();
            let _ = playing.player.wait();
            // The killed player closed the pipe, so the feeder's next write fails and it returns.
            let _ = playing.feeder.join();
        }
    }

    fn stop_child(child: &mut Option<Child>) {
        if let Some(mut child) = child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn start_audio(&mut self) {
        let (Some(microphone), Some(speaker)) = (self.microphone.clone(), self.speaker.clone())
        else {
            return;
        };
        Self::stop_child(&mut self.audio);
        let mut command = Command::new("pw-loopback");
        command.arg("--name=xbabel-device-check");
        if let DeviceChoice::Device(key) = microphone {
            command.arg(format!("--capture={key}"));
        }
        if let DeviceChoice::Device(key) = speaker {
            command.arg(format!("--playback={key}"));
        }
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        self.audio = command.spawn().ok();
    }

    fn start_camera(&mut self, choice: DeviceChoice) {
        Self::stop_child(&mut self.camera);
        let mut command = Command::new("gst-launch-1.0");
        command.args(["-q", "pipewiresrc", "client-name=xbabel-device-check"]);
        if let DeviceChoice::Device(key) = choice {
            command.arg(format!("target-object={key}"));
        }
        command.args(["!", "video/x-raw", "!", "fakesink", "sync=false"]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        self.camera = command.spawn().ok();
    }
}

impl Drop for PipeWireComputerCallDevices {
    fn drop(&mut self) {
        Self::stop_child(&mut self.audio);
        Self::stop_child(&mut self.camera);
        Self::stop_sound(&mut self.sound);
    }
}

impl ComputerCallDeviceSource for PipeWireComputerCallDevices {
    fn list(&mut self) -> ComputerCallDeviceList {
        let Ok(output) = Command::new("pw-dump").output() else {
            return ComputerCallDeviceList::default();
        };
        if !output.status.success() {
            return ComputerCallDeviceList::default();
        }
        parse_pipewire_dump(&output.stdout).unwrap_or_default()
    }

    fn open_role(&mut self, role: HubCallDeviceRole, choice: DeviceChoice) {
        match role {
            HubCallDeviceRole::Microphone => {
                self.microphone = Some(choice);
                self.start_audio();
            }
            HubCallDeviceRole::Speaker => {
                self.speaker = Some(choice);
                self.start_audio();
            }
            HubCallDeviceRole::Camera => self.start_camera(choice),
        }
    }

    fn release_check(&mut self) {
        Self::stop_child(&mut self.audio);
        Self::stop_child(&mut self.camera);
        self.microphone = None;
        self.speaker = None;
    }

    /// Streams the **Hub**-rendered PCM to `pw-cat` on the given speaker key, or the default.
    /// A repeating sound is written again and again until the player is stopped.
    fn play_call_sound(&mut self, playback: &CallSoundPlayback) {
        Self::stop_sound(&mut self.sound);
        let mut command = Command::new(&self.sound_player.program);
        command.args(&self.sound_player.leading_args);
        command.args(["--playback", "--raw", "--format=s16", "--channels=1"]);
        command.arg(format!("--rate={CALL_SOUND_RATE}"));
        if let DeviceChoice::Device(key) = &playback.speaker {
            command.arg(format!("--target={key}"));
        }
        command
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let Ok(mut player) = command.spawn() else {
            return;
        };
        let Some(mut pipe) = player.stdin.take() else {
            let _ = player.kill();
            let _ = player.wait();
            return;
        };
        let pcm: Vec<u8> = playback
            .samples
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();
        let repeats = playback.repeats;
        // Dropping the pipe at the end tells a one-shot player that the sound is over.
        let feeder = std::thread::spawn(move || while pipe.write_all(&pcm).is_ok() && repeats {});
        self.sound = Some(PlayingSound { player, feeder });
    }

    fn stop_call_sound(&mut self) {
        Self::stop_sound(&mut self.sound);
    }
}

fn parse_pipewire_dump(bytes: &[u8]) -> Option<ComputerCallDeviceList> {
    let nodes = serde_json::from_slice::<Vec<serde_json::Value>>(bytes).ok()?;
    let mut list = ComputerCallDeviceList::default();
    for node in nodes {
        if node.get("type").and_then(|value| value.as_str()) != Some("PipeWire:Interface:Node") {
            continue;
        }
        let Some(props) = node
            .get("info")
            .and_then(|info| info.get("props"))
            .and_then(|props| props.as_object())
        else {
            continue;
        };
        let media = text(props, "media.class");
        let name = text(props, "node.name");
        if name.is_empty() {
            continue;
        }
        let description = text(props, "node.description");
        let label = if description.is_empty() {
            name
        } else {
            description
        };
        let index = node
            .get("id")
            .and_then(|id| id.as_u64())
            .and_then(|id| u16::try_from(id).ok())
            .unwrap_or(0);
        let device_class = text(props, "device.class");
        if is_monitor_of_output(name, media, device_class) {
            list.monitors_of_outputs.push(AudioDevice {
                index,
                key: name.to_owned(),
                name: label.to_owned(),
            });
            continue;
        }
        if is_microphone(media) {
            push_audio(&mut list.microphones, index, name, label);
        } else if is_speaker(media) {
            push_audio(&mut list.speakers, index, name, label);
        } else if is_camera(media) {
            if list.cameras.iter().any(|camera| camera.key == name) {
                continue;
            }
            list.cameras.push(CameraDevice {
                key: name.to_owned(),
                name: label.to_owned(),
            });
        }
    }
    Some(list)
}

fn text<'a>(props: &'a serde_json::Map<String, serde_json::Value>, key: &str) -> &'a str {
    props
        .get(key)
        .and_then(|value| value.as_str())
        .unwrap_or("")
}

fn is_monitor_of_output(name: &str, media: &str, device_class: &str) -> bool {
    is_microphone(media) && (device_class == "monitor" || name.ends_with(".monitor"))
}

fn is_microphone(media: &str) -> bool {
    media == "Audio/Source" || media.starts_with("Audio/Source/")
}

fn is_speaker(media: &str) -> bool {
    media == "Audio/Sink" || media.starts_with("Audio/Sink/")
}

fn is_camera(media: &str) -> bool {
    media == "Video/Source" || media.starts_with("Video/Source/")
}

fn push_audio(devices: &mut Vec<AudioDevice>, index: u16, key: &str, label: &str) {
    if devices.iter().any(|device| device.key == key) {
        return;
    }
    devices.push(AudioDevice {
        index,
        key: key.to_owned(),
        name: label.to_owned(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::{CallSound, CallSoundPlayback};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    /// A player that records its arguments and the PCM it reads. It opens no sound card.
    fn recording_player(dir: &Path) -> SoundPlayer {
        SoundPlayer {
            program: "sh".into(),
            leading_args: vec![
                "-c".into(),
                r#"printf '%s\n' "$@" > "$0.args"; exec cat > "$0.pcm""#.into(),
                dir.join("player").into_os_string(),
            ],
        }
    }

    fn wait_for_pcm(path: &Path, at_least: u64) -> u64 {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let len = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
            if len >= at_least || Instant::now() > deadline {
                return len;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn played(dir: &Path, name: &str) -> PathBuf {
        dir.join(format!("player.{name}"))
    }

    #[test]
    fn plays_the_hub_rendered_sound_on_the_speaker_key_it_is_given() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut computer =
            PipeWireComputerCallDevices::new().with_sound_player(recording_player(dir.path()));
        computer.play_call_sound(&CallSoundPlayback {
            sound: CallSound::Ringtone,
            speaker: DeviceChoice::Device("spk-usb".into()),
            samples: vec![1, -2, 300],
            repeats: false,
        });
        wait_for_pcm(&played(dir.path(), "pcm"), 6);
        assert_eq!(
            std::fs::read(played(dir.path(), "pcm")).expect("pcm"),
            [1, 0, 254, 255, 44, 1]
        );
        let args = std::fs::read_to_string(played(dir.path(), "args")).expect("args");
        assert!(args.lines().any(|arg| arg == "--target=spk-usb"), "{args}");
    }

    #[test]
    fn stops_a_repeating_sound_on_request() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut computer =
            PipeWireComputerCallDevices::new().with_sound_player(recording_player(dir.path()));
        computer.play_call_sound(&CallSoundPlayback {
            sound: CallSound::Ringtone,
            speaker: DeviceChoice::SystemDefault,
            samples: vec![7; 64],
            repeats: true,
        });
        let pcm = played(dir.path(), "pcm");
        assert!(wait_for_pcm(&pcm, 1_024) >= 1_024, "the sound repeats");
        computer.stop_call_sound();
        let stopped_at = wait_for_pcm(&pcm, 0);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(wait_for_pcm(&pcm, 0), stopped_at);
    }
}
