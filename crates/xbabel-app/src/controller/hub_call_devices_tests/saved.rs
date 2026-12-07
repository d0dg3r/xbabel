use super::*;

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
