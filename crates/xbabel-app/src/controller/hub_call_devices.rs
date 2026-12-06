use super::*;

/// Device choices read from the saved **HubCallDevices**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubCallDeviceChoices {
    pub microphone: xbabel_core::DeviceChoice,
    pub speaker: xbabel_core::DeviceChoice,
    pub camera: xbabel_core::DeviceChoice,
}

/// One choice on a **HubCallDevices** row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubCallDeviceOption {
    pub choice: xbabel_core::DeviceChoice,
    pub label: String,
    pub selected: bool,
}

/// Microphone, speaker, or camera on the call-devices card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubCallDeviceRole {
    Microphone,
    Speaker,
    Camera,
}

/// Microphone, speaker, or camera row on the **HubCallDevices** card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubCallDeviceRow {
    pub role: HubCallDeviceRole,
    pub label: String,
    pub options: Vec<HubCallDeviceOption>,
    pub missing_mark: Option<String>,
}

impl HubCallDeviceRole {
    pub fn settings_field(self) -> SettingsField {
        match self {
            Self::Microphone => SettingsField::HubCallMicrophone,
            Self::Speaker => SettingsField::HubCallSpeaker,
            Self::Camera => SettingsField::HubCallCamera,
        }
    }
}

/// Speaker and microphone the active SIP **Call** is using.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SipCallDevices {
    pub microphone: xbabel_core::DeviceChoice,
    pub speaker: xbabel_core::DeviceChoice,
}

/// Saved microphone playing through the saved speaker. No noise suppression and no music mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCheckPlayback {
    pub microphone: xbabel_core::DeviceChoice,
    pub speaker: xbabel_core::DeviceChoice,
}

/// The camera picture under the camera row. `mirrored` is the saved mirror.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCheckPicture {
    pub camera: xbabel_core::DeviceChoice,
    pub mirrored: bool,
}

/// A **DeviceCheck** on Geräte. It is not a **Call** and has no **Account** and no peer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCheck {
    pub running: bool,
    /// Present while the saved microphone is playing through the saved speaker.
    pub microphone_to_speaker: Option<DeviceCheckPlayback>,
    pub camera_open: bool,
    /// Shown under the camera row while the check is running.
    pub picture: Option<DeviceCheckPicture>,
    /// Present only while the microphone is playing to the speaker.
    pub feedback: Option<String>,
    /// «Geräteprüfung» / "Device check", or «Prüfung beenden» / "Stop check" while running.
    pub button_label: String,
    /// Notice in the active **InterfaceLanguage**. Absent when the check is idle with no refusal.
    pub sentence: Option<String>,
}

/// Card model for the saved **HubCallDevices**. It reports the saved choices, not the live in-call selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubCallDevicesCard {
    pub title: String,
    pub rows: Vec<HubCallDeviceRow>,
    pub refresh_label: String,
    pub empty_hint: Option<String>,
}

const SYSTEM_ALIAS_PREFIXES: [&str; 3] = ["default", "communication", "sysdefault"];

/// Microphones, speakers, and cameras the computer offers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComputerCallDeviceList {
    pub microphones: Vec<xbabel_core::AudioDevice>,
    /// A monitor of an output. The **Hub** does not offer it as a microphone.
    pub monitors_of_outputs: Vec<xbabel_core::AudioDevice>,
    pub speakers: Vec<xbabel_core::AudioDevice>,
    pub cameras: Vec<xbabel_core::CameraDevice>,
}

/// The computer the **Hub** reads. Tests supply a stand-in. It is not an **Account**.
pub trait ComputerCallDeviceSource {
    fn list(&mut self) -> ComputerCallDeviceList;

    /// Releases the roles a **DeviceCheck** opened. Tests record this. The real session is outside the test.
    fn release_check(&mut self) {}

    /// `false` when the session refused microphone or camera permission for `role`.
    fn permits(&mut self, _role: HubCallDeviceRole) -> bool {
        true
    }

    /// `true` when `role` is already in use and the check must leave it closed.
    fn busy(&mut self, _role: HubCallDeviceRole) -> bool {
        false
    }

    /// Opens `role` for a **DeviceCheck** on the saved device key, or the system default.
    /// The stand-in records this. The real session is outside the test.
    fn open_role(&mut self, _role: HubCallDeviceRole, _choice: xbabel_core::DeviceChoice) {}
}

/// A computer list that stays as installed until the test replaces it.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedComputerCallDevices {
    pub microphones: Vec<xbabel_core::AudioDevice>,
    pub monitors_of_outputs: Vec<xbabel_core::AudioDevice>,
    pub speakers: Vec<xbabel_core::AudioDevice>,
    pub cameras: Vec<xbabel_core::CameraDevice>,
}

#[cfg(test)]
impl ComputerCallDeviceSource for FixedComputerCallDevices {
    fn list(&mut self) -> ComputerCallDeviceList {
        ComputerCallDeviceList {
            microphones: self.microphones.clone(),
            monitors_of_outputs: self.monitors_of_outputs.clone(),
            speakers: self.speakers.clone(),
            cameras: self.cameras.clone(),
        }
    }
}

fn listed_audio_options(
    devices: &[xbabel_core::AudioDevice],
    system_label: &str,
    selected: &xbabel_core::DeviceChoice,
) -> Vec<HubCallDeviceOption> {
    let mut options = vec![HubCallDeviceOption {
        choice: xbabel_core::DeviceChoice::SystemDefault,
        label: system_label.to_owned(),
        selected: *selected == xbabel_core::DeviceChoice::SystemDefault,
    }];
    for device in devices {
        let trimmed = device.name.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower_name = trimmed.to_lowercase();
        let lower_key = device.key.to_lowercase();
        if SYSTEM_ALIAS_PREFIXES
            .iter()
            .any(|prefix| lower_name.starts_with(prefix) || lower_key == *prefix)
        {
            continue;
        }
        let choice = xbabel_core::DeviceChoice::Device(device.key.clone());
        options.push(HubCallDeviceOption {
            selected: *selected == choice,
            choice,
            label: device.name.clone(),
        });
    }
    options
}

fn saved_choice(device: &xbabel_core::HubCallDevice) -> xbabel_core::DeviceChoice {
    match device {
        xbabel_core::HubCallDevice::System => xbabel_core::DeviceChoice::SystemDefault,
        xbabel_core::HubCallDevice::Device { key, .. } => {
            xbabel_core::DeviceChoice::Device(key.clone())
        }
    }
}

fn saved_role_matches(
    saved: &xbabel_core::HubCallDevice,
    choice: &xbabel_core::DeviceChoice,
) -> bool {
    match (saved, choice) {
        (xbabel_core::HubCallDevice::System, xbabel_core::DeviceChoice::SystemDefault) => true,
        (
            xbabel_core::HubCallDevice::Device { key: saved_key, .. },
            xbabel_core::DeviceChoice::Device(key),
        ) => saved_key == key,
        _ => false,
    }
}

fn remember_device(
    choice: xbabel_core::DeviceChoice,
    previous: &xbabel_core::HubCallDevice,
    listed_name: Option<String>,
) -> xbabel_core::HubCallDevice {
    match choice {
        xbabel_core::DeviceChoice::SystemDefault => xbabel_core::HubCallDevice::System,
        xbabel_core::DeviceChoice::Device(key) => {
            let name = listed_name.unwrap_or_else(|| match previous {
                xbabel_core::HubCallDevice::Device { key: saved, name } if saved == &key => {
                    name.clone()
                }
                _ => key.clone(),
            });
            xbabel_core::HubCallDevice::Device { key, name }
        }
    }
}

fn with_missing_saved_device(
    mut options: Vec<HubCallDeviceOption>,
    saved: &xbabel_core::HubCallDevice,
    missing_mark: &str,
) -> (Vec<HubCallDeviceOption>, Option<String>) {
    let xbabel_core::HubCallDevice::Device { key, name } = saved else {
        return (options, None);
    };
    let present = options.iter().any(
        |option| matches!(&option.choice, xbabel_core::DeviceChoice::Device(found) if found == key),
    );
    if present {
        return (options, None);
    }
    options.push(HubCallDeviceOption {
        choice: xbabel_core::DeviceChoice::Device(key.clone()),
        label: name.clone(),
        selected: true,
    });
    (options, Some(missing_mark.to_owned()))
}

