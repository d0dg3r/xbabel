//! Microphone and speaker settings between the Teams Org engine and the **Hub**.

use super::*;

/// Map framework-free `NoiseSuppression` into `calling::NoiseSuppression`.
pub fn to_calling_noise_suppression(mode: NoiseSuppression) -> calling::NoiseSuppression {
    match mode {
        NoiseSuppression::Auto => calling::NoiseSuppression::Auto,
        NoiseSuppression::Low => calling::NoiseSuppression::Low,
        NoiseSuppression::Off => calling::NoiseSuppression::Off,
    }
}

/// Map `calling::NoiseSuppression` into framework-free `NoiseSuppression`.
pub fn map_noise_suppression(mode: calling::NoiseSuppression) -> NoiseSuppression {
    match mode {
        calling::NoiseSuppression::Auto => NoiseSuppression::Auto,
        calling::NoiseSuppression::Low => NoiseSuppression::Low,
        calling::NoiseSuppression::Off => NoiseSuppression::Off,
    }
}

/// Map framework-free `MicSettings` into `calling::MicSettings`.
pub fn to_calling_mic_settings(settings: MicSettings) -> calling::MicSettings {
    calling::MicSettings {
        noise_suppression: to_calling_noise_suppression(settings.noise_suppression),
        music_mode: settings.music_mode,
    }
}

/// Map `calling::MicSettings` into framework-free `MicSettings`.
pub fn map_mic_settings(settings: calling::MicSettings) -> MicSettings {
    MicSettings {
        noise_suppression: map_noise_suppression(settings.noise_suppression),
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
