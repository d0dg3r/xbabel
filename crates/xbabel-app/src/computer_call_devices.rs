//! The computer that lists call devices. The Hub start installs it.
//! Headless tests pass a stand-in into [`install_at_hub_start`] and do not run `pw-dump`.

use crate::controller::{ComputerCallDeviceList, ComputerCallDeviceSource, HubController};
use xbabel_core::{AudioDevice, CameraDevice};

/// Installs the computer list the Hub reads. The source is queried when Geräte opens.
pub fn install_at_hub_start(hub: &mut HubController, source: Box<dyn ComputerCallDeviceSource>) {
    hub.install_computer_call_devices(source);
}

/// PipeWire on Linux. `list` runs `pw-dump`. Installing this source does not.
pub struct PipeWireComputerCallDevices;

impl ComputerCallDeviceSource for PipeWireComputerCallDevices {
    fn list(&mut self) -> ComputerCallDeviceList {
        let Ok(output) = std::process::Command::new("pw-dump").output() else {
            return ComputerCallDeviceList::default();
        };
        if !output.status.success() {
            return ComputerCallDeviceList::default();
        }
        parse_pipewire_dump(&output.stdout).unwrap_or_default()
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