impl HubController {
    /// Speaker and microphone of the active SIP **Call**. Absent when that **Call** is not up.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sip_call_devices(&self) -> Option<SipCallDevices> {
        let account_id = self.active_hub_call_account()?;
        if !self.account_is_sip(&account_id) {
            return None;
        }
        Some(SipCallDevices {
            microphone: self.selected_audio_input.clone(),
            speaker: self.selected_audio_output.clone(),
        })
    }

    /// Saved **HubCallDevices** as device choices. A fresh Hub reports the system default for all three.
    pub fn hub_call_devices(&self) -> HubCallDeviceChoices {
        let saved = &self.config.hub_call_devices;
        HubCallDeviceChoices {
            microphone: saved_choice(&saved.microphone),
            speaker: saved_choice(&saved.speaker),
            camera: saved_choice(&saved.camera),
        }
    }

    /// Saves one role and leaves the other two as they are.
    /// The same device key writes nothing, even when the listed name differs.
    pub fn set_hub_call_device(
        &mut self,
        role: HubCallDeviceRole,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), StoreError> {
        let previous = match role {
            HubCallDeviceRole::Microphone => self.config.hub_call_devices.microphone.clone(),
            HubCallDeviceRole::Speaker => self.config.hub_call_devices.speaker.clone(),
            HubCallDeviceRole::Camera => self.config.hub_call_devices.camera.clone(),
        };
        if saved_role_matches(&previous, &choice) {
            return Ok(());
        }
        let listed_name = match &choice {
            xbabel_core::DeviceChoice::Device(key) => self.listed_device_name(role, key),
            xbabel_core::DeviceChoice::SystemDefault => None,
        };
        let next = remember_device(choice, &previous, listed_name);
        match role {
            HubCallDeviceRole::Microphone => self.config.hub_call_devices.microphone = next,
            HubCallDeviceRole::Speaker => self.config.hub_call_devices.speaker = next,
            HubCallDeviceRole::Camera => self.config.hub_call_devices.camera = next,
        }
        self.persist_config()
    }

    /// Saves the microphone and leaves the speaker and camera as they are.
    #[cfg(test)]
    pub fn set_hub_call_microphone(
        &mut self,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), StoreError> {
        self.set_hub_call_device(HubCallDeviceRole::Microphone, choice)
    }

    /// Saves the speaker and leaves the microphone and camera as they are.
    #[cfg(test)]
    pub fn set_hub_call_speaker(
        &mut self,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), StoreError> {
        self.set_hub_call_device(HubCallDeviceRole::Speaker, choice)
    }

    /// Saves the camera and leaves the microphone and speaker as they are.
    #[cfg(test)]
    pub fn set_hub_call_camera(
        &mut self,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), StoreError> {
        self.set_hub_call_device(HubCallDeviceRole::Camera, choice)
    }

    fn listed_device_name(&self, role: HubCallDeviceRole, key: &str) -> Option<String> {
        let call_up = self.active_hub_call_account().is_some();
        match role {
            HubCallDeviceRole::Microphone => {
                let devices = if call_up {
                    self.call_audio_devices.inputs.as_slice()
                } else {
                    self.hub_listed_inputs.as_slice()
                };
                devices
                    .iter()
                    .find(|device| device.key == key)
                    .map(|device| device.name.clone())
            }
            HubCallDeviceRole::Speaker => {
                let devices = if call_up {
                    self.call_audio_devices.outputs.as_slice()
                } else {
                    self.hub_listed_outputs.as_slice()
                };
                devices
                    .iter()
                    .find(|device| device.key == key)
                    .map(|device| device.name.clone())
            }
            HubCallDeviceRole::Camera => {
                let devices = if call_up {
                    self.call_cameras.as_slice()
                } else {
                    self.hub_listed_cameras.as_slice()
                };
                devices
                    .iter()
                    .find(|device| device.key == key)
                    .map(|device| device.name.clone())
            }
        }
    }

    fn active_hub_call_account(&self) -> Option<AccountId> {
        let banner = self.call.call_banner.as_ref()?;
        match banner.state {
            CallState::Connected | CallState::Dialing => Some(banner.account_id.clone()),
            _ => None,
        }
    }

    /// Active **Call** account, otherwise the first connected call-capable **Account**.
    fn hub_call_devices_account(&self) -> Option<AccountId> {
        if let Some(account_id) = self.active_hub_call_account() {
            return Some(account_id);
        }
        self.config.accounts.iter().find_map(|account| {
            let connected = self
                .chat_provider_health(&account.id)
                .is_some_and(|health| health == SessionHealth::Connected);
            let call_capable = self
                .call_providers
                .iter()
                .any(|provider| provider.account_id() == &account.id);
            (connected && call_capable).then(|| account.id.clone())
        })
    }

    /// Installs the computer that lists microphones, speakers, and cameras.
    pub fn install_computer_call_devices(&mut self, source: Box<dyn ComputerCallDeviceSource>) {
        self.computer_call_devices = Some(source);
    }

    /// Opens Geräte and loads the computer list.
    pub fn open_devices_page(&mut self) -> Result<(), ProviderError> {
        self.select_settings_area(SettingsArea::Devices);
        self.refresh_hub_call_devices()
    }

    /// Reloads the card list from the computer and leaves the saved keys.
    pub fn refresh_hub_call_devices(&mut self) -> Result<(), ProviderError> {
        let list = self
            .computer_call_devices
            .as_mut()
            .map(|source| source.list())
            .unwrap_or_default();
        let ComputerCallDeviceList {
            microphones,
            monitors_of_outputs: _,
            speakers,
            cameras,
        } = list;
        self.hub_listed_inputs = microphones;
        self.hub_listed_outputs = speakers;
        self.hub_listed_cameras = cameras;
        self.hub_listed_devices_refreshed = true;
        Ok(())
    }

    /// The **HubCallDevices** card. Choices are the saved ones.
    pub fn hub_call_devices_card(&self) -> HubCallDevicesCard {
        let saved = self.hub_call_devices();
        let audio_default = self.calls_default_audio_device_label();
        let camera_default = self.calls_default_camera_label();
        let call_up = self.active_hub_call_account().is_some();
        let account_catalog = call_up && self.computer_call_devices.is_none();
        let inputs: &[xbabel_core::AudioDevice] = if account_catalog {
            &self.call_audio_devices.inputs
        } else {
            &self.hub_listed_inputs
        };
        let outputs: &[xbabel_core::AudioDevice] = if account_catalog {
            &self.call_audio_devices.outputs
        } else {
            &self.hub_listed_outputs
        };
        let cameras: &[xbabel_core::CameraDevice] = if account_catalog {
            &self.call_cameras
        } else {
            &self.hub_listed_cameras
        };
        let empty_hint =
            if !call_up && inputs.is_empty() && outputs.is_empty() && cameras.is_empty() {
                Some(
                    match self.interface_language {
                        InterfaceLanguage::German => "Keine Geräte gefunden",
                        InterfaceLanguage::English => "No devices found",
                    }
                    .to_owned(),
                )
            } else {
                None
            };
        let mut camera_options = vec![HubCallDeviceOption {
            choice: xbabel_core::DeviceChoice::SystemDefault,
            label: camera_default.to_owned(),
            selected: saved.camera == xbabel_core::DeviceChoice::SystemDefault,
        }];
        for camera in cameras {
            let choice = xbabel_core::DeviceChoice::Device(camera.key.clone());
            camera_options.push(HubCallDeviceOption {
                selected: saved.camera == choice,
                choice,
                label: camera.name.clone(),
            });
        }
        let title = match self.interface_language {
            InterfaceLanguage::German => "Anrufgeräte",
            InterfaceLanguage::English => "Call devices",
        };
        let camera_label = match self.interface_language {
            InterfaceLanguage::German => "Kamera",
            InterfaceLanguage::English => "Camera",
        };
        let missing_text = match self.interface_language {
            InterfaceLanguage::German => "Nicht verbunden",
            InterfaceLanguage::English => "Not connected",
        };
        let no_account = self.hub_call_devices_account().is_none();
        let audio_known = if self.computer_call_devices.is_some() {
            self.hub_listed_devices_refreshed
        } else if call_up {
            self.call_audio_refreshed
        } else {
            self.hub_listed_devices_refreshed
        };
        let cameras_known = if self.computer_call_devices.is_some() {
            self.hub_listed_devices_refreshed
        } else if call_up {
            self.call_cameras_refreshed
        } else {
            self.hub_listed_devices_refreshed
        };
        let report_audio_absent = no_account || audio_known;
        let report_camera_absent = no_account || cameras_known;
        let (microphone_options, microphone_missing) = if report_audio_absent {
            with_missing_saved_device(
                listed_audio_options(inputs, audio_default, &saved.microphone),
                &self.config.hub_call_devices.microphone,
                missing_text,
            )
        } else {
            (
                listed_audio_options(inputs, audio_default, &saved.microphone),
                None,
            )
        };
        let (speaker_options, speaker_missing) = if report_audio_absent {
            with_missing_saved_device(
                listed_audio_options(outputs, audio_default, &saved.speaker),
                &self.config.hub_call_devices.speaker,
                missing_text,
            )
        } else {
            (
                listed_audio_options(outputs, audio_default, &saved.speaker),
                None,
            )
        };
        let (camera_options, camera_missing) = if report_camera_absent {
            with_missing_saved_device(
                camera_options,
                &self.config.hub_call_devices.camera,
                missing_text,
            )
        } else {
            (camera_options, None)
        };
        let mut rows = vec![
            HubCallDeviceRow {
                role: HubCallDeviceRole::Microphone,
                label: self.calls_microphone_heading().to_owned(),
                options: microphone_options,
                missing_mark: microphone_missing,
            },
            HubCallDeviceRow {
                role: HubCallDeviceRole::Speaker,
                label: self.calls_speaker_heading().to_owned(),
                options: speaker_options,
                missing_mark: speaker_missing,
            },
            HubCallDeviceRow {
                role: HubCallDeviceRole::Camera,
                label: camera_label.into(),
                options: camera_options,
                missing_mark: camera_missing,
            },
        ];
        self.present_refused_permission_as_system_default(&mut rows);
        HubCallDevicesCard {
            title: title.to_owned(),
            rows,
            refresh_label: self.calls_refresh_devices_label().to_owned(),
            empty_hint,
        }
    }

    /// A refused permission shows the system default on that row. The stored key stays.
    fn present_refused_permission_as_system_default(&self, rows: &mut [HubCallDeviceRow]) {
        let Some(role) = self.device_check_permission_role else {
            return;
        };
        let Some(row) = rows.iter_mut().find(|row| row.role == role) else {
            return;
        };
        for option in &mut row.options {
            option.selected = option.choice == xbabel_core::DeviceChoice::SystemDefault;
        }
    }

    /// Saved noise suppression. A fresh Hub reports Auto.
    pub fn hub_noise_suppression(&self) -> xbabel_core::NoiseSuppression {
        self.config.noise_suppression
    }

    /// Saves noise suppression. The value that is already saved writes nothing.
    pub fn set_hub_noise_suppression(
        &mut self,
        mode: xbabel_core::NoiseSuppression,
    ) -> Result<(), StoreError> {
        if self.config.noise_suppression == mode {
            return Ok(());
        }
        self.config.noise_suppression = mode;
        self.persist_config()
    }

    /// Saved music mode. A fresh Hub reports off.
    pub fn hub_music_mode(&self) -> bool {
        self.config.music_mode
    }

    /// Saves music mode. The value that is already saved writes nothing.
    pub fn set_hub_music_mode(&mut self, enabled: bool) -> Result<(), StoreError> {
        if self.config.music_mode == enabled {
            return Ok(());
        }
        self.config.music_mode = enabled;
        self.persist_config()
    }

    /// Saved mirror-self-view. A fresh Hub reports on.
    pub fn hub_mirror_self_view(&self) -> bool {
        self.config.mirror_self_view
    }

    /// Saves mirror-self-view. The value that is already saved writes nothing.
    pub fn set_hub_mirror_self_view(&mut self, enabled: bool) -> Result<(), StoreError> {
        if self.config.mirror_self_view == enabled {
            return Ok(());
        }
        self.config.mirror_self_view = enabled;
        self.persist_config()
    }

    /// The **DeviceCheck** on Geräte. Idle until [`Self::start_device_check`].
    pub fn device_check(&self) -> DeviceCheck {
        let button_label = self.device_check_button_label();
        let sentence = self.device_check_sentence();
        if !self.device_check_running {
            return DeviceCheck {
                running: false,
                microphone_to_speaker: None,
                camera_open: false,
                picture: None,
                feedback: None,
                button_label,
                sentence,
            };
        }
        let saved = self.hub_call_devices();
        let microphone = self.choice_still_connected(
            saved.microphone,
            &self
                .hub_listed_inputs
                .iter()
                .map(|device| device.key.as_str())
                .collect::<Vec<_>>(),
        );
        let speaker = self.choice_still_connected(
            saved.speaker,
            &self
                .hub_listed_outputs
                .iter()
                .map(|device| device.key.as_str())
                .collect::<Vec<_>>(),
        );
        let camera = self.choice_still_connected(
            saved.camera,
            &self
                .hub_listed_cameras
                .iter()
                .map(|device| device.key.as_str())
                .collect::<Vec<_>>(),
        );
        let feedback = self.device_check_audio_open.then(|| {
            match self.interface_language {
                InterfaceLanguage::German => "Das Mikrofon kann den Lautsprecher aufnehmen",
                InterfaceLanguage::English => "The microphone can pick up the speaker",
            }
            .to_owned()
        });
        DeviceCheck {
            running: true,
            microphone_to_speaker: self.device_check_audio_open.then_some(DeviceCheckPlayback {
                microphone,
                speaker,
            }),
            camera_open: self.device_check_camera_open,
            picture: self.device_check_camera_open.then_some(DeviceCheckPicture {
                camera,
                mirrored: self.hub_mirror_self_view(),
            }),
            feedback,
            button_label,
            sentence,
        }
    }

    /// A saved device missing from the refreshed computer list is the system default for the check.
    /// The stored key stays.
    fn choice_still_connected(
        &self,
        saved: xbabel_core::DeviceChoice,
        listed_keys: &[&str],
    ) -> xbabel_core::DeviceChoice {
        let computer_listed =
            self.computer_call_devices.is_some() && self.hub_listed_devices_refreshed;
        match saved {
            xbabel_core::DeviceChoice::Device(key)
                if computer_listed && !listed_keys.iter().any(|listed| *listed == key) =>
            {
                xbabel_core::DeviceChoice::SystemDefault
            }
            other => other,
        }
    }

    fn device_check_sentence(&self) -> Option<String> {
        if self.device_check_blocked_by_call {
            return Some(
                match self.interface_language {
                    InterfaceLanguage::German => "Die Geräte sind im Anruf",
                    InterfaceLanguage::English => "The devices are in the call",
                }
                .to_owned(),
            );
        }
        if self.device_check_permission_role.is_some() {
            return Some(
                match self.interface_language {
                    InterfaceLanguage::German => "Die Freigabe für Mikrofon oder Kamera fehlt",
                    InterfaceLanguage::English => "Microphone or camera permission is missing",
                }
                .to_owned(),
            );
        }
        if self.device_check_busy_role.is_some() {
            return Some(
                match self.interface_language {
                    InterfaceLanguage::German => "Das Gerät wird bereits verwendet",
                    InterfaceLanguage::English => "The device is in use",
                }
                .to_owned(),
            );
        }
        None
    }

    fn role_permitted(&mut self, role: HubCallDeviceRole) -> bool {
        match self.computer_call_devices.as_mut() {
            Some(source) => source.permits(role),
            None => true,
        }
    }

    fn role_busy(&mut self, role: HubCallDeviceRole) -> bool {
        match self.computer_call_devices.as_mut() {
            Some(source) => source.busy(role),
            None => false,
        }
    }

    fn device_check_button_label(&self) -> String {
        match (self.interface_language, self.device_check_running) {
            (InterfaceLanguage::German, false) => "Geräteprüfung",
            (InterfaceLanguage::German, true) => "Prüfung beenden",
            (InterfaceLanguage::English, false) => "Device check",
            (InterfaceLanguage::English, true) => "Stop check",
        }
        .to_owned()
    }

    /// Starts a **DeviceCheck** on the saved devices. It does not take the **Call**.
    /// A running **Call** refuses the start and leaves the check idle.
    pub fn start_device_check(&mut self) {
        if self.active_hub_call_account().is_some() {
            self.device_check_blocked_by_call = true;
            return;
        }
        self.device_check_blocked_by_call = false;
        let computer_listed =
            self.computer_call_devices.is_some() && self.hub_listed_devices_refreshed;
        self.device_check_camera_open = !computer_listed || !self.hub_listed_cameras.is_empty();
        self.device_check_audio_open = !computer_listed
            || (!self.hub_listed_inputs.is_empty() && !self.hub_listed_outputs.is_empty());
        self.device_check_permission_role = None;
        self.device_check_busy_role = None;
        if computer_listed
            && self.device_check_camera_open
            && !self.role_permitted(HubCallDeviceRole::Camera)
        {
            self.device_check_camera_open = false;
            self.device_check_permission_role = Some(HubCallDeviceRole::Camera);
        }
        if computer_listed
            && self.device_check_audio_open
            && !self.role_permitted(HubCallDeviceRole::Microphone)
        {
            self.device_check_audio_open = false;
            if self.device_check_permission_role.is_none() {
                self.device_check_permission_role = Some(HubCallDeviceRole::Microphone);
            }
        }
        if computer_listed
            && self.device_check_camera_open
            && self.role_busy(HubCallDeviceRole::Camera)
        {
            self.device_check_camera_open = false;
            self.device_check_busy_role = Some(HubCallDeviceRole::Camera);
        }
        if computer_listed
            && self.device_check_audio_open
            && self.role_busy(HubCallDeviceRole::Microphone)
        {
            self.device_check_audio_open = false;
            if self.device_check_busy_role.is_none() {
                self.device_check_busy_role = Some(HubCallDeviceRole::Microphone);
            }
        }
        if computer_listed
            && self.device_check_audio_open
            && self.role_busy(HubCallDeviceRole::Speaker)
        {
            self.device_check_audio_open = false;
            if self.device_check_busy_role.is_none() {
                self.device_check_busy_role = Some(HubCallDeviceRole::Speaker);
            }
        }
        if computer_listed && !self.device_check_camera_open && !self.device_check_audio_open {
            return;
        }
        self.device_check_running = true;
        self.open_device_check_roles();
    }

    /// Asks the computer to open each role the check reports, on the choice the check is using.
    fn open_device_check_roles(&mut self) {
        let check = self.device_check();
        let audio = check.microphone_to_speaker;
        let camera = check.picture.map(|picture| picture.camera);
        let Some(source) = self.computer_call_devices.as_mut() else {
            return;
        };
        if let Some(playback) = audio {
            source.open_role(HubCallDeviceRole::Microphone, playback.microphone);
            source.open_role(HubCallDeviceRole::Speaker, playback.speaker);
        }
        if let Some(camera) = camera {
            source.open_role(HubCallDeviceRole::Camera, camera);
        }
    }

    /// Ends the **DeviceCheck** and releases the devices. **HubCallDevices** stay as saved.
    pub fn stop_device_check(&mut self) {
        if self.device_check_running
            && let Some(source) = self.computer_call_devices.as_mut()
        {
            source.release_check();
        }
        self.device_check_running = false;
        self.device_check_permission_role = None;
        self.device_check_busy_role = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::DeviceChoice;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn hub_reports_the_computer_stand_in_with_no_account_and_system_default_first() {
        use xbabel_core::{AudioDevice, CameraDevice};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert!(hub.config().accounts.is_empty());
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Camera".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("load the computer");
        let card = hub.hub_call_devices_card();
        let labels = |name: &str| -> Vec<String> {
            card.rows
                .iter()
                .find(|row| row.label == name)
                .unwrap_or_else(|| panic!("missing {name}"))
                .options
                .iter()
                .map(|option| option.label.clone())
                .collect()
        };
        assert_eq!(
            labels("Mikrofon"),
            vec!["Systemstandard".to_string(), "Desk Mic".to_string()]
        );
        assert_eq!(
            labels("Lautsprecher"),
            vec!["Systemstandard".to_string(), "Desk Speaker".to_string()]
        );
        assert_eq!(
            labels("Kamera"),
            vec![
                "Systemstandard-Kamera".to_string(),
                "Desk Camera".to_string()
            ]
        );
        for row in &card.rows {
            assert_eq!(row.options[0].choice, DeviceChoice::SystemDefault);
        }
    }

    #[test]
    fn a_monitor_of_an_output_is_absent_and_a_virtual_device_stays() {
        use xbabel_core::AudioDevice;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-virtual".into(),
                name: "Virtual Mic".into(),
            }],
            monitors_of_outputs: vec![AudioDevice {
                index: 2,
                key: "mon-desk".into(),
                name: "Monitor of Desk Speaker".into(),
            }],
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("load the computer");
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let labels: Vec<&str> = microphone
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(labels, vec!["Systemstandard", "Virtual Mic"]);
    }

    #[test]
    fn opening_gerate_loads_the_computer_list_installed_at_start() {
        use xbabel_core::AudioDevice;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Accounts);
        crate::computer_call_devices::install_at_hub_start(
            &mut hub,
            Box::new(FixedComputerCallDevices {
                microphones: vec![AudioDevice {
                    index: 1,
                    key: "mic-desk".into(),
                    name: "Desk Mic".into(),
                }],
                monitors_of_outputs: Vec::new(),
                speakers: Vec::new(),
                cameras: Vec::new(),
            }),
        );
        let before = hub.hub_call_devices_card();
        let before_labels: Vec<&str> = before
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row")
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(before_labels, vec!["Systemstandard"]);
        hub.open_devices_page().expect("Geräte opens");
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
        let card = hub.hub_call_devices_card();
        let labels: Vec<&str> = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row")
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(labels, vec!["Systemstandard", "Desk Mic"]);
        let ui_settings = include_str!("../ui_settings.rs");
        let main = include_str!("../main.rs");
        assert!(
            ui_settings.contains("open_devices_page"),
            "ui_settings.rs does not load the list when Geräte opens"
        );
        assert!(
            main.contains("install_at_hub_start"),
            "main.rs does not install the computer list at start"
        );
    }

    #[test]
    fn refresh_replaces_the_computer_list_and_leaves_the_saved_key() {
        use xbabel_core::AudioDevice;

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        let listed = |mics: Vec<AudioDevice>| FixedComputerCallDevices {
            microphones: mics,
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        };
        hub.install_computer_call_devices(Box::new(listed(vec![AudioDevice {
            index: 1,
            key: "mic-usb".into(),
            name: "Shure MV7".into(),
        }])));
        hub.refresh_hub_call_devices().expect("first refresh");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.install_computer_call_devices(Box::new(listed(vec![
            AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Shure MV7".into(),
            },
            AudioDevice {
                index: 2,
                key: "mic-new".into(),
                name: "New Mic".into(),
            },
        ])));
        hub.refresh_hub_call_devices().expect("second refresh");
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let labels: Vec<&str> = microphone
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(labels, vec!["Systemstandard", "Shure MV7", "New Mic"]);
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        let raw = std::fs::read_to_string(&path).expect("read config");
        assert!(raw.contains("mic-usb"), "{raw}");
        assert!(!raw.contains("mic-new"), "{raw}");
    }

    #[test]
    fn an_empty_computer_reports_no_devices_and_not_the_account_hint() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("empty computer");
        let card = hub.hub_call_devices_card();
        assert_eq!(card.empty_hint.as_deref(), Some("Keine Geräte gefunden"));
        assert_ne!(
            card.empty_hint.as_deref(),
            Some("Geräte erscheinen mit einem verbundenen anrufsfähigen Account")
        );
        for row in &card.rows {
            assert_eq!(row.options.len(), 1);
            assert_eq!(row.options[0].choice, DeviceChoice::SystemDefault);
            assert!(row.options[0].selected);
        }
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut english = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        english.resolve_interface_language("en");
        english.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        english.refresh_hub_call_devices().expect("empty computer");
        assert_eq!(
            english.hub_call_devices_card().empty_hint.as_deref(),
            Some("No devices found")
        );
    }

    #[test]
    fn loading_the_computer_list_leaves_noise_music_and_mirror() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_hub_noise_suppression(xbabel_core::NoiseSuppression::Low)
            .expect("noise");
        hub.set_hub_music_mode(true).expect("music");
        hub.set_hub_mirror_self_view(false).expect("mirror");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![xbabel_core::AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("load");
        assert_eq!(
            hub.hub_noise_suppression(),
            xbabel_core::NoiseSuppression::Low
        );
        assert!(hub.hub_music_mode());
        assert!(!hub.hub_mirror_self_view());
    }

    #[test]
    fn a_missing_saved_device_keeps_its_name_mark_and_key() {
        use xbabel_core::{AudioDevice, CameraDevice};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Shure MV7".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Jabra Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "Logi C920".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list devices");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Jabra Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "Logi C920".into(),
            }],
        }));
        hub.refresh_hub_call_devices()
            .expect("microphone left the computer");
        let card = hub.hub_call_devices_card();
        let row = |label: &str| {
            card.rows
                .iter()
                .find(|row| row.label == label)
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        let microphone = row("Mikrofon");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Nicht verbunden"));
        let selected = microphone
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone");
        assert_eq!(selected.label, "Shure MV7");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        let speaker = row("Lautsprecher");
        assert_eq!(speaker.missing_mark, None);
        assert!(
            speaker
                .options
                .iter()
                .any(|option| option.label == "Jabra Speaker" && option.selected)
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
        let camera = row("Kamera");
        assert_eq!(camera.missing_mark, None);
        assert!(
            camera
                .options
                .iter()
                .any(|option| option.label == "Logi C920" && option.selected)
        );
        hub.resolve_interface_language("en");
        let english = hub.hub_call_devices_card();
        let microphone = english
            .rows
            .iter()
            .find(|row| row.label == "Microphone")
            .expect("microphone row");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Not connected"));
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-usb".into())
        );
    }

    #[test]
    fn german_search_for_mikrofon_opens_gerate_and_microphone_misses() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Microphone");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("Mikrofon");
        let hits = hub.settings_search_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].area, SettingsArea::Devices);
        assert_eq!(hits[0].field, Some(SettingsField::HubCallMicrophone));
        hub.choose_settings_search_hit(
            SettingsArea::Devices,
            Some(SettingsField::HubCallMicrophone),
        );
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubCallMicrophone)
        );
    }

    #[test]
    fn a_hub_backup_restores_the_saved_microphone_and_keeps_its_language() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_backup_hub(dir.path());
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("backup language");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("backup microphone");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_hub_call_microphone(DeviceChoice::SystemDefault)
            .expect("live microphone");
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("live german");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    }

    fn boot_backup_hub(dir: &std::path::Path) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot")
    }

    #[test]
    fn fresh_devices_page_defaults_noise_to_auto_music_off_and_mirror_on() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.hub_noise_suppression(),
            xbabel_core::NoiseSuppression::Auto
        );
        assert!(!hub.hub_music_mode());
        assert!(hub.hub_mirror_self_view());
    }

    #[test]
    fn unknown_noise_suppression_is_auto_and_the_other_saved_values_stay() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
