use super::*;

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
    let ui_settings = concat!(
        include_str!("../../ui_settings/mod.rs"),
        include_str!("../../ui_settings/accounts.rs"),
        include_str!("../../ui_settings/onboarding.rs"),
        include_str!("../../ui_settings/backup.rs"),
        include_str!("../../ui_settings/pages.rs"),
        include_str!("../../ui_settings/studio.rs"),
        include_str!("../../ui_settings/studio_cards.rs"),
    );
    let main = concat!(
        include_str!("../../main.rs"),
        include_str!("../../hub_services.rs"),
    );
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
