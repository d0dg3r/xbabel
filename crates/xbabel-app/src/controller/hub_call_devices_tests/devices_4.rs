use super::*;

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
    let ui_settings = concat!(
        include_str!("../../ui_settings/mod.rs"),
        include_str!("../../ui_settings/accounts.rs"),
        include_str!("../../ui_settings/onboarding.rs"),
        include_str!("../../ui_settings/backup.rs"),
        include_str!("../../ui_settings/pages.rs"),
        include_str!("../../ui_settings/studio.rs"),
        include_str!("../../ui_settings/studio_cards.rs"),
    );
    assert!(
        ui_settings.contains("check.sentence"),
        "ui_settings.rs does not show the Hub DeviceCheck sentence on Geräte"
    );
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