noise_suppression = "banana"
music_mode = true
mirror_self_view = false

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18

[hub_call_devices]
microphone = { device = { key = "mic-usb", name = "Shure MV7" } }
speaker = { device = { key = "spk-usb", name = "Jabra Evolve2 Speakers" } }
camera = { device = { key = "cam-usb", name = "Logi C920" } }
"#,
        )
        .expect("write config with unknown noise suppression");
        let config = xbabel_store::load_config(&path).expect("unknown noise still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(
            hub.hub_noise_suppression(),
            xbabel_core::NoiseSuppression::Auto
        );
        assert!(hub.hub_music_mode());
        assert!(!hub.hub_mirror_self_view());
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(devices.camera, DeviceChoice::Device("cam-usb".into()));
    }

    #[test]
    fn choosing_the_saved_noise_suppression_writes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_noise_suppression(xbabel_core::NoiseSuppression::Low)
            .expect("save noise suppression");
        assert_eq!(
            hub.hub_noise_suppression(),
            xbabel_core::NoiseSuppression::Low
        );
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_noise_suppression(xbabel_core::NoiseSuppression::Low)
            .expect("choose the saved noise suppression");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
    }

    #[test]
    fn choosing_the_saved_music_mode_writes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_music_mode(true).expect("save music mode");
        assert!(hub.hub_music_mode());
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_music_mode(true)
            .expect("choose the saved music mode");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
    }

    #[test]
    fn choosing_the_saved_mirror_writes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_mirror_self_view(false).expect("save mirror");
        assert!(!hub.hub_mirror_self_view());
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_mirror_self_view(false)
            .expect("choose the saved mirror");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
    }

    #[test]
    fn fresh_hub_reports_system_default_for_microphone_speaker_and_camera() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::SystemDefault);
        assert_eq!(devices.speaker, DeviceChoice::SystemDefault);
        assert_eq!(devices.camera, DeviceChoice::SystemDefault);
    }

    #[test]
    fn setting_a_microphone_stores_its_key_and_the_next_read_returns_it() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        let raw = std::fs::read_to_string(&path).expect("read config");
        assert!(raw.contains("mic-usb"), "{raw}");
    }

    #[test]
    fn setting_a_speaker_stores_its_key_and_leaves_the_microphone() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(devices.camera, DeviceChoice::SystemDefault);
        let raw = std::fs::read_to_string(&path).expect("read config");
        assert!(raw.contains("spk-usb"), "{raw}");
    }

    #[test]
    fn setting_a_camera_stores_its_key_and_leaves_the_microphone_and_speaker() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(devices.camera, DeviceChoice::Device("cam-usb".into()));
        let raw = std::fs::read_to_string(&path).expect("read config");
        assert!(raw.contains("cam-usb"), "{raw}");
    }

    #[test]
    fn configuration_without_hub_call_devices_reports_the_system_default() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            "default_jitsi_base_url = \"https://meet.jit.si\"\n\n[work_quiet_hours]\nenabled = true\nactive_start_hour = 8\nactive_end_hour = 18\n",
        )
        .expect("write config without HubCallDevices");
        let config = xbabel_store::load_config(&path).expect("old hub config still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::SystemDefault);
        assert_eq!(devices.speaker, DeviceChoice::SystemDefault);
        assert_eq!(devices.camera, DeviceChoice::SystemDefault);
    }

    #[test]
    fn unknown_camera_is_the_system_default_and_the_other_roles_stay() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18

