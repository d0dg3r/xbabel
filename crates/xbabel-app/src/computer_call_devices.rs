//! The computer that lists call devices. The Hub start installs it.
//! Headless tests pass a stand-in into [`install_at_hub_start`] and do not run `pw-dump`,
//! `pw-loopback`, or a camera pipeline.

use std::process::{Child, Command, Stdio};

use crate::controller::{
    ComputerCallDeviceList, ComputerCallDeviceSource, HubCallDeviceRole, HubController,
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

/// PipeWire on Linux. `list` runs `pw-dump`. A **DeviceCheck** plays the microphone
/// through the speaker with `pw-loopback` and holds the camera open. The page picture
/// stays the Hub mirror model; this source does not draw frames.
pub struct PipeWireComputerCallDevices {
    audio: Option<Child>,
    camera: Option<Child>,
    microphone: Option<DeviceChoice>,
    speaker: Option<DeviceChoice>,
}

impl PipeWireComputerCallDevices {
    pub fn new() -> Self {
        Self {
            audio: None,
            camera: None,
            microphone: None,
            speaker: None,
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
