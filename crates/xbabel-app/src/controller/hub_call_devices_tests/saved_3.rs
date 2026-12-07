use super::*;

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
        TeamsOrgLibraryCall::connected(work, FakeOrgCallTransport::recording(Rc::clone(&log)))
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
    let settings = concat!(
        include_str!("../../ui_settings/mod.rs"),
        include_str!("../../ui_settings/accounts.rs"),
        include_str!("../../ui_settings/onboarding.rs"),
        include_str!("../../ui_settings/backup.rs"),
        include_str!("../../ui_settings/pages.rs"),
        include_str!("../../ui_settings/studio.rs"),
        include_str!("../../ui_settings/studio_cards.rs"),
    );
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
