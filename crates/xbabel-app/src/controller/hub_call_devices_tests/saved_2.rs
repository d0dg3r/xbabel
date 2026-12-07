use super::*;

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
    assert_eq!(later.microphone, DeviceChoice::Device("mic-headset".into()));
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