[hub_call_devices]
microphone = { device = { key = "mic-usb", name = "Shure MV7" } }
speaker = { device = { key = "spk-usb", name = "Jabra Evolve2 Speakers" } }
camera = "banana"
"#,
        )
        .expect("write config with an unknown camera");
        let config = xbabel_store::load_config(&path).expect("unknown value still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let devices = hub.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(devices.camera, DeviceChoice::SystemDefault);
    }

    #[test]
    fn choosing_the_saved_microphone_leaves_the_configuration_unchanged() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("choose the saved microphone");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
    }

    #[test]
    fn saved_microphone_speaker_and_camera_are_still_saved_on_the_next_boot() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        let saved = xbabel_store::load_config(&path).expect("reload saved choice");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let again = HubController::boot(saved, Box::new(store)).expect("boot again");
        let devices = again.hub_call_devices();
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(devices.camera, DeviceChoice::Device("cam-usb".into()));
    }

    #[test]
    fn device_list_while_a_call_is_up_comes_from_that_calls_account() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let personal = AccountId("teams-personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let work_log = Rc::new(RefCell::new(Vec::new()));
        let personal_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            personal.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&work_log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-work".into(),
                    name: "Work Mic".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-work".into(),
                    name: "Work Speaker".into(),
                }],
            }),
        );
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                personal.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&personal_log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-personal".into(),
                    name: "Personal Mic".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-personal".into(),
                    name: "Personal Speaker".into(),
                }],
            }),
        );
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");
        hub.refresh_hub_call_devices().expect("refresh card list");
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let labels: Vec<&str> = microphone
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(labels, vec!["Systemstandard", "Personal Mic"]);
        assert_eq!(
            work_log
                .borrow()
                .iter()
                .filter(|entry| entry.as_str() == "refresh_devices")
                .count(),
            0
        );
    }

    #[test]
    fn device_list_without_a_call_comes_from_the_computer_not_the_account() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let personal = AccountId("teams-personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let work_log = Rc::new(RefCell::new(Vec::new()));
        let personal_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(personal.clone(), Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&work_log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-work".into(),
                    name: "Work Mic".into(),
                }],
                outputs: Vec::new(),
            }),
        );
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                personal.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&personal_log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-personal".into(),
                    name: "Personal Mic".into(),
                }],
                outputs: Vec::new(),
            }),
        );
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        assert!(hub.call_banner().is_none());
        hub.refresh_hub_call_devices()
            .expect("refresh without a call");
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let labels: Vec<&str> = microphone
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(labels, vec!["Systemstandard", "Desk Mic"]);
        assert!(
            !personal_log
                .borrow()
                .iter()
                .any(|entry| entry.as_str() == "refresh_devices" || entry.starts_with("place:"))
        );
    }

    #[test]
    fn no_connected_call_capable_account_offers_only_the_system_default_and_the_hint() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.refresh_hub_call_devices()
            .expect("refresh with nobody connected");
        let card = hub.hub_call_devices_card();
        assert_eq!(card.empty_hint.as_deref(), Some("Keine Geräte gefunden"));
        for row in &card.rows {
            let labels: Vec<&str> = row
                .options
                .iter()
                .map(|option| option.label.as_str())
                .collect();
            let system = if row.label == "Kamera" {
                "Systemstandard-Kamera"
            } else {
                "Systemstandard"
            };
            assert_eq!(labels, vec![system]);
        }
    }

    #[test]
    fn refresh_reloads_the_list_and_leaves_the_saved_key() {
        use xbabel_core::AudioDevice;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Shure MV7".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("first refresh");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![
                AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                },
                AudioDevice {
                    index: 2,
                    key: "mic-new".into(),
                    name: "New Mic".into(),
                },
            ],
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("second refresh");
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let labels: Vec<&str> = microphone
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(labels, vec!["Systemstandard", "Shure MV7", "New Mic"]);
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        let raw = std::fs::read_to_string(&path).expect("read config");
        assert!(raw.contains("mic-usb"), "{raw}");
        assert!(!raw.contains("mic-new"), "{raw}");
    }

    #[test]
    fn missing_saved_microphone_keeps_its_name_and_is_marked_not_connected() {
        use xbabel_core::AudioDevice;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Shure MV7".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("refresh");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices()
            .expect("refresh after the microphone left");
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Nicht verbunden"));
        let selected = microphone
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone stays selected");
        assert_eq!(selected.label, "Shure MV7");
        assert_ne!(selected.label, "Systemstandard");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
    }

    #[test]
    fn german_search_for_mikrofon_opens_the_hub_and_marks_that_row() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Mikrofon");
        let hits = hub.settings_search_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].area, SettingsArea::Devices);
        assert_eq!(hits[0].field, Some(SettingsField::HubCallMicrophone));
        assert_eq!(hits[0].label, "Mikrofon");
        hub.choose_settings_search_hit(
            SettingsArea::Devices,
            Some(SettingsField::HubCallMicrophone),
        );
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubCallMicrophone)
        );
    }

    #[test]
    fn german_search_ignores_the_english_microphone_label() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("Microphone");
        assert!(hub.settings_search_hits().is_empty());
    }

    #[test]
    fn german_search_for_lautsprecher_opens_the_hub_and_marks_that_row() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Babelfish);
        hub.set_settings_search_query("Lautsprecher");
        let hits = hub.settings_search_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].label, "Lautsprecher");
        assert_eq!(hits[0].field, Some(SettingsField::HubCallSpeaker));
        hub.choose_settings_search_hit(SettingsArea::Devices, Some(SettingsField::HubCallSpeaker));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubCallSpeaker)
        );
    }

    #[test]
    fn german_search_for_kamera_opens_the_hub_and_marks_that_row() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_settings_search_query("Kamera");
        let hits = hub.settings_search_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].label, "Kamera");
        assert_eq!(hits[0].field, Some(SettingsField::HubCallCamera));
        hub.choose_settings_search_hit(SettingsArea::Devices, Some(SettingsField::HubCallCamera));
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubCallCamera)
        );
    }

    #[test]
    fn english_search_for_microphone_opens_the_hub_and_ignores_mikrofon() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("Mikrofon");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("Microphone");
        let hits = hub.settings_search_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].label, "Microphone");
        assert_eq!(hits[0].area, SettingsArea::Devices);
        assert_eq!(hits[0].field, Some(SettingsField::HubCallMicrophone));
        hub.choose_settings_search_hit(
            SettingsArea::Devices,
            Some(SettingsField::HubCallMicrophone),
        );
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubCallMicrophone)
        );
    }

    #[test]
    fn english_search_for_speaker_and_camera_marks_those_rows() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.set_settings_search_query("Speaker");
        let speaker = hub.settings_search_hits();
        assert_eq!(speaker.len(), 1);
        assert_eq!(speaker[0].field, Some(SettingsField::HubCallSpeaker));
        assert_eq!(speaker[0].label, "Speaker");
        hub.set_settings_search_query("Camera");
        let camera = hub.settings_search_hits();
        assert_eq!(camera.len(), 1);
        assert_eq!(camera[0].field, Some(SettingsField::HubCallCamera));
        assert_eq!(camera[0].label, "Camera");
        hub.choose_settings_search_hit(SettingsArea::Devices, Some(SettingsField::HubCallCamera));
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubCallCamera)
        );
    }

    #[test]
    fn german_call_devices_card_copy_matches_the_call() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let card = hub.hub_call_devices_card();
        assert_eq!(card.title, "Anrufgeräte");
        assert_eq!(card.refresh_label, "Geräte aktualisieren");
        assert_eq!(card.empty_hint.as_deref(), Some("Keine Geräte gefunden"));
        assert_eq!(
            card.rows
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Mikrofon", "Lautsprecher", "Kamera"]
        );
        assert_eq!(card.rows[0].options[0].label, "Systemstandard");
        assert_eq!(card.rows[1].options[0].label, "Systemstandard");
        assert_eq!(card.rows[2].options[0].label, "Systemstandard-Kamera");
    }

    #[test]
    fn english_call_devices_card_copy_matches_the_call() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let card = hub.hub_call_devices_card();
        assert_eq!(card.title, "Call devices");
        assert_eq!(card.refresh_label, "Refresh devices");
        assert_eq!(card.empty_hint.as_deref(), Some("No devices found"));
        assert_eq!(
            card.rows
                .iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Microphone", "Speaker", "Camera"]
        );
        assert_eq!(card.rows[0].options[0].label, "System default");
        assert_eq!(card.rows[1].options[0].label, "System default");
        assert_eq!(card.rows[2].options[0].label, "System default camera");
    }

    #[test]
    fn card_reports_the_saved_microphone_while_the_call_uses_another() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![
                    AudioDevice {
                        index: 1,
                        key: "mic-usb".into(),
                        name: "Shure MV7".into(),
                    },
                    AudioDevice {
                        index: 2,
                        key: "mic-headset".into(),
                        name: "Headset".into(),
                    },
                ],
                outputs: Vec::new(),
            }),
        );
        hub.refresh_live_inbox();
        hub.refresh_hub_call_devices().expect("refresh");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");
        hub.select_call_audio_input(&work, DeviceChoice::Device("mic-headset".into()))
            .expect("temporary microphone");
        let popover = hub.call_audio_popover_state();
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Headset" && option.selected)
        );
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let selected = microphone
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone");
        assert_eq!(selected.label, "Shure MV7");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
    }

    #[test]
    fn saved_microphone_speaker_and_camera_apply_once_when_a_call_becomes_active() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Speaker".into(),
                }],
            })
            .with_cameras_fixture(vec![CameraDevice {
                key: "cam-usb".into(),
                name: "USB Camera".into(),
            }]),
        );
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");

        let selects = |prefix: &str| {
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == prefix)
                .count()
        };
        assert_eq!(selects("select_input:mic-usb"), 1);
        assert_eq!(selects("select_output:spk-usb"), 1);
        assert_eq!(selects("select_camera:cam-usb"), 1);
        let popover = hub.call_audio_popover_state();
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Shure MV7" && option.selected)
        );
        assert!(
            popover
                .outputs
                .iter()
                .any(|option| option.label == "Jabra Speaker" && option.selected)
        );
        assert!(
            hub.call_camera_picker_options()
                .iter()
                .any(|option| option.label == "USB Camera" && option.selected)
        );

        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(selects("select_input:mic-usb"), 1);
        assert_eq!(selects("select_output:spk-usb"), 1);
        assert_eq!(selects("select_camera:cam-usb"), 1);
    }

    #[test]
    fn missing_saved_camera_applies_the_system_default_and_keeps_its_key() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Speaker".into(),
                }],
            })
            .with_cameras_fixture(vec![CameraDevice {
                key: "cam-other".into(),
                name: "Other Camera".into(),
            }]),
        );
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-gone".into()))
            .expect("save camera");
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");

        let applied = |name: &str| log.borrow().iter().any(|entry| entry.as_str() == name);
        assert!(applied("select_input:mic-usb"));
        assert!(applied("select_output:spk-usb"));
        assert!(applied("select_camera:default"));
        assert!(!applied("select_camera:cam-gone"));
        let popover = hub.call_audio_popover_state();
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Shure MV7" && option.selected)
        );
        assert!(
            popover
                .outputs
                .iter()
                .any(|option| option.label == "Jabra Speaker" && option.selected)
        );
        assert!(
            hub.call_camera_picker_options()
                .iter()
                .any(|option| option.label == "Systemstandard-Kamera" && option.selected)
        );
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-gone".into())
        );
        let raw = std::fs::read_to_string(&path).expect("read config");
        assert!(raw.contains("cam-gone"), "{raw}");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
    }

    #[test]
    fn choosing_a_device_in_the_call_leaves_the_saved_hub_call_devices() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![
                    AudioDevice {
                        index: 1,
                        key: "mic-usb".into(),
                        name: "Shure MV7".into(),
                    },
                    AudioDevice {
                        index: 2,
                        key: "mic-headset".into(),
                        name: "Headset".into(),
                    },
                ],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Speaker".into(),
                }],
            }),
        );
        hub.refresh_live_inbox();
        hub.refresh_hub_call_devices().expect("refresh");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        let stored = std::fs::read_to_string(&path).expect("read stored HubCallDevices");
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");
        hub.select_call_audio_input(&work, DeviceChoice::Device("mic-headset".into()))
            .expect("microphone for this call");
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));

        let popover = hub.call_audio_popover_state();
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Headset" && option.selected)
        );
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Shure MV7" && !option.selected)
        );
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let selected = microphone
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone");
        assert_eq!(selected.label, "Shure MV7");
        let speaker = card
            .rows
            .iter()
            .find(|row| row.label == "Lautsprecher")
            .expect("speaker row");
        let saved_speaker = speaker
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved speaker");
        assert_eq!(saved_speaker.label, "Jabra Speaker");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
        let after_call = std::fs::read_to_string(&path).expect("read config after the call");
        assert_eq!(
            after_call,
            stored.replacen(
                "launch_section = \"today\"",
                "launch_section = \"calls\"",
                1
            )
        );
    }

    #[test]
    fn saved_microphone_applies_when_the_call_connects_not_while_dialing() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                }],
                outputs: Vec::new(),
            }),
        );
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");

        let selects = |log: &Rc<RefCell<Vec<String>>>, name: &str| {
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == name)
                .count()
        };
        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Dialing),
        );
        assert_eq!(selects(&log, "select_input:mic-usb"), 0);
        assert_eq!(selects(&log, "refresh_devices"), 0);

        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        assert_eq!(selects(&log, "select_input:mic-usb"), 1);
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(selects(&log, "select_input:mic-usb"), 1);
    }

    #[test]
    fn failed_device_refresh_does_not_apply_and_a_later_connected_event_does() {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CallCommand, CallEvent, CallProvider, DeviceLists};

        struct RefreshFailsOnce {
            account_id: AccountId,
            log: Rc<RefCell<Vec<String>>>,
            refresh_failures_left: Rc<Cell<u32>>,
            events: Vec<CallEvent>,
            devices: DeviceLists,
        }

        impl CallProvider for RefreshFailsOnce {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }
            fn call_state(&self) -> Option<CallState> {
                None
            }
            fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
                Ok(())
            }
            fn answer(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn reject(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn hangup(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
                Ok(())
            }
            fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
                match command {
                    CallCommand::RefreshDevices => {
                        if self.refresh_failures_left.get() > 0 {
                            self.refresh_failures_left
                                .set(self.refresh_failures_left.get() - 1);
                            return Err(ProviderError::new("devices not ready"));
                        }
                        self.log.borrow_mut().push("refresh_devices".into());
                        self.events.push(CallEvent::Devices(self.devices.clone()));
                        Ok(())
                    }
                    CallCommand::ListCameras => {
                        self.events.push(CallEvent::Cameras(Vec::new()));
                        Ok(())
                    }
                    CallCommand::SelectInput(choice) => {
                        let label = match &choice {
                            DeviceChoice::SystemDefault => "default",
                            DeviceChoice::Device(key) => key.as_str(),
                        };
                        self.log.borrow_mut().push(format!("select_input:{label}"));
                        Ok(())
                    }
                    CallCommand::SelectOutput(_) | CallCommand::SelectCamera(_) => Ok(()),
                    _ => Ok(()),
                }
            }
            fn drain_call_events(&mut self) -> Vec<CallEvent> {
                std::mem::take(&mut self.events)
            }
        }

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        let refresh_failures_left = Rc::new(Cell::new(1));
        hub.attach_call_provider(Box::new(RefreshFailsOnce {
            account_id: work.clone(),
            log: Rc::clone(&log),
            refresh_failures_left: Rc::clone(&refresh_failures_left),
            events: Vec::new(),
            devices: DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                }],
                outputs: Vec::new(),
            },
        }));
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");

        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        assert!(
            !log.borrow()
                .iter()
                .any(|entry| entry.starts_with("select_input")),
            "failed refresh must not select a device, got {:?}",
            log.borrow()
        );

        assert_eq!(refresh_failures_left.get(), 0);
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == "select_input:mic-usb")
                .count(),
            1
        );
        assert!(
            !log.borrow()
                .iter()
                .any(|entry| entry.as_str() == "select_input:default")
        );
    }

    #[test]
    fn failed_device_select_does_not_count_as_applied() {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CallCommand, CallEvent, CallProvider, DeviceLists};

        struct SelectFailsOnce {
            account_id: AccountId,
            log: Rc<RefCell<Vec<String>>>,
            select_failures_left: Rc<Cell<u32>>,
            events: Vec<CallEvent>,
            devices: DeviceLists,
        }

        impl CallProvider for SelectFailsOnce {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }
            fn call_state(&self) -> Option<CallState> {
                None
            }
            fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
                Ok(())
            }
            fn answer(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn reject(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn hangup(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
                Ok(())
            }
            fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
                match command {
                    CallCommand::RefreshDevices => {
                        self.events.push(CallEvent::Devices(self.devices.clone()));
                        Ok(())
                    }
                    CallCommand::ListCameras => {
                        self.events.push(CallEvent::Cameras(Vec::new()));
                        Ok(())
                    }
                    CallCommand::SelectInput(choice) => {
                        if self.select_failures_left.get() > 0 {
                            self.select_failures_left
                                .set(self.select_failures_left.get() - 1);
                            return Err(ProviderError::new("select failed"));
                        }
                        let label = match &choice {
                            DeviceChoice::SystemDefault => "default",
                            DeviceChoice::Device(key) => key.as_str(),
                        };
                        self.log.borrow_mut().push(format!("select_input:{label}"));
                        Ok(())
                    }
                    CallCommand::SelectOutput(_) | CallCommand::SelectCamera(_) => Ok(()),
                    _ => Ok(()),
                }
            }
            fn drain_call_events(&mut self) -> Vec<CallEvent> {
                std::mem::take(&mut self.events)
            }
        }

        let work = AccountId("teams-work".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_call_provider(Box::new(SelectFailsOnce {
            account_id: work.clone(),
            log: Rc::clone(&log),
            select_failures_left: Rc::new(Cell::new(1)),
            events: Vec::new(),
            devices: DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                }],
                outputs: Vec::new(),
            },
        }));
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");

        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        assert!(
            !log.borrow()
                .iter()
                .any(|entry| entry.as_str() == "select_input:mic-usb")
        );
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == "select_input:mic-usb")
                .count(),
            1
        );
    }

    #[test]
    fn devices_page_keeps_the_computer_list_while_a_call_is_up() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{
            AudioDevice, CallCommand, CallEvent, CallProvider, CameraDevice, ConversationKind,
            DeviceLists,
        };

        struct SwappableDevices {
            account_id: AccountId,
            state: Option<CallState>,
            devices: Rc<RefCell<DeviceLists>>,
            cameras: Rc<RefCell<Vec<CameraDevice>>>,
            events: Vec<CallEvent>,
        }

        impl CallProvider for SwappableDevices {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }
            fn call_state(&self) -> Option<CallState> {
                self.state
            }
            fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
                self.state = Some(CallState::Connected);
                Ok(())
            }
            fn answer(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn reject(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn hangup(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
                Ok(())
            }
            fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
                match command {
                    CallCommand::RefreshDevices => {
                        self.events
                            .push(CallEvent::Devices(self.devices.borrow().clone()));
                        Ok(())
                    }
                    CallCommand::ListCameras => {
                        self.events
                            .push(CallEvent::Cameras(self.cameras.borrow().clone()));
                        Ok(())
                    }
                    _ => Ok(()),
                }
            }
            fn drain_call_events(&mut self) -> Vec<CallEvent> {
                std::mem::take(&mut self.events)
            }
        }

        let work = AccountId("teams-work".into());
        let personal = AccountId("teams-personal".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![
                    AccountConfig {
                        id: work.clone(),
                        display_name: "Arbeit".into(),
                        provider: ProviderKind::TeamsOrg,
                        context: ContextKind::Work,
                    },
                    AccountConfig {
                        id: personal.clone(),
                        display_name: "Privat".into(),
                        provider: ProviderKind::TeamsOrg,
                        context: ContextKind::Personal,
                    },
                ],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.attach_org_library_chat(xbabel_teams::org_chat::TeamsOrgLibraryChat::connected(
            work.clone(),
            Vec::new(),
        ));
        hub.attach_org_library_chat(xbabel_teams::org_chat::TeamsOrgLibraryChat::connected(
            personal.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_call_provider(Box::new(SwappableDevices {
            account_id: work.clone(),
            state: None,
            devices: Rc::new(RefCell::new(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-work".into(),
                    name: "Work Mic".into(),
                }],
                outputs: Vec::new(),
            })),
            cameras: Rc::new(RefCell::new(Vec::new())),
            events: Vec::new(),
        }));
        let personal_devices = Rc::new(RefCell::new(DeviceLists {
            inputs: vec![AudioDevice {
                index: 1,
                key: "mic-personal".into(),
                name: "Personal Mic".into(),
            }],
            outputs: Vec::new(),
        }));
        hub.attach_call_provider(Box::new(SwappableDevices {
            account_id: personal.clone(),
            state: None,
            devices: Rc::clone(&personal_devices),
            cameras: Rc::new(RefCell::new(vec![CameraDevice {
                key: "cam-personal".into(),
                name: "Personal Camera".into(),
            }])),
            events: Vec::new(),
        }));
        hub.refresh_live_inbox();
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-work".into(),
                name: "Work Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices()
            .expect("card refresh before the call");
        let before = hub.hub_call_devices_card();
        assert_eq!(
            microphone_labels(&before),
            vec!["Systemstandard", "Work Mic"]
        );

        hub.place_call("19:ada@unq.gbl.spaces").expect("call");
        let during = hub.hub_call_devices_card();
        assert_eq!(
            microphone_labels(&during),
            vec!["Systemstandard", "Work Mic"]
        );
        let camera = during
            .rows
            .iter()
            .find(|row| row.label == "Kamera")
            .expect("camera row");
        assert!(
            !camera
                .options
                .iter()
                .any(|option| option.label == "Personal Camera")
        );

        personal_devices.borrow_mut().inputs = vec![AudioDevice {
            index: 2,
            key: "mic-new".into(),
            name: "New Mic".into(),
        }];
        hub.refresh_call_audio_devices(&personal)
            .expect("cockpit refresh");
        let after = hub.hub_call_devices_card();
        assert_eq!(microphone_labels(&after), vec!["Systemstandard", "Work Mic"]);
    }

    #[test]
    fn saved_devices_stay_named_and_not_connected_without_a_call_capable_account() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18

