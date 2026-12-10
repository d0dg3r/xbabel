use super::*;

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
        "Musikmodus"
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
    let ui_settings = concat!(
        include_str!("../../ui_settings/mod.rs"),
        include_str!("../../ui_settings/accounts.rs"),
        include_str!("../../ui_settings/onboarding.rs"),
        include_str!("../../ui_settings/backup.rs"),
        include_str!("../../ui_settings/pages.rs"),
        include_str!("../../ui_settings/studio.rs"),
        include_str!("../../ui_settings/studio_cards.rs"),
    );
    let main = include_str!("../../main.rs");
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
