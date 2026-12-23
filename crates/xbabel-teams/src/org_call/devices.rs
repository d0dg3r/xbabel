//! Microphone and speaker settings between the Teams Org engine and the **Hub**.

use super::*;

/// Map the **Hub**'s noise suppression choice into `calling::MicSettings`. The engine no longer
/// has a WebRTC-only level: Auto and Low both switch noise suppression on (DeepFilterNet, which
/// falls back to WebRTC's by itself). Off only drops noise suppression; gain control and echo
/// cancellation stay on.
pub fn to_calling_mic_settings(settings: MicSettings) -> calling::MicSettings {
    calling::MicSettings {
        auto_gain: true,
        noise_suppression: settings.noise_suppression != NoiseSuppression::Off,
        music_mode: settings.music_mode,
        ..calling::MicSettings::default()
    }
}

/// Map `calling::MicSettings` into framework-free `MicSettings`.
pub fn map_mic_settings(settings: calling::MicSettings) -> MicSettings {
    MicSettings {
        noise_suppression: if settings.noise_suppression {
            NoiseSuppression::Auto
        } else {
            NoiseSuppression::Off
        },
        music_mode: settings.music_mode,
    }
}

/// Map framework-free `DeviceChoice` into `calling::DeviceChoice`.
pub fn to_calling_device_choice(choice: &DeviceChoice) -> calling::DeviceChoice {
    match choice {
        DeviceChoice::SystemDefault => calling::DeviceChoice::SystemDefault,
        DeviceChoice::Device(key) => calling::DeviceChoice::Device(key.clone()),
    }
}

/// Map `calling::DeviceChoice` into framework-free `DeviceChoice`.
pub fn map_device_choice(choice: calling::DeviceChoice) -> DeviceChoice {
    match choice {
        calling::DeviceChoice::SystemDefault => DeviceChoice::SystemDefault,
        calling::DeviceChoice::Device(key) => DeviceChoice::Device(key),
    }
}

/// Map `calling::AudioDevice` into framework-free `AudioDevice`.
pub fn map_audio_device(device: calling::AudioDevice) -> AudioDevice {
    AudioDevice {
        index: device.index,
        key: device.key(),
        name: device.name,
    }
}

/// Map `calling::DeviceLists` into framework-free `DeviceLists`.
pub fn map_device_lists(lists: calling::DeviceLists) -> DeviceLists {
    DeviceLists {
        inputs: lists.inputs.into_iter().map(map_audio_device).collect(),
        outputs: lists.outputs.into_iter().map(map_audio_device).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_noise_suppression_off_keeps_gain_and_echo_cancellation() {
        let off = to_calling_mic_settings(MicSettings {
            noise_suppression: NoiseSuppression::Off,
            music_mode: false,
        });
        assert!(off.uses_device_track());
        assert!(!off.ml_noise_suppression());
        assert!(off.device_track_options().auto_gain_control);
        let apm = off.apm_config();
        assert!(apm.echo_canceller && apm.gain_controller);
    }
}