[hub_call_devices]
microphone = { device = { key = "mic-usb", name = "Shure MV7" } }
speaker = { device = { key = "spk-usb", name = "Jabra Speaker" } }
camera = { device = { key = "cam-usb", name = "USB Camera" } }
"#,
        )
        .expect("write saved devices");
        let config = xbabel_store::load_config(&path).expect("load");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let card = hub.hub_call_devices_card();
        assert_eq!(card.empty_hint.as_deref(), Some("Keine Geräte gefunden"));
        let row = |label: &str| {
            card.rows
                .iter()
                .find(|row| row.label == label)
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        let microphone = row("Mikrofon");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Nicht verbunden"));
        assert_eq!(
            microphone
                .options
                .iter()
                .map(|option| option.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Systemstandard", "Shure MV7"]
        );
        let speaker = row("Lautsprecher");
        assert_eq!(speaker.missing_mark.as_deref(), Some("Nicht verbunden"));
        assert_eq!(
            speaker
                .options
                .iter()
                .map(|option| option.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Systemstandard", "Jabra Speaker"]
        );
        let camera = row("Kamera");
        assert_eq!(camera.missing_mark.as_deref(), Some("Nicht verbunden"));
        assert_eq!(
            camera
                .options
                .iter()
                .map(|option| option.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Systemstandard-Kamera", "USB Camera"]
        );
    }

    #[test]
    fn saved_microphone_is_not_marked_disconnected_before_a_device_refresh() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::DeviceLists;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18

[hub_call_devices]
microphone = { device = { key = "mic-usb", name = "Shure MV7" } }
speaker = "system"
camera = "system"
"#,
        )
        .expect("write saved microphone");
        let work = AccountId("teams-work".into());
        let mut config = xbabel_store::load_config(&path).expect("load");
        config.accounts = vec![AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }];
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work,
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(DeviceLists::default()),
        );

        let before = hub.hub_call_devices_card();
        let microphone = before
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        assert_eq!(microphone.missing_mark, None);

        hub.refresh_hub_call_devices()
            .expect("refresh finds the microphone gone");
        let after = hub.hub_call_devices_card();
        let microphone = after
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Nicht verbunden"));
        assert!(
            microphone
                .options
                .iter()
                .any(|option| option.label == "Shure MV7" && option.selected)
        );
    }

    #[test]
    fn saved_microphone_is_marked_disconnected_only_after_the_call_refreshes_devices() {
        use std::cell::Cell;
        use std::rc::Rc;
        use xbabel_core::{CallCommand, CallEvent, CallProvider, DeviceLists};

        struct RefreshFailsOnce {
            account_id: AccountId,
            refresh_failures_left: Rc<Cell<u32>>,
            events: Vec<CallEvent>,
        }

        impl CallProvider for RefreshFailsOnce {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }
            fn call_state(&self) -> Option<CallState> {
                None
            }
            fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
                Ok(())
            }
            fn answer(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn reject(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn hangup(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
                Ok(())
            }
            fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
                match command {
                    CallCommand::RefreshDevices => {
                        if self.refresh_failures_left.get() > 0 {
                            self.refresh_failures_left
                                .set(self.refresh_failures_left.get() - 1);
                            return Err(ProviderError::new("devices not ready"));
                        }
                        self.events.push(CallEvent::Devices(DeviceLists::default()));
                        Ok(())
                    }
                    CallCommand::ListCameras => {
                        self.events.push(CallEvent::Cameras(Vec::new()));
                        Ok(())
                    }
                    _ => Ok(()),
                }
            }
            fn drain_call_events(&mut self) -> Vec<CallEvent> {
                std::mem::take(&mut self.events)
            }
        }

        let work = AccountId("teams-work".into());
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18

