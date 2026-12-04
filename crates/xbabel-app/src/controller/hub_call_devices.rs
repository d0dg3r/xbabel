use super::*;

/// Saved microphone, speaker, and camera for the **HubCallDevices**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubCallDevices {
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

/// Microphone, speaker, or camera row on the **HubCallDevices** card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubCallDeviceRow {
    pub label: String,
    pub options: Vec<HubCallDeviceOption>,
    pub missing_mark: Option<String>,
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
    /// Saved **HubCallDevices**. A fresh Hub reports the system default for all three.
    pub fn hub_call_devices(&self) -> HubCallDevices {
        let saved = &self.config.hub_call_devices;
        HubCallDevices {
            microphone: saved_choice(&saved.microphone),
            speaker: saved_choice(&saved.speaker),
            camera: saved_choice(&saved.camera),
        }
    }

    /// Saves the microphone and leaves the speaker and camera as they are.
    pub fn set_hub_call_microphone(
        &mut self,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), StoreError> {
        let previous = self.config.hub_call_devices.microphone.clone();
        let listed_name = match &choice {
            xbabel_core::DeviceChoice::Device(key) => self
                .hub_listed_inputs
                .iter()
                .find(|device| &device.key == key)
                .map(|device| device.name.clone()),
            xbabel_core::DeviceChoice::SystemDefault => None,
        };
        let next = remember_device(choice, &previous, listed_name);
        if self.config.hub_call_devices.microphone == next {
            return Ok(());
        }
        self.config.hub_call_devices.microphone = next;
        self.persist_config()
    }

    /// Saves the speaker and leaves the microphone and camera as they are.
    pub fn set_hub_call_speaker(
        &mut self,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), StoreError> {
        let previous = self.config.hub_call_devices.speaker.clone();
        let listed_name = match &choice {
            xbabel_core::DeviceChoice::Device(key) => self
                .hub_listed_outputs
                .iter()
                .find(|device| &device.key == key)
                .map(|device| device.name.clone()),
            xbabel_core::DeviceChoice::SystemDefault => None,
        };
        let next = remember_device(choice, &previous, listed_name);
        if self.config.hub_call_devices.speaker == next {
            return Ok(());
        }
        self.config.hub_call_devices.speaker = next;
        self.persist_config()
    }

    /// Saves the camera and leaves the microphone and speaker as they are.
    pub fn set_hub_call_camera(
        &mut self,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), StoreError> {
        let previous = self.config.hub_call_devices.camera.clone();
        let listed_name = match &choice {
            xbabel_core::DeviceChoice::Device(key) => self
                .hub_listed_cameras
                .iter()
                .find(|device| &device.key == key)
                .map(|device| device.name.clone()),
            xbabel_core::DeviceChoice::SystemDefault => None,
        };
        let next = remember_device(choice, &previous, listed_name);
        if self.config.hub_call_devices.camera == next {
            return Ok(());
        }
        self.config.hub_call_devices.camera = next;
        self.persist_config()
    }

    fn active_hub_call_account(&self) -> Option<AccountId> {
        let banner = self.call_banner.as_ref()?;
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

    /// Reloads the card list and leaves the saved keys.
    pub fn refresh_hub_call_devices(&mut self) -> Result<(), ProviderError> {
        let Some(account_id) = self.hub_call_devices_account() else {
            self.hub_listed_inputs.clear();
            self.hub_listed_outputs.clear();
            self.hub_listed_cameras.clear();
            return Ok(());
        };
        let lists = self.refresh_call_audio_devices(&account_id)?;
        let cameras = self.refresh_call_cameras(&account_id)?;
        self.hub_listed_inputs = lists.inputs;
        self.hub_listed_outputs = lists.outputs;
        self.hub_listed_cameras = cameras;
        Ok(())
    }

    /// The **HubCallDevices** card. Choices are the saved ones.
    pub fn hub_call_devices_card(&self) -> HubCallDevicesCard {
        let saved = self.hub_call_devices();
        let audio_default = self.calls_default_audio_device_label();
        let camera_default = self.calls_default_camera_label();
        let listed = self.hub_call_devices_account().is_some();
        let inputs: &[xbabel_core::AudioDevice] =
            if listed { &self.hub_listed_inputs } else { &[] };
        let outputs: &[xbabel_core::AudioDevice] = if listed {
            &self.hub_listed_outputs
        } else {
            &[]
        };
        let cameras: &[xbabel_core::CameraDevice] = if listed {
            &self.hub_listed_cameras
        } else {
            &[]
        };
        let empty_hint = if listed {
            None
        } else {
            Some(
                match self.interface_language {
                    InterfaceLanguage::German => {
                        "Geräte erscheinen mit einem verbundenen anrufsfähigen Account"
                    }
                    InterfaceLanguage::English => {
                        "Devices appear once a call-capable account is connected"
                    }
                }
                .to_owned(),
            )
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
        let (microphone_options, microphone_missing) = if listed {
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
        let (speaker_options, speaker_missing) = if listed {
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
        let (camera_options, camera_missing) = if listed {
            with_missing_saved_device(
                camera_options,
                &self.config.hub_call_devices.camera,
                missing_text,
            )
        } else {
            (camera_options, None)
        };
        HubCallDevicesCard {
            title: title.to_owned(),
            rows: vec![
                HubCallDeviceRow {
                    label: self.calls_microphone_heading().to_owned(),
                    options: microphone_options,
                    missing_mark: microphone_missing,
                },
                HubCallDeviceRow {
                    label: self.calls_speaker_heading().to_owned(),
                    options: speaker_options,
                    missing_mark: speaker_missing,
                },
                HubCallDeviceRow {
                    label: camera_label.into(),
                    options: camera_options,
                    missing_mark: camera_missing,
                },
            ],
            refresh_label: self.calls_refresh_devices_label().to_owned(),
            empty_hint,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::DeviceChoice;
    use xbabel_store::SqliteHubStore;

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
                presence: None,
                direct_participant_email: None,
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
    fn device_list_without_a_call_comes_from_the_first_connected_call_capable_account() {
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
        assert_eq!(labels, vec!["Systemstandard", "Work Mic"]);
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
        assert_eq!(
            card.empty_hint.as_deref(),
            Some("Geräte erscheinen mit einem verbundenen anrufsfähigen Account")
        );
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
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, DeviceLists};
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
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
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
        hub.refresh_hub_call_devices().expect("first refresh");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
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
                        key: "mic-new".into(),
                        name: "New Mic".into(),
                    },
                ],
                outputs: Vec::new(),
            }),
        );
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
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, DeviceLists};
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
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(work.clone(), Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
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
        hub.refresh_hub_call_devices().expect("refresh");
        hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
            .expect("save microphone");
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                work,
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_devices_fixture(DeviceLists::default()),
        );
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
        assert_eq!(hits[0].area, SettingsArea::Hub);
        assert_eq!(hits[0].field, Some(SettingsField::HubCallMicrophone));
        assert_eq!(hits[0].label, "Mikrofon");
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::HubCallMicrophone));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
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
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::HubCallSpeaker));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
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
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::HubCallCamera));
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
        assert_eq!(hits[0].area, SettingsArea::Hub);
        assert_eq!(hits[0].field, Some(SettingsField::HubCallMicrophone));
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::HubCallMicrophone));
        assert_eq!(hub.selected_settings_area(), SettingsArea::Hub);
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
        hub.choose_settings_search_hit(SettingsArea::Hub, Some(SettingsField::HubCallCamera));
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
        assert_eq!(
            card.empty_hint.as_deref(),
            Some("Geräte erscheinen mit einem verbundenen anrufsfähigen Account")
        );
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
        assert_eq!(
            card.empty_hint.as_deref(),
            Some("Devices appear once a call-capable account is connected")
        );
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
                presence: None,
                direct_participant_email: None,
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
                presence: None,
                direct_participant_email: None,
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
                presence: None,
                direct_participant_email: None,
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
                presence: None,
                direct_participant_email: None,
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
        assert_eq!(
            std::fs::read_to_string(&path).expect("read config after the call"),
            stored
        );
    }
}
