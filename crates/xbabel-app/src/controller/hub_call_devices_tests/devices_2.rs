use super::*;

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
    assert_eq!(
        microphone_labels(&after),
        vec!["Systemstandard", "Work Mic"]
    );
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
