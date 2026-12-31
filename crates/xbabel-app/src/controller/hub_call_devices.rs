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

    /// An incoming **Call** rings: lets go of the sound and keeps the camera of the check open
    /// for the answer. A computer that cannot hand a camera over releases everything.
    fn keep_check_camera(&mut self) {
        self.release_check();
    }

    /// Gives the camera of the check to the **Call** that starts now. The other roles are released.
    fn hand_over_check_camera(&mut self) {
        self.release_check();
    }

    /// The key a **Call** knows a listed camera by.
    fn call_camera(&self, choice: xbabel_core::DeviceChoice) -> xbabel_core::DeviceChoice {
        choice
    }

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

    /// Plays a **Hub**-rendered sound on the speaker it names, until [`Self::stop_call_sound`].
    /// The stand-in records this. The real speaker is outside the test.
    fn play_call_sound(&mut self, _playback: &CallSoundPlayback) {}

    /// Stops the sound [`Self::play_call_sound`] started.
    fn stop_call_sound(&mut self) {}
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
        if (self.device_check_running || self.device_check_camera_kept)
            && let Some(source) = self.computer_call_devices.as_mut()
        {
            source.release_check();
        }
        self.end_device_check();
    }

    /// An incoming **Call** rings and needs the speaker. The camera stays for the answer.
    pub(super) fn end_device_check_for_ring(&mut self) {
        if !self.device_check_running {
            return;
        }
        self.end_device_check();
        if let Some(source) = self.computer_call_devices.as_mut() {
            source.keep_check_camera();
            self.device_check_camera_kept = true;
        }
    }

    /// The **Call** on `account_id` starts with `media`. With video in the engine it goes on with
    /// the camera of the **DeviceCheck**; else the check is over.
    pub(super) fn end_device_check_for_call(
        &mut self,
        account_id: &AccountId,
        media: xbabel_core::CallStartMedia,
    ) {
        let has_camera = self.device_check_camera_kept
            || (self.device_check_running && self.device_check_camera_open);
        let engine = self.library_call_accounts.contains(account_id);
        if !has_camera || !engine || media != xbabel_core::CallStartMedia::Video {
            self.stop_device_check();
            return;
        }
        if let Some(source) = self.computer_call_devices.as_mut() {
            source.hand_over_check_camera();
        }
        self.end_device_check();
    }

    /// The **Call** did not start, so a camera handed to it goes off.
    pub(super) fn take_back_check_camera(&mut self) {
        if let Some(source) = self.computer_call_devices.as_mut() {
            source.release_check();
        }
    }

    fn end_device_check(&mut self) {
        self.device_check_running = false;
        self.device_check_camera_kept = false;
        self.device_check_permission_role = None;
        self.device_check_busy_role = None;
    }
}

#[cfg(test)]
#[path = "hub_call_devices_tests/mod.rs"]
mod tests;

#[cfg(test)]
#[path = "check_camera_handover_tests.rs"]
mod check_camera_handover_tests;