[hub_call_devices]
microphone = { device = { key = "mic-usb", name = "Shure MV7" } }
speaker = "system"
camera = "system"
"#,
        )
        .expect("write saved microphone");
        let mut config = xbabel_store::load_config(&path).expect("load");
        config.accounts = vec![AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }];
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.attach_org_library_chat(xbabel_teams::org_chat::TeamsOrgLibraryChat::connected(
            work.clone(),
            Vec::new(),
        ));
        let refresh_failures_left = Rc::new(Cell::new(0));
        hub.attach_call_provider(Box::new(RefreshFailsOnce {
            account_id: work.clone(),
            refresh_failures_left: Rc::clone(&refresh_failures_left),
            events: Vec::new(),
        }));
        hub.refresh_hub_call_devices()
            .expect("card refresh before the call");

        let missing = |hub: &HubController| {
            hub.hub_call_devices_card()
                .rows
                .into_iter()
                .find(|row| row.label == "Mikrofon")
                .expect("microphone row")
                .missing_mark
        };
        assert_eq!(missing(&hub).as_deref(), Some("Nicht verbunden"));

        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Dialing),
        );
        assert_eq!(missing(&hub), None);

        refresh_failures_left.set(1);
        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        assert_eq!(refresh_failures_left.get(), 0);
        assert_eq!(missing(&hub), None);

        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(missing(&hub).as_deref(), Some("Nicht verbunden"));
    }

    #[test]
    fn choosing_the_saved_microphone_writes_nothing_when_the_listed_name_differs() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));
        let attach = |hub: &mut HubController, name: &str| {
            hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
                microphones: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: name.into(),
                }],
                monitors_of_outputs: Vec::new(),
                speakers: Vec::new(),
                cameras: Vec::new(),
            }));
            hub.attach_org_library_call(
                TeamsOrgLibraryCall::connected(
                    work.clone(),
                    FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
                )
                .with_devices_fixture(DeviceLists {
                    inputs: vec![AudioDevice {
                        index: 1,
                        key: "mic-usb".into(),
                        name: name.into(),
                    }],
                    outputs: Vec::new(),
                }),
            );
        };
        attach(&mut hub, "Shure MV7");
        hub.refresh_hub_call_devices().expect("list Shure MV7");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        let mut stored = std::fs::read_to_string(&path).expect("read stored microphone");
        assert!(stored.contains("Shure MV7"), "{stored}");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");

        attach(&mut hub, "Shure MV7 Pro");
        hub.refresh_hub_call_devices()
            .expect("list the same key under another name");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("choose the saved microphone");
        assert_eq!(
            std::fs::read_to_string(&path).expect("read configuration again"),
            stored
        );
    }

    #[test]
    fn sip_call_starts_on_the_saved_speaker_and_microphone() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        let devices = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
    }

    #[test]
    fn a_missing_sip_device_choice_is_the_system_device() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        let devices = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(devices.microphone, DeviceChoice::SystemDefault);
        assert_eq!(devices.speaker, DeviceChoice::SystemDefault);
    }

    #[test]
    fn an_unknown_sip_device_choice_is_the_system_device() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, DeviceLists, SipTransport};
        use xbabel_store::InMemorySecretStore;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work,
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Speaker".into(),
                }],
            }),
        );
        hub.refresh_hub_call_devices().expect("list known devices");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-gone".into()))
            .expect("save unknown microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-gone".into()))
            .expect("save unknown speaker");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        let devices = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(devices.microphone, DeviceChoice::SystemDefault);
        assert_eq!(devices.speaker, DeviceChoice::SystemDefault);
    }

    #[test]
    fn an_unknown_sip_device_choice_is_the_system_device_when_the_catalog_is_empty() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-gone".into()))
            .expect("save unknown microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-gone".into()))
            .expect("save unknown speaker");
        hub.refresh_hub_call_devices()
            .expect("empty device catalog");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        let devices = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(devices.microphone, DeviceChoice::SystemDefault);
        assert_eq!(devices.speaker, DeviceChoice::SystemDefault);
    }

    #[test]
    fn starting_a_sip_call_leaves_hub_text_size() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_text_size(HubTextSize::Larger)
            .expect("larger text");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
    }

    #[test]
    fn changing_the_speaker_during_a_sip_call_leaves_the_saved_hub_call_devices() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.select_call_audio_output(&account_id, DeviceChoice::Device("spk-desk".into()))
            .expect("speaker for this call");

        let live = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(live.speaker, DeviceChoice::Device("spk-desk".into()));
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
    }

    #[test]
    fn changing_the_microphone_during_a_sip_call_leaves_the_saved_hub_call_devices() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.select_call_audio_input(&account_id, DeviceChoice::Device("mic-desk".into()))
            .expect("microphone for this call");

        let live = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(live.microphone, DeviceChoice::Device("mic-desk".into()));
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
    }

    #[test]
    fn a_sip_call_does_not_open_the_saved_camera() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        assert!(!hub.active_call_camera());
        assert_eq!(hub.selected_camera(), &DeviceChoice::SystemDefault);
        assert!(hub.call_cameras().is_empty());
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-usb".into())
        );
    }

    #[test]
    fn a_sip_call_does_not_apply_noise_suppression() {
        use xbabel_core::{NoiseSuppression, SipTransport};
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        assert_eq!(
            hub.call_mic_settings().noise_suppression,
            NoiseSuppression::Auto
        );
    }

    #[test]
    fn a_sip_call_does_not_apply_music_mode() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        assert!(!hub.call_mic_settings().music_mode);
    }

    #[test]
    fn a_teams_call_keeps_the_microphone_speaker_and_camera_path() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(work, FakeOrgCallTransport::recording(Rc::clone(&log)))
                .with_devices_fixture(DeviceLists {
                    inputs: vec![AudioDevice {
                        index: 1,
                        key: "mic-usb".into(),
                        name: "Shure MV7".into(),
                    }],
                    outputs: vec![AudioDevice {
                        index: 1,
                        key: "spk-usb".into(),
                        name: "Jabra Speaker".into(),
                    }],
                })
                .with_cameras_fixture(vec![CameraDevice {
                    key: "cam-usb".into(),
                    name: "USB Camera".into(),
                }]),
        );
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");

        let applied = |name: &str| log.borrow().iter().any(|entry| entry.as_str() == name);
        assert!(applied("select_input:mic-usb"));
        assert!(applied("select_output:spk-usb"));
        assert!(applied("select_camera:cam-usb"));
    }

    #[test]
    fn call_devices_card_rows_carry_microphone_speaker_and_camera() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let card = hub.hub_call_devices_card();
        assert_eq!(
            card.rows.iter().map(|row| row.role).collect::<Vec<_>>(),
            vec![
                HubCallDeviceRole::Microphone,
                HubCallDeviceRole::Speaker,
                HubCallDeviceRole::Camera,
            ]
        );
    }

    #[test]
    fn active_call_picker_lists_the_same_computer_devices_as_the_devices_page() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Camera".into(),
            }],
        }));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work,
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-work".into(),
                    name: "Work Mic".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-work".into(),
                    name: "Work Speaker".into(),
                }],
            })
            .with_cameras_fixture(vec![CameraDevice {
                key: "cam-work".into(),
                name: "Work Camera".into(),
            }]),
        );
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");

        let popover = hub.call_audio_popover_state();
        let input_labels: Vec<String> = popover
            .inputs
            .iter()
            .map(|option| option.label.clone())
            .collect();
        let output_labels: Vec<String> = popover
            .outputs
            .iter()
            .map(|option| option.label.clone())
            .collect();
        let camera_labels: Vec<String> = hub
            .call_camera_picker_options()
            .into_iter()
            .map(|option| option.label)
            .collect();
        assert_eq!(
            input_labels,
            vec!["Systemstandard".to_string(), "Desk Mic".to_string()]
        );
        assert_eq!(
            output_labels,
            vec!["Systemstandard".to_string(), "Desk Speaker".to_string()]
        );
        assert_eq!(
            camera_labels,
            vec![
                "Systemstandard-Kamera".to_string(),
                "Desk Camera".to_string()
            ]
        );

        let card = hub.hub_call_devices_card();
        let row_labels = |name: &str| -> Vec<String> {
            card.rows
                .iter()
                .find(|row| row.label == name)
                .unwrap_or_else(|| panic!("missing {name}"))
                .options
                .iter()
                .map(|option| option.label.clone())
                .collect()
        };
        assert_eq!(
            row_labels("Mikrofon"),
            vec!["Systemstandard".to_string(), "Desk Mic".to_string()]
        );
        assert_eq!(
            row_labels("Lautsprecher"),
            vec!["Systemstandard".to_string(), "Desk Speaker".to_string()]
        );
        assert_eq!(
            row_labels("Kamera"),
            vec![
                "Systemstandard-Kamera".to_string(),
                "Desk Camera".to_string()
            ]
        );
    }

    #[test]
    fn a_sip_call_applies_the_saved_microphone_and_speaker_once_and_leaves_the_camera_closed() {
        use xbabel_core::{AudioDevice, CameraDevice, SipTransport};
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![
                AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Desk Mic".into(),
                },
                AudioDevice {
                    index: 2,
                    key: "mic-headset".into(),
                    name: "Headset".into(),
                },
            ],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "Desk Camera".into(),
            }],
        }));
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");

        let devices = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
        assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
        let popover = hub.call_audio_popover_state();
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Desk Mic" && option.selected)
        );
        assert!(
            popover
                .outputs
                .iter()
                .any(|option| option.label == "Desk Speaker" && option.selected)
        );
        assert!(!hub.active_call_camera());
        assert_eq!(hub.selected_camera(), &DeviceChoice::SystemDefault);
        let cameras = hub.call_camera_picker_options();
        assert!(
            cameras
                .iter()
                .any(|option| option.label == "Desk Camera" && !option.selected)
        );

        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.select_call_audio_input(&account_id, DeviceChoice::Device("mic-headset".into()))
            .expect("microphone for this call");
        hub.apply_call_event(
            account_id,
            xbabel_core::CallEvent::State(CallState::Connected),
        );

        let later = hub.sip_call_devices().expect("sip call devices");
        assert_eq!(
            later.microphone,
            DeviceChoice::Device("mic-headset".into())
        );
        assert_eq!(later.speaker, DeviceChoice::Device("spk-usb".into()));
        assert!(!hub.active_call_camera());
        assert_eq!(hub.selected_camera(), &DeviceChoice::SystemDefault);
    }

    #[test]
    fn a_native_teams_call_applies_the_saved_microphone_speaker_and_camera_once() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice, ConversationKind, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "Desk Camera".into(),
            }],
        }));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-other".into(),
                    name: "Other Mic".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-other".into(),
                    name: "Other Speaker".into(),
                }],
            })
            .with_cameras_fixture(vec![CameraDevice {
                key: "cam-other".into(),
                name: "Other Camera".into(),
            }]),
        );
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");

        let selects = |name: &str| {
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == name)
                .count()
        };
        assert_eq!(selects("select_input:mic-usb"), 1);
        assert_eq!(selects("select_output:spk-usb"), 1);
        assert_eq!(selects("select_camera:cam-usb"), 1);
        assert_eq!(selects("select_input:default"), 0);
        assert_eq!(selects("select_camera:default"), 0);

        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(selects("select_input:mic-usb"), 1);
        assert_eq!(selects("select_output:spk-usb"), 1);
        assert_eq!(selects("select_camera:cam-usb"), 1);
    }

    #[test]
    fn a_teams_org_meeting_applies_the_saved_microphone_speaker_and_camera_once() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice, DeviceLists, MeetingPlatform};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "Desk Camera".into(),
            }],
        }));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-other".into(),
                    name: "Other Mic".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-other".into(),
                    name: "Other Speaker".into(),
                }],
            })
            .with_cameras_fixture(vec![CameraDevice {
                key: "cam-other".into(),
                name: "Other Camera".into(),
            }]),
        );
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.cached_events.push(UnifiedEvent {
            id: "work-meet".into(),
            title: "Townhall".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![work.clone()],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/org-room".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting("work-meet", 11)
            .expect("Teams Org meeting joins as a Call");

        let selects = |name: &str| {
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == name)
                .count()
        };
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert!(hub.active_stage().is_none());
        assert_eq!(selects("select_input:mic-usb"), 1);
        assert_eq!(selects("select_output:spk-usb"), 1);
        assert_eq!(selects("select_camera:cam-usb"), 1);

        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(selects("select_input:mic-usb"), 1);
        assert_eq!(selects("select_output:spk-usb"), 1);
        assert_eq!(selects("select_camera:cam-usb"), 1);
    }

    #[test]
    fn a_meeting_stage_applies_none_of_the_saved_devices() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice, MeetingPlatform};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "Desk Camera".into(),
            }],
        }));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            work.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");
        hub.cached_events.push(UnifiedEvent {
            id: "meet".into(),
            title: "Standup".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![work.clone()],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::GoogleMeet,
                url: "https://meet.google.com/abc-defg-hij".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting("meet", 11)
            .expect("Google Meet stays a MeetingStage");

        let applied = |name: &str| log.borrow().iter().any(|entry| entry.as_str() == name);
        assert!(hub.call_banner().is_none());
        assert_eq!(
            hub.active_stage().map(|stage| stage.link.platform),
            Some(MeetingPlatform::GoogleMeet)
        );
        assert!(!applied("select_input:mic-usb"));
        assert!(!applied("select_output:spk-usb"));
        assert!(!applied("select_camera:cam-usb"));
        assert!(!applied("select_input:default"));
        assert!(!applied("select_output:default"));
        assert!(!applied("select_camera:default"));
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-usb".into())
        );
    }

    #[test]
    fn a_missing_saved_microphone_applies_the_system_default_and_keeps_the_speaker() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, ConversationKind, DeviceLists};
        use xbabel_store::InMemorySecretStore;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: Vec::new(),
        }));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work,
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-gone".into(),
                    name: "Gone Mic".into(),
                }],
                outputs: vec![AudioDevice {
                    index: 1,
                    key: "spk-other".into(),
                    name: "Other Speaker".into(),
                }],
            }),
        );
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-gone".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");

        let applied = |name: &str| log.borrow().iter().any(|entry| entry.as_str() == name);
        assert!(applied("select_input:default"));
        assert!(!applied("select_input:mic-gone"));
        assert!(applied("select_output:spk-usb"));
        assert!(!applied("select_output:default"));
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-gone".into())
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
        let raw = std::fs::read_to_string(&path).expect("read config");
        assert!(raw.contains("mic-gone"), "{raw}");
        assert!(raw.contains("spk-usb"), "{raw}");
        let card = hub.hub_call_devices_card();
        let speaker = card
            .rows
            .iter()
            .find(|row| row.label == "Lautsprecher")
            .expect("speaker row");
        let saved_speaker = speaker
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved speaker");
        assert_eq!(saved_speaker.label, "Desk Speaker");
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let saved_microphone = microphone
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone");
        assert_eq!(saved_microphone.label, "mic-gone");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Nicht verbunden"));
    }

    #[test]
    fn a_choice_in_the_call_changes_the_live_device_and_leaves_hub_call_devices() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, ConversationKind};
        use xbabel_store::InMemorySecretStore;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let work = AccountId("teams-work".into());
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            config,
            Some(path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![
                AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Desk Mic".into(),
                },
                AudioDevice {
                    index: 2,
                    key: "mic-headset".into(),
                    name: "Headset".into(),
                },
            ],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: Vec::new(),
        }));
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            work.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_hub_call_devices().expect("load the computer");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        let stored = std::fs::read_to_string(&path).expect("read stored HubCallDevices");
        hub.refresh_live_inbox();
        hub.place_call("19:ada@unq.gbl.spaces").expect("call");
        hub.select_call_audio_input(&work, DeviceChoice::Device("mic-headset".into()))
            .expect("microphone for this call");

        let popover = hub.call_audio_popover_state();
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Headset" && option.selected)
        );
        assert!(
            popover
                .inputs
                .iter()
                .any(|option| option.label == "Desk Mic" && !option.selected)
        );
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        let selected = microphone
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone");
        assert_eq!(selected.label, "Desk Mic");
        let speaker = card
            .rows
            .iter()
            .find(|row| row.label == "Lautsprecher")
            .expect("speaker row");
        let saved_speaker = speaker
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved speaker");
        assert_eq!(saved_speaker.label, "Desk Speaker");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
        let after_call = std::fs::read_to_string(&path).expect("read config after the call");
        assert_eq!(
            after_call,
            stored.replacen(
                "launch_section = \"today\"",
                "launch_section = \"calls\"",
                1
            )
        );
    }

    fn microphone_labels(card: &HubCallDevicesCard) -> Vec<&str> {
        card.rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row")
            .options
            .iter()
            .map(|option| option.label.as_str())
            .collect()
    }

    #[test]
    fn saved_noise_suppression_and_music_mode_apply_once_when_the_call_connects() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::NoiseSuppression;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(xbabel_core::DeviceLists::default()),
        );
        hub.set_hub_noise_suppression(NoiseSuppression::Low)
            .expect("save noise");
        hub.set_hub_music_mode(true).expect("save music");
        let count = |log: &Rc<RefCell<Vec<String>>>| {
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == "set_mic_settings:low:true")
                .count()
        };
        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Dialing),
        );
        assert_eq!(count(&log), 0);
        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        assert_eq!(count(&log), 1);
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert_eq!(count(&log), 1);
    }

    #[test]
    fn saved_mirror_applies_when_the_call_connects() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(xbabel_core::DeviceLists::default()),
        );
        hub.set_hub_mirror_self_view(false).expect("save mirror");
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert!(!hub.call_self_view_mirrored());
    }

    #[test]
    fn a_mic_change_during_the_call_leaves_saved_noise_and_music() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{MicSettings, NoiseSuppression};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(xbabel_core::DeviceLists::default()),
        );
        hub.set_hub_noise_suppression(NoiseSuppression::Low)
            .expect("save noise");
        hub.set_hub_music_mode(true).expect("save music");
        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        hub.set_call_mic_settings(
            &work,
            MicSettings {
                noise_suppression: NoiseSuppression::Auto,
                music_mode: false,
            },
        )
        .expect("live mic change");
        assert_eq!(hub.hub_noise_suppression(), NoiseSuppression::Low);
        assert!(hub.hub_music_mode());
    }

    #[test]
    fn a_mirror_change_during_the_call_stays_and_leaves_the_saved_mirror() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(xbabel_core::DeviceLists::default()),
        );
        hub.set_hub_mirror_self_view(false).expect("save mirror");
        hub.apply_call_event(
            work.clone(),
            xbabel_core::CallEvent::State(CallState::Connected),
        );
        hub.set_call_self_view_mirrored(true);
        assert!(hub.call_self_view_mirrored());
        assert!(!hub.hub_mirror_self_view());
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert!(hub.call_self_view_mirrored());
        assert!(!hub.hub_mirror_self_view());
    }

    #[test]
    fn device_check_starts_with_no_account_and_leaves_the_call_free() {
        use xbabel_core::{AudioDevice, CameraDevice};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(hub.config().accounts.is_empty());
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 2,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Cam".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-desk".into()),
        )
        .expect("save speaker");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        let idle = hub.device_check();
        assert!(!idle.running);
        assert!(idle.microphone_to_speaker.is_none());
        assert!(!idle.camera_open);
        hub.start_device_check();
        let check = hub.device_check();
        assert!(check.running);
        assert_eq!(
            check.microphone_to_speaker,
            Some(DeviceCheckPlayback {
                microphone: DeviceChoice::Device("mic-desk".into()),
                speaker: DeviceChoice::Device("spk-desk".into()),
            })
        );
        assert!(check.camera_open);
        assert!(hub.config().accounts.is_empty());
        assert!(hub.active_call_account().is_none());
        assert!(hub.call_bar().is_none());
        assert!(hub.active_call_conversation_id().is_none());
    }

    #[test]
    fn device_check_picture_follows_the_saved_mirror_and_leaves_processing_on_the_call() {
        use xbabel_core::{AudioDevice, CameraDevice, MicSettings, NoiseSuppression};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 2,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Cam".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.set_hub_mirror_self_view(false).expect("save mirror");
        hub.set_hub_noise_suppression(NoiseSuppression::Low)
            .expect("save noise");
        hub.set_hub_music_mode(true).expect("save music");
        let call_processing = hub.call_mic_settings();
        hub.start_device_check();
        assert_eq!(
            hub.device_check().picture,
            Some(DeviceCheckPicture {
                camera: DeviceChoice::Device("cam-desk".into()),
                mirrored: false,
            })
        );
        assert_eq!(hub.hub_noise_suppression(), NoiseSuppression::Low);
        assert!(hub.hub_music_mode());
        assert_eq!(
            hub.call_mic_settings(),
            MicSettings {
                noise_suppression: NoiseSuppression::Auto,
                music_mode: false,
            }
        );
        assert_eq!(hub.call_mic_settings(), call_processing);
    }

    #[test]
    fn device_check_says_the_microphone_can_pick_up_the_speaker() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert!(hub.device_check().feedback.is_none());
        hub.start_device_check();
        assert!(hub.device_check().microphone_to_speaker.is_some());
        assert_eq!(
            hub.device_check().feedback.as_deref(),
            Some("Das Mikrofon kann den Lautsprecher aufnehmen")
        );
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.device_check().feedback.as_deref(),
            Some("The microphone can pick up the speaker")
        );
    }

    #[test]
    fn stop_check_ends_the_device_check_and_leaves_hub_call_devices() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-desk".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-desk".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-desk".into()))
            .expect("save camera");
        hub.start_device_check();
        assert_eq!(hub.device_check().button_label, "Prüfung beenden");
        assert!(hub.device_check().picture.is_some());
        hub.stop_device_check();
        let check = hub.device_check();
        assert!(!check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(!check.camera_open);
        assert!(check.picture.is_none());
        assert!(check.feedback.is_none());
        assert_eq!(check.button_label, "Geräteprüfung");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-desk".into())
        );
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-desk".into())
        );
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-desk".into())
        );
        hub.resolve_interface_language("en");
        hub.start_device_check();
        assert_eq!(hub.device_check().button_label, "Stop check");
        hub.stop_device_check();
        assert_eq!(hub.device_check().button_label, "Device check");
        assert!(hub.device_check().picture.is_none());
    }

    #[test]
    fn leaving_gerate_ends_the_device_check() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.select_settings_area(SettingsArea::Devices);
        hub.start_device_check();
        hub.select_settings_area(SettingsArea::Devices);
        assert!(hub.device_check().running);
        hub.select_settings_area(SettingsArea::Hub);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
        let check = hub.device_check();
        assert!(!check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(!check.camera_open);
        assert!(check.picture.is_none());
        hub.select_settings_area(SettingsArea::Devices);
        hub.start_device_check();
        hub.set_settings_search_query("Sprache");
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::InterfaceLanguage));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
        assert!(!hub.device_check().running);
        assert!(hub.device_check().microphone_to_speaker.is_none());
    }

    #[test]
    fn changing_the_hub_section_ends_the_device_check_and_releases_the_computer() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice};

        struct ReleasingComputer {
            log: Rc<RefCell<Vec<String>>>,
        }

        impl ComputerCallDeviceSource for ReleasingComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: vec![AudioDevice {
                        index: 1,
                        key: "mic-desk".into(),
                        name: "Desk Mic".into(),
                    }],
                    monitors_of_outputs: Vec::new(),
                    speakers: vec![AudioDevice {
                        index: 2,
                        key: "spk-desk".into(),
                        name: "Desk Speaker".into(),
                    }],
                    cameras: vec![CameraDevice {
                        key: "cam-desk".into(),
                        name: "Desk Cam".into(),
                    }],
                }
            }

            fn release_check(&mut self) {
                self.log.borrow_mut().push("released".into());
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.install_computer_call_devices(Box::new(ReleasingComputer {
            log: Rc::clone(&log),
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_section(HubSection::Settings);
        hub.select_settings_area(SettingsArea::Devices);
        hub.start_device_check();
        assert!(hub.device_check().running);
        assert!(log.borrow().is_empty());
        hub.set_section(HubSection::Chats);
        assert_eq!(hub.section(), HubSection::Chats);
        let check = hub.device_check();
        assert!(!check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(!check.camera_open);
        assert_eq!(log.borrow().as_slice(), ["released".to_string()]);
    }

    #[test]
    fn search_for_the_device_check_button_misses_and_mikrofon_still_opens_gerate() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.device_check().button_label, "Geräteprüfung");
        hub.set_settings_search_query("Geräteprüfung");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("Device check");
        assert!(hub.settings_search_hits().is_empty());
        hub.select_settings_area(SettingsArea::Accounts);
        hub.set_settings_search_query("Mikrofon");
        let hits = hub.settings_search_hits();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].area, SettingsArea::Devices);
        assert_eq!(hits[0].field, Some(SettingsField::HubCallMicrophone));
        assert_eq!(hits[0].label, "Mikrofon");
        hub.choose_settings_search_hit(
            SettingsArea::Devices,
            Some(SettingsField::HubCallMicrophone),
        );
        assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
        assert_eq!(
            hub.selected_settings_field(),
            Some(SettingsField::HubCallMicrophone)
        );
        hub.resolve_interface_language("en");
        assert_eq!(hub.device_check().button_label, "Device check");
        hub.set_settings_search_query("Device check");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("Geräteprüfung");
        assert!(hub.settings_search_hits().is_empty());
    }

    #[test]
    fn device_check_keeps_the_microphone_speaker_camera_and_call_controls() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.start_device_check();
        assert!(hub.device_check().running);
        let card = hub.hub_call_devices_card();
        let labels: Vec<&str> = card.rows.iter().map(|row| row.label.as_str()).collect();
        assert_eq!(labels, vec!["Mikrofon", "Lautsprecher", "Kamera"]);
        assert_eq!(card.refresh_label, "Geräte aktualisieren");
        assert_eq!(
            hub.settings_field_label(SettingsField::NoiseSuppression),
            "Rauschunterdrückung"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::MusicMode),
            "Music Mode"
        );
        assert_eq!(
            hub.settings_field_label(SettingsField::MirrorSelfView),
            "Spiegel"
        );
        let fields = hub.settings_fields(SettingsArea::Devices);
        assert!(fields.contains(&SettingsField::HubCallMicrophone));
        assert!(fields.contains(&SettingsField::HubCallSpeaker));
        assert!(fields.contains(&SettingsField::HubCallCamera));
        assert!(fields.contains(&SettingsField::NoiseSuppression));
        assert!(fields.contains(&SettingsField::MusicMode));
        assert!(fields.contains(&SettingsField::MirrorSelfView));
    }

    #[test]
    fn ui_settings_draws_the_device_check_and_main_starts_and_stops_it() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.start_device_check();
        assert_eq!(hub.device_check().button_label, "Prüfung beenden");
        assert!(hub.device_check().picture.is_some());
        hub.stop_device_check();
        assert!(hub.device_check().picture.is_none());
        assert_eq!(hub.device_check().button_label, "Geräteprüfung");
        let ui_settings = include_str!("../ui_settings.rs");
        let main = include_str!("../main.rs");
        assert!(
            ui_settings.contains("device_check()"),
            "ui_settings.rs does not draw the DeviceCheck from the Hub"
        );
        assert!(
            ui_settings.contains("picture.mirrored"),
            "ui_settings.rs does not draw the picture from the Hub model"
        );
        assert!(
            main.contains("start_device_check()"),
            "main.rs does not start the DeviceCheck"
        );
        assert!(
            main.contains("stop_device_check()"),
            "main.rs does not stop the DeviceCheck"
        );
    }

    #[test]
    fn a_running_call_refuses_the_device_check() {
        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert!(hub.active_call_account().is_some());
        hub.start_device_check();
        let check = hub.device_check();
        assert!(!check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(!check.camera_open);
        assert_eq!(check.sentence.as_deref(), Some("Die Geräte sind im Anruf"));
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.device_check().sentence.as_deref(),
            Some("The devices are in the call")
        );
        assert!(!hub.device_check().running);
    }

    #[test]
    fn a_call_that_becomes_active_ends_the_device_check_before_applying_hub_call_devices() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        struct ReleasingComputer {
            log: Rc<RefCell<Vec<String>>>,
            microphones: Vec<AudioDevice>,
            speakers: Vec<AudioDevice>,
            cameras: Vec<CameraDevice>,
        }

        impl ComputerCallDeviceSource for ReleasingComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: self.microphones.clone(),
                    monitors_of_outputs: Vec::new(),
                    speakers: self.speakers.clone(),
                    cameras: self.cameras.clone(),
                }
            }

            fn release_check(&mut self) {
                self.log.borrow_mut().push("released".into());
            }
        }

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.install_computer_call_devices(Box::new(ReleasingComputer {
            log: Rc::clone(&log),
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-usb".into(),
                name: "Desk Mic".into(),
            }],
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-usb".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-usb".into(),
                name: "Desk Camera".into(),
            }],
        }));
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-usb".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-usb".into()),
        )
        .expect("save speaker");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-usb".into()),
        )
        .expect("save camera");
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(xbabel_core::DeviceLists::default()),
        );
        hub.start_device_check();
        assert!(hub.device_check().running);
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        let check = hub.device_check();
        assert!(!check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(!check.camera_open);
        let entries = log.borrow();
        let released = entries.iter().position(|entry| entry == "released");
        let applied = entries
            .iter()
            .position(|entry| entry == "select_input:mic-usb");
        assert!(
            released.is_some_and(|release| applied.is_some_and(|select| release < select)),
            "the check must release before the Call applies HubCallDevices, log={entries:?}"
        );
    }

    #[test]
    fn a_device_check_with_no_camera_opens_audio_and_leaves_the_camera_closed() {
        use xbabel_core::AudioDevice;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 2,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-desk".into()),
        )
        .expect("save speaker");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(check.running);
        assert_eq!(
            check.microphone_to_speaker,
            Some(DeviceCheckPlayback {
                microphone: DeviceChoice::Device("mic-desk".into()),
                speaker: DeviceChoice::Device("spk-desk".into()),
            })
        );
        assert!(!check.camera_open);
        assert!(check.picture.is_none());
    }

    #[test]
    fn a_device_check_with_no_microphone_or_speaker_opens_the_camera_and_leaves_audio_closed() {
        use xbabel_core::CameraDevice;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Cam".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(check.feedback.is_none());
        assert!(check.camera_open);
        assert_eq!(
            check.picture,
            Some(DeviceCheckPicture {
                camera: DeviceChoice::Device("cam-desk".into()),
                mirrored: true,
            })
        );
    }

    #[test]
    fn a_device_check_with_no_openable_role_does_not_start() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(!check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(!check.camera_open);
        assert_eq!(check.button_label, "Geräteprüfung");
    }

    #[test]
    fn a_refused_camera_permission_keeps_the_key_and_runs_the_other_roles() {
        use xbabel_core::{AudioDevice, CameraDevice};

        struct PermissionComputer {
            microphones: Vec<AudioDevice>,
            speakers: Vec<AudioDevice>,
            cameras: Vec<CameraDevice>,
        }

        impl ComputerCallDeviceSource for PermissionComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: self.microphones.clone(),
                    monitors_of_outputs: Vec::new(),
                    speakers: self.speakers.clone(),
                    cameras: self.cameras.clone(),
                }
            }

            fn permits(&mut self, role: HubCallDeviceRole) -> bool {
                role != HubCallDeviceRole::Camera
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(PermissionComputer {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            speakers: vec![AudioDevice {
                index: 2,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Cam".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-desk".into()),
        )
        .expect("save speaker");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(check.running);
        assert!(!check.camera_open);
        assert!(check.picture.is_none());
        assert_eq!(
            check.microphone_to_speaker,
            Some(DeviceCheckPlayback {
                microphone: DeviceChoice::Device("mic-desk".into()),
                speaker: DeviceChoice::Device("spk-desk".into()),
            })
        );
        assert_eq!(
            check.sentence.as_deref(),
            Some("Die Freigabe für Mikrofon oder Kamera fehlt")
        );
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-desk".into())
        );
        let card = hub.hub_call_devices_card();
        let camera = card
            .rows
            .iter()
            .find(|row| row.label == "Kamera")
            .expect("camera row");
        let selected = camera
            .options
            .iter()
            .find(|option| option.selected)
            .expect("selected camera");
        assert_eq!(selected.choice, DeviceChoice::SystemDefault);
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.device_check().sentence.as_deref(),
            Some("Microphone or camera permission is missing")
        );
    }

    #[test]
    fn a_refused_camera_on_a_camera_only_computer_stays_idle_with_the_permission_sentence() {
        use xbabel_core::CameraDevice;

        struct PermissionComputer;

        impl ComputerCallDeviceSource for PermissionComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: Vec::new(),
                    monitors_of_outputs: Vec::new(),
                    speakers: Vec::new(),
                    cameras: vec![CameraDevice {
                        key: "cam-desk".into(),
                        name: "Desk Cam".into(),
                    }],
                }
            }

            fn permits(&mut self, role: HubCallDeviceRole) -> bool {
                role != HubCallDeviceRole::Camera
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(PermissionComputer));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(!check.running);
        assert!(!check.camera_open);
        assert!(check.picture.is_none());
        assert!(check.microphone_to_speaker.is_none());
        assert_eq!(check.button_label, "Geräteprüfung");
        assert_eq!(
            check.sentence.as_deref(),
            Some("Die Freigabe für Mikrofon oder Kamera fehlt")
        );
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-desk".into())
        );
        let card = hub.hub_call_devices_card();
        let camera = card
            .rows
            .iter()
            .find(|row| row.label == "Kamera")
            .expect("camera row");
        let selected = camera
            .options
            .iter()
            .find(|option| option.selected)
            .expect("selected camera");
        assert_eq!(selected.choice, DeviceChoice::SystemDefault);
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.device_check().sentence.as_deref(),
            Some("Microphone or camera permission is missing")
        );
        let english = hub.hub_call_devices_card();
        let camera = english
            .rows
            .iter()
            .find(|row| row.label == "Camera")
            .expect("camera row");
        let selected = camera
            .options
            .iter()
            .find(|option| option.selected)
            .expect("selected camera");
        assert_eq!(selected.choice, DeviceChoice::SystemDefault);
    }

    #[test]
    fn a_busy_camera_keeps_the_saved_row_and_runs_the_other_roles() {
        use xbabel_core::{AudioDevice, CameraDevice};

        struct BusyComputer {
            microphones: Vec<AudioDevice>,
            speakers: Vec<AudioDevice>,
            cameras: Vec<CameraDevice>,
        }

        impl ComputerCallDeviceSource for BusyComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: self.microphones.clone(),
                    monitors_of_outputs: Vec::new(),
                    speakers: self.speakers.clone(),
                    cameras: self.cameras.clone(),
                }
            }

            fn busy(&mut self, role: HubCallDeviceRole) -> bool {
                role == HubCallDeviceRole::Camera
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(BusyComputer {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            speakers: vec![AudioDevice {
                index: 2,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Cam".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-desk".into()),
        )
        .expect("save speaker");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(check.running);
        assert!(!check.camera_open);
        assert!(check.picture.is_none());
        assert_eq!(
            check.microphone_to_speaker,
            Some(DeviceCheckPlayback {
                microphone: DeviceChoice::Device("mic-desk".into()),
                speaker: DeviceChoice::Device("spk-desk".into()),
            })
        );
        assert_eq!(
            check.sentence.as_deref(),
            Some("Das Gerät wird bereits verwendet")
        );
        let card = hub.hub_call_devices_card();
        let camera = card
            .rows
            .iter()
            .find(|row| row.label == "Kamera")
            .expect("camera row");
        let selected = camera
            .options
            .iter()
            .find(|option| option.selected)
            .expect("selected camera");
        assert_eq!(selected.choice, DeviceChoice::Device("cam-desk".into()));
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.device_check().sentence.as_deref(),
            Some("The device is in use")
        );
    }

    #[test]
    fn a_busy_camera_on_a_camera_only_computer_stays_idle_with_the_busy_sentence() {
        use xbabel_core::CameraDevice;

        struct BusyComputer;

        impl ComputerCallDeviceSource for BusyComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: Vec::new(),
                    monitors_of_outputs: Vec::new(),
                    speakers: Vec::new(),
                    cameras: vec![CameraDevice {
                        key: "cam-desk".into(),
                        name: "Desk Cam".into(),
                    }],
                }
            }

            fn busy(&mut self, role: HubCallDeviceRole) -> bool {
                role == HubCallDeviceRole::Camera
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(BusyComputer));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(!check.running);
        assert!(!check.camera_open);
        assert!(check.picture.is_none());
        assert!(check.microphone_to_speaker.is_none());
        assert_eq!(check.button_label, "Geräteprüfung");
        assert_eq!(
            check.sentence.as_deref(),
            Some("Das Gerät wird bereits verwendet")
        );
        assert_eq!(
            hub.hub_call_devices().camera,
            DeviceChoice::Device("cam-desk".into())
        );
        let card = hub.hub_call_devices_card();
        let camera = card
            .rows
            .iter()
            .find(|row| row.label == "Kamera")
            .expect("camera row");
        let selected = camera
            .options
            .iter()
            .find(|option| option.selected)
            .expect("selected camera");
        assert_eq!(selected.choice, DeviceChoice::Device("cam-desk".into()));
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.device_check().sentence.as_deref(),
            Some("The device is in use")
        );
        let english = hub.hub_call_devices_card();
        let camera = english
            .rows
            .iter()
            .find(|row| row.label == "Camera")
            .expect("camera row");
        let selected = camera
            .options
            .iter()
            .find(|option| option.selected)
            .expect("selected camera");
        assert_eq!(selected.choice, DeviceChoice::Device("cam-desk".into()));
    }

    #[test]
    fn a_busy_speaker_closes_audio_shows_the_busy_sentence_and_keeps_the_camera() {
        use xbabel_core::{AudioDevice, CameraDevice};

        struct BusySpeaker {
            microphones: Vec<AudioDevice>,
            speakers: Vec<AudioDevice>,
            cameras: Vec<CameraDevice>,
        }

        impl ComputerCallDeviceSource for BusySpeaker {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: self.microphones.clone(),
                    monitors_of_outputs: Vec::new(),
                    speakers: self.speakers.clone(),
                    cameras: self.cameras.clone(),
                }
            }

            fn busy(&mut self, role: HubCallDeviceRole) -> bool {
                role == HubCallDeviceRole::Speaker
            }
        }

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(BusySpeaker {
            microphones: vec![AudioDevice {
                index: 1,
                key: "mic-desk".into(),
                name: "Desk Mic".into(),
            }],
            speakers: vec![AudioDevice {
                index: 2,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Cam".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-desk".into()),
        )
        .expect("save speaker");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.start_device_check();
        let check = hub.device_check();
        assert!(check.running);
        assert!(check.microphone_to_speaker.is_none());
        assert!(check.feedback.is_none());
        assert!(check.camera_open);
        assert_eq!(
            check.picture,
            Some(DeviceCheckPicture {
                camera: DeviceChoice::Device("cam-desk".into()),
                mirrored: true,
            })
        );
        assert_eq!(
            check.sentence.as_deref(),
            Some("Das Gerät wird bereits verwendet")
        );
        let card = hub.hub_call_devices_card();
        let speaker = card
            .rows
            .iter()
            .find(|row| row.label == "Lautsprecher")
            .expect("speaker row");
        let selected = speaker
            .options
            .iter()
            .find(|option| option.selected)
            .expect("selected speaker");
        assert_eq!(selected.choice, DeviceChoice::Device("spk-desk".into()));
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.device_check().sentence.as_deref(),
            Some("The device is in use")
        );
        assert!(hub.device_check().camera_open);
        assert!(hub.device_check().microphone_to_speaker.is_none());
    }

    #[test]
    fn unplugging_the_microphone_during_the_check_uses_the_system_default() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice};

        struct UnplugComputer {
            microphones: Rc<RefCell<Vec<AudioDevice>>>,
            speakers: Vec<AudioDevice>,
            cameras: Vec<CameraDevice>,
        }

        impl ComputerCallDeviceSource for UnplugComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: self.microphones.borrow().clone(),
                    monitors_of_outputs: Vec::new(),
                    speakers: self.speakers.clone(),
                    cameras: self.cameras.clone(),
                }
            }
        }

        let microphones = Rc::new(RefCell::new(vec![AudioDevice {
            index: 1,
            key: "mic-desk".into(),
            name: "Desk Mic".into(),
        }]));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.install_computer_call_devices(Box::new(UnplugComputer {
            microphones: Rc::clone(&microphones),
            speakers: vec![AudioDevice {
                index: 2,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: vec![CameraDevice {
                key: "cam-desk".into(),
                name: "Desk Cam".into(),
            }],
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-desk".into()),
        )
        .expect("save speaker");
        hub.start_device_check();
        assert_eq!(
            hub.device_check().microphone_to_speaker,
            Some(DeviceCheckPlayback {
                microphone: DeviceChoice::Device("mic-desk".into()),
                speaker: DeviceChoice::Device("spk-desk".into()),
            })
        );
        microphones.borrow_mut().clear();
        hub.refresh_hub_call_devices().expect("unplug");
        let check = hub.device_check();
        assert!(check.running);
        assert_eq!(
            check.microphone_to_speaker,
            Some(DeviceCheckPlayback {
                microphone: DeviceChoice::SystemDefault,
                speaker: DeviceChoice::Device("spk-desk".into()),
            })
        );
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-desk".into())
        );
        let card = hub.hub_call_devices_card();
        let microphone = card
            .rows
            .iter()
            .find(|row| row.label == "Mikrofon")
            .expect("microphone row");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Nicht verbunden"));
        let selected = microphone
            .options
            .iter()
            .find(|option| option.selected)
            .expect("saved microphone");
        assert_eq!(selected.label, "Desk Mic");
        hub.resolve_interface_language("en");
        let english = hub.hub_call_devices_card();
        let microphone = english
            .rows
            .iter()
            .find(|row| row.label == "Microphone")
            .expect("microphone row");
        assert_eq!(microphone.missing_mark.as_deref(), Some("Not connected"));
    }

    #[test]
    fn choosing_another_microphone_during_the_check_saves_and_reports_it() {
        use xbabel_core::AudioDevice;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.install_computer_call_devices(Box::new(FixedComputerCallDevices {
            microphones: vec![
                AudioDevice {
                    index: 1,
                    key: "mic-desk".into(),
                    name: "Desk Mic".into(),
                },
                AudioDevice {
                    index: 2,
                    key: "mic-headset".into(),
                    name: "Headset".into(),
                },
            ],
            monitors_of_outputs: Vec::new(),
            speakers: vec![AudioDevice {
                index: 1,
                key: "spk-desk".into(),
                name: "Desk Speaker".into(),
            }],
            cameras: Vec::new(),
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Speaker,
            DeviceChoice::Device("spk-desk".into()),
        )
        .expect("save speaker");
        hub.start_device_check();
        assert_eq!(
            hub.device_check()
                .microphone_to_speaker
                .expect("audio")
                .microphone,
            DeviceChoice::Device("mic-desk".into())
        );
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-headset".into()),
        )
        .expect("save the new microphone");
        assert_eq!(
            hub.hub_call_devices().microphone,
            DeviceChoice::Device("mic-headset".into())
        );
        let check = hub.device_check();
        assert!(check.running);
        assert_eq!(
            check.microphone_to_speaker,
            Some(DeviceCheckPlayback {
                microphone: DeviceChoice::Device("mic-headset".into()),
                speaker: DeviceChoice::Device("spk-desk".into()),
            })
        );
    }

    #[test]
    fn device_check_opens_saved_roles_on_the_computer_and_stop_releases_them() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, CameraDevice};

        struct OpeningComputer {
            log: Rc<RefCell<Vec<String>>>,
        }

        impl ComputerCallDeviceSource for OpeningComputer {
            fn list(&mut self) -> ComputerCallDeviceList {
                ComputerCallDeviceList {
                    microphones: vec![AudioDevice {
                        index: 1,
                        key: "mic-desk".into(),
                        name: "Desk Mic".into(),
                    }],
                    monitors_of_outputs: Vec::new(),
                    speakers: vec![AudioDevice {
                        index: 2,
                        key: "spk-desk".into(),
                        name: "Desk Speaker".into(),
                    }],
                    cameras: vec![CameraDevice {
                        key: "cam-desk".into(),
                        name: "Desk Cam".into(),
                    }],
                }
            }

            fn open_role(&mut self, role: HubCallDeviceRole, choice: DeviceChoice) {
                let role = match role {
                    HubCallDeviceRole::Microphone => "microphone",
                    HubCallDeviceRole::Speaker => "speaker",
                    HubCallDeviceRole::Camera => "camera",
                };
                let choice = match choice {
                    DeviceChoice::SystemDefault => "system".to_owned(),
                    DeviceChoice::Device(key) => key,
                };
                self.log.borrow_mut().push(format!("open {role} {choice}"));
            }

            fn release_check(&mut self) {
                self.log.borrow_mut().push("released".into());
            }
        }

        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.install_computer_call_devices(Box::new(OpeningComputer {
            log: Rc::clone(&log),
        }));
        hub.refresh_hub_call_devices().expect("list");
        hub.set_hub_call_device(
            HubCallDeviceRole::Microphone,
            DeviceChoice::Device("mic-desk".into()),
        )
        .expect("save microphone");
        hub.set_hub_call_device(
            HubCallDeviceRole::Camera,
            DeviceChoice::Device("cam-desk".into()),
        )
        .expect("save camera");
        hub.select_settings_area(SettingsArea::Devices);
        hub.start_device_check();
        assert!(hub.device_check().running);
        assert_eq!(
            log.borrow().as_slice(),
            [
                "open microphone mic-desk".to_string(),
                "open speaker system".to_string(),
                "open camera cam-desk".to_string(),
            ]
        );
        hub.stop_device_check();
        assert!(!hub.device_check().running);
        assert_eq!(log.borrow().last().map(String::as_str), Some("released"));
        hub.start_device_check();
        hub.select_settings_area(SettingsArea::Hub);
        assert!(!hub.device_check().running);
        assert_eq!(log.borrow().last().map(String::as_str), Some("released"));
        hub.select_settings_area(SettingsArea::Devices);
        hub.start_device_check();
        assert!(hub.device_check().running);
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        assert!(!hub.device_check().running);
        assert_eq!(log.borrow().last().map(String::as_str), Some("released"));
    }

    #[test]
    fn ui_settings_shows_the_hub_device_check_sentence_on_gerate() {
        let work = AccountId("teams-work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        hub.apply_call_event(work, xbabel_core::CallEvent::State(CallState::Connected));
        hub.start_device_check();
        assert_eq!(
            hub.device_check().sentence.as_deref(),
            Some("Die Geräte sind im Anruf")
        );
        let ui_settings = include_str!("../ui_settings.rs");
        assert!(
            ui_settings.contains("check.sentence"),
            "ui_settings.rs does not show the Hub DeviceCheck sentence on Geräte"
        );
    }
    #[test]
    fn a_device_check_reads_the_saved_devices_and_is_not_a_call() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
            .expect("save camera");

        let card = hub.hub_call_devices_card();
        let selected = |role: HubCallDeviceRole| {
            card.rows
                .iter()
                .find(|row| row.role == role)
                .expect("row")
                .options
                .iter()
                .find(|option| option.selected)
                .expect("saved device")
                .choice
                .clone()
        };
        assert_eq!(
            selected(HubCallDeviceRole::Microphone),
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(
            selected(HubCallDeviceRole::Speaker),
            DeviceChoice::Device("spk-usb".into())
        );
        assert_eq!(
            selected(HubCallDeviceRole::Camera),
            DeviceChoice::Device("cam-usb".into())
        );
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn the_devices_card_reads_the_saved_microphone_speaker_and_camera() {
        let settings = include_str!("../ui_settings.rs");
        let card = settings
            .split("fn hub_call_devices_settings_card")
            .nth(1)
            .expect("Geräte card")
            .split("\n    fn ")
            .next()
            .expect("card body");
        assert!(card.contains("self.hub.hub_call_devices_card()"));
        assert!(card.contains("set_hub_call_device"));
        assert!(card.contains("refresh_hub_call_devices"));
        assert!(!card.contains("in_call_devices("));
        assert!(!card.contains("select_call_audio_input"));
        assert!(!card.contains("select_call_audio_output"));
        assert!(!card.contains("select_call_camera"));
    }

    #[test]
    fn call_devices_card_follows_the_active_calls_refreshed_devices() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{
            AudioDevice, CallCommand, CallEvent, CallProvider, CameraDevice, ConversationKind,
            DeviceLists,
        };

        struct SwappableDevices {
            account_id: AccountId,
            state: Option<CallState>,
            devices: Rc<RefCell<DeviceLists>>,
            cameras: Rc<RefCell<Vec<CameraDevice>>>,
            events: Vec<CallEvent>,
        }

        impl CallProvider for SwappableDevices {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }
            fn call_state(&self) -> Option<CallState> {
                self.state
            }
            fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
                self.state = Some(CallState::Connected);
                Ok(())
            }
            fn answer(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn reject(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn hangup(&mut self) -> Result<(), ProviderError> {
                Ok(())
            }
            fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
                Ok(())
            }
            fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
                match command {
                    CallCommand::RefreshDevices => {
                        self.events
                            .push(CallEvent::Devices(self.devices.borrow().clone()));
                        Ok(())
                    }
                    CallCommand::ListCameras => {
                        self.events
                            .push(CallEvent::Cameras(self.cameras.borrow().clone()));
                        Ok(())
                    }
                    _ => Ok(()),
                }
            }
            fn drain_call_events(&mut self) -> Vec<CallEvent> {
                std::mem::take(&mut self.events)
            }
        }

        let work = AccountId("teams-work".into());
        let personal = AccountId("teams-personal".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![
                    AccountConfig {
                        id: work.clone(),
                        display_name: "Arbeit".into(),
                        provider: ProviderKind::TeamsOrg,
                        context: ContextKind::Work,
                    },
                    AccountConfig {
                        id: personal.clone(),
                        display_name: "Privat".into(),
                        provider: ProviderKind::TeamsOrg,
                        context: ContextKind::Personal,
                    },
                ],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        hub.resolve_interface_language("de");
        hub.attach_org_library_chat(xbabel_teams::org_chat::TeamsOrgLibraryChat::connected(
            work.clone(),
            Vec::new(),
        ));
        hub.attach_org_library_chat(xbabel_teams::org_chat::TeamsOrgLibraryChat::connected(
            personal.clone(),
            vec![xbabel_core::ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_call_provider(Box::new(SwappableDevices {
            account_id: work.clone(),
            state: None,
            devices: Rc::new(RefCell::new(DeviceLists {
                inputs: vec![AudioDevice {
                    index: 1,
                    key: "mic-work".into(),
                    name: "Work Mic".into(),
                }],
                outputs: Vec::new(),
            })),
            cameras: Rc::new(RefCell::new(Vec::new())),
            events: Vec::new(),
        }));
        let personal_devices = Rc::new(RefCell::new(DeviceLists {
            inputs: vec![AudioDevice {
                index: 1,
                key: "mic-personal".into(),
                name: "Personal Mic".into(),
            }],
            outputs: Vec::new(),
        }));
        hub.attach_call_provider(Box::new(SwappableDevices {
            account_id: personal.clone(),
            state: None,
            devices: Rc::clone(&personal_devices),
            cameras: Rc::new(RefCell::new(vec![CameraDevice {
                key: "cam-personal".into(),
                name: "Personal Camera".into(),
            }])),
            events: Vec::new(),
        }));
        hub.refresh_live_inbox();
        hub.refresh_hub_call_devices()
            .expect("card refresh before the call");
        let before = hub.hub_call_devices_card();
        assert_eq!(microphone_labels(&before), vec!["Systemstandard"]);

        hub.place_call("19:ada@unq.gbl.spaces").expect("call");
        let during = hub.hub_call_devices_card();
        assert_eq!(
            microphone_labels(&during),
            vec!["Systemstandard", "Personal Mic"]
        );
        let camera = during
            .rows
            .iter()
            .find(|row| row.label == "Kamera")
            .expect("camera row");
        assert!(
            camera
                .options
                .iter()
                .any(|option| option.label == "Personal Camera")
        );

        personal_devices.borrow_mut().inputs = vec![AudioDevice {
            index: 2,
            key: "mic-new".into(),
            name: "New Mic".into(),
        }];
        hub.refresh_call_audio_devices(&personal)
            .expect("cockpit refresh");
        let after = hub.hub_call_devices_card();
        assert_eq!(microphone_labels(&after), vec!["Systemstandard", "New Mic"]);
    }

}
