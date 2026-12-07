use super::*;

#[test]
fn hub_call_toolbar_lists_x11_sources_and_stops_share_mid_call() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ShareKind, SharePicker, ShareSource};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    let log = Rc::new(RefCell::new(Vec::new()));
    let terminal = ShareSource {
        id: 42,
        kind: ShareKind::Window,
        title: "Terminal".into(),
    };
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        )
        .with_share_picker(SharePicker::List)
        .with_share_sources_fixture(vec![terminal.clone()]),
    );
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    hub.refresh_call_share_sources(&org)
        .expect("refresh share sources");
    let state = hub.call_share_toolbar_state();
    assert_eq!(state.picker, SharePicker::List);
    assert_eq!(state.sources, vec![terminal.clone()]);
    assert!(log.borrow().iter().any(|e| e == "list_share_sources"));

    hub.start_screen_share_source(&org, terminal)
        .expect("start x11 share");
    let sharing = hub.call_share_toolbar_state();
    assert!(sharing.sharing);
    assert_eq!(sharing.local_share_label.as_deref(), Some("Terminal"));
    assert!(log.borrow().iter().any(|e| e == "start_share:42:Terminal"));

    hub.stop_screen_share(&org).expect("stop share");
    assert!(!hub.call_share_toolbar_state().sharing);
    assert!(log.borrow().iter().any(|e| e == "stop_share"));
}

#[test]
fn hub_disables_linux_computer_audio_share_in_v1() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    if cfg!(target_os = "linux") {
        assert!(hub.call_share_toolbar_state().computer_audio_disabled);
        assert!(hub.set_call_share_sound(&org, true).is_err());
        assert!(!log.borrow().iter().any(|e| e == "set_share_sound:true"));
    }
}

#[test]
fn hub_stage_renders_remote_screen_share_large_with_camera_strip_above() {
    use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant, VideoKey, VideoPicture};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    let ada = Participant {
        id: "8:orgid:ada".into(),
        display_name: "Ada Lovelace".into(),
        email: None,
    };
    hub.apply_call_event(
        org.clone(),
        CallEvent::Media(CallMediaSurface {
            tiles: vec![CallTile {
                participant: ada.clone(),
            }],
            shared_screen: None,
        }),
    );
    hub.apply_call_event(
        org.clone(),
        CallEvent::VideoReady(vec![(
            VideoKey::Participant(ada.id.clone()),
            VideoPicture {
                width: 2,
                height: 2,
                bgra: vec![0; 16],
            },
        )]),
    );

    let before = hub.call_stage_view_model().expect("stage before share");
    assert_eq!(before.layout, CallStageLayout::TileGrid);
    assert!(before.shared_screen.is_none());
    assert_eq!(before.remote_tiles.len(), 1);

    hub.apply_call_event(org.clone(), CallEvent::ScreenShare(Some(ada.id.clone())));
    hub.apply_call_event(
        org.clone(),
        CallEvent::VideoReady(vec![(
            VideoKey::Screen,
            VideoPicture {
                width: 4,
                height: 2,
                bgra: vec![255; 32],
            },
        )]),
    );

    let during = hub.call_stage_view_model().expect("stage during share");
    assert_eq!(during.layout, CallStageLayout::CameraStripAboveShare);
    assert_eq!(
        during.shared_screen,
        Some(CallSharedScreenStage {
            video_key: VideoKey::Screen,
            sharer_name: "Ada Lovelace".into(),
            is_local: false,
        })
    );
    assert_eq!(during.remote_tiles.len(), 1);
    assert_eq!(
        during.remote_tiles[0].video_key,
        VideoKey::Participant(ada.id.clone())
    );

    hub.apply_call_event(org.clone(), CallEvent::ScreenShare(None));
    hub.apply_call_event(org, CallEvent::VideoStopped(VideoKey::Screen));

    let after = hub.call_stage_view_model().expect("stage after share");
    assert_eq!(after.layout, CallStageLayout::TileGrid);
    assert!(after.shared_screen.is_none());
    assert_eq!(after.remote_tiles.len(), 1);
}

#[test]
fn hub_stage_renders_local_screen_share_large_with_camera_strip_above() {
    use xbabel_core::{
        CallEvent, CallMediaSurface, CallTile, Participant, ShareKind, SharePicker, VideoKey,
        VideoPicture,
    };
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        )
        .with_share_picker(SharePicker::Portal),
    );
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    let ada = Participant {
        id: "8:orgid:ada".into(),
        display_name: "Ada Lovelace".into(),
        email: None,
    };
    hub.apply_call_event(
        org.clone(),
        CallEvent::Media(CallMediaSurface {
            tiles: vec![CallTile { participant: ada }],
            shared_screen: None,
        }),
    );

    hub.start_portal_screen_share(&org, ShareKind::Screen)
        .expect("start portal share");
    hub.apply_call_event(
        org.clone(),
        CallEvent::VideoReady(vec![(
            VideoKey::LocalScreen,
            VideoPicture {
                width: 4,
                height: 2,
                bgra: vec![128; 32],
            },
        )]),
    );

    let sharing = hub
        .call_stage_view_model()
        .expect("stage during local share");
    assert_eq!(sharing.layout, CallStageLayout::CameraStripAboveShare);
    assert_eq!(
        sharing.shared_screen,
        Some(CallSharedScreenStage {
            video_key: VideoKey::LocalScreen,
            sharer_name: "Eigener Bildschirm (Entire screen)".into(),
            is_local: true,
        })
    );
    assert_eq!(sharing.remote_tiles.len(), 1);

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    let sharing_en = hub.call_stage_view_model().expect("stage en");
    assert_eq!(
        sharing_en
            .shared_screen
            .as_ref()
            .map(|s| s.sharer_name.as_str()),
        Some("Your screen (Entire screen)")
    );

    hub.stop_screen_share(&org).expect("stop share");
    let stopped = hub.call_stage_view_model().expect("stage after stop");
    assert_eq!(stopped.layout, CallStageLayout::TileGrid);
    assert!(stopped.shared_screen.is_none());
    assert_eq!(stopped.remote_tiles.len(), 1);
}

#[test]
fn hub_audio_devices_refresh_on_call_start_menu_open_and_explicit_trigger_and_select_mic_speaker() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{AudioDevice, DeviceChoice, DeviceLists};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        )
        .with_devices_fixture(DeviceLists {
            inputs: vec![
                AudioDevice {
                    index: 0,
                    key: "default".into(),
                    name: "default".into(),
                },
                AudioDevice {
                    index: 1,
                    key: "mic-usb".into(),
                    name: "Shure MV7".into(),
                },
            ],
            outputs: vec![
                AudioDevice {
                    index: 0,
                    key: "sysdefault".into(),
                    name: "sysdefault:CARD=PCH".into(),
                },
                AudioDevice {
                    index: 1,
                    key: "spk-usb".into(),
                    name: "Jabra Evolve2 Speakers".into(),
                },
            ],
        }),
    );

    // Call start triggers RefreshDevices automatically (Linux hotplug) and populates pickers.
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|entry| entry.as_str() == "refresh_devices")
            .count(),
        1
    );

    let initial = hub.call_audio_popover_state();
    assert_eq!(initial.inputs.len(), 2);
    assert_eq!(initial.inputs[0].choice, DeviceChoice::SystemDefault);
    assert!(initial.inputs[0].selected);
    assert_eq!(
        initial.inputs[1].choice,
        DeviceChoice::Device("mic-usb".into())
    );
    assert_eq!(initial.inputs[1].label, "Shure MV7");
    assert_eq!(initial.outputs.len(), 2);
    assert_eq!(
        initial.outputs[1].choice,
        DeviceChoice::Device("spk-usb".into())
    );
    assert_eq!(initial.outputs[1].label, "Jabra Evolve2 Speakers");

    // Opening the audio menu triggers RefreshDevices again.
    let opened = hub.open_call_audio_menu(&org).expect("open audio menu");
    assert_eq!(opened.inputs.len(), 2);
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|entry| entry.as_str() == "refresh_devices")
            .count(),
        2
    );

    // Explicit "Geräte aktualisieren" triggers RefreshDevices again.
    hub.refresh_call_audio_devices(&org)
        .expect("manual refresh devices");
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|entry| entry.as_str() == "refresh_devices")
            .count(),
        3
    );

    // Selecting microphone and speaker dispatches SelectInput/SelectOutput and updates selected state.
    hub.select_call_audio_input(&org, DeviceChoice::Device("mic-usb".into()))
        .expect("select mic");
    hub.select_call_audio_output(&org, DeviceChoice::Device("spk-usb".into()))
        .expect("select speaker");
    let after = hub.call_audio_popover_state();
    assert!(after.inputs[1].selected);
    assert!(!after.inputs[0].selected);
    assert!(after.outputs[1].selected);
    assert!(!after.outputs[0].selected);
    assert!(log.borrow().iter().any(|e| e == "select_input:mic-usb"));
    assert!(log.borrow().iter().any(|e| e == "select_output:spk-usb"));
}

#[test]
fn hub_call_bar_displays_live_call_health_quality_rtt_and_packet_loss_localized() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallEvent, CallHealth, CallHealthLimitation, NetworkLevel};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    assert!(hub.call_health_indicator().is_none());

    hub.apply_call_event(
        org.clone(),
        CallEvent::Health(CallHealth {
            level: NetworkLevel::Poor,
            round_trip_ms: 420,
            packet_loss_tenths_percent: 65,
            jitter_ms: 34,
            cpu_limited: false,
            limitation: CallHealthLimitation::Bandwidth,
        }),
    );
    let de = hub.call_health_indicator().expect("health de");
    assert_eq!(de.level, NetworkLevel::Poor);
    assert_eq!(de.level_label, "Schwach");
    assert_eq!(de.round_trip_ms, 420);
    assert_eq!(de.packet_loss_tenths_percent, 65);
    assert_eq!(
        de.summary,
        "Qualität: Schwach · RTT 420 ms · Verlust 6.5% · Bandbreite"
    );

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    let en = hub.call_health_indicator().expect("health en");
    assert_eq!(en.level_label, "Poor");
    assert_eq!(
        en.summary,
        "Quality: Poor · RTT 420 ms · Loss 6.5% · Bandwidth"
    );

    hub.apply_call_event(
        org.clone(),
        CallEvent::Health(CallHealth {
            level: NetworkLevel::Bad,
            round_trip_ms: 610,
            packet_loss_tenths_percent: 120,
            jitter_ms: 50,
            cpu_limited: true,
            limitation: CallHealthLimitation::Cpu,
        }),
    );
    let bad = hub.call_health_indicator().expect("health bad");
    assert_eq!(bad.level, NetworkLevel::Bad);
    assert_eq!(bad.level_label, "Bad");
    assert_eq!(bad.summary, "Quality: Bad · RTT 610 ms · Loss 12.0% · CPU");

    hub.hangup_call(&org).expect("hangup");
    assert!(hub.call_health_indicator().is_none());
}

#[test]
fn a_ringing_call_plays_the_built_in_ringtone_on_the_saved_speaker() {
    use xbabel_core::{DeviceChoice, SipTransport};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_sip_account(
        "Home",
        "sip:pbx.example.test",
        "1001",
        "pw",
        ContextKind::Work,
        SipTransport::Udp,
    )
    .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    hub.receive_incoming_call(&account_id, 10);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );
    let ringtone = hub.call_ringtone().expect("ringtone while ringing");
    assert_eq!(ringtone.speaker, DeviceChoice::Device("spk-usb".into()));
    assert_eq!(
        ringtone.samples,
        &[0, 8_000, 16_000, 8_000, 0, -8_000, -16_000, -8_000]
    );
}

#[test]
fn poll_queues_the_built_in_ringtone_for_the_saved_speaker_while_ringing() {
    use xbabel_core::{DeviceChoice, SipTransport};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_sip_account(
        "Home",
        "sip:pbx.example.test",
        "1001",
        "pw",
        ContextKind::Work,
        SipTransport::Udp,
    )
    .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    hub.receive_incoming_call(&account_id, 10);
    assert!(hub.queued_call_ringtone().is_none());
    hub.poll_calls(10);
    let queued = hub.queued_call_ringtone().expect("queued tone");
    assert_eq!(queued.speaker, DeviceChoice::Device("spk-usb".into()));
    assert_eq!(
        queued.samples,
        &[0, 8_000, 16_000, 8_000, 0, -8_000, -16_000, -8_000]
    );
}

#[test]
fn ringtone_stays_silent_when_the_notification_sound_is_off() {
    use xbabel_core::{DeviceChoice, SipTransport};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_sip_account(
        "Home",
        "sip:pbx.example.test",
        "1001",
        "pw",
        ContextKind::Work,
        SipTransport::Udp,
    )
    .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("save speaker");
    let work = hub.config().work_quiet_hours.clone();
    let personal = hub.config().personal_quiet_hours.clone();
    hub.set_hub_notification_sound(false).expect("sound off");
    hub.receive_incoming_call(&account_id, 10);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );
    assert!(hub.call_ringtone().is_none());
    assert_eq!(hub.config().work_quiet_hours, work);
    assert_eq!(hub.config().personal_quiet_hours, personal);
    assert_eq!(
        hub.hub_call_devices().speaker,
        DeviceChoice::Device("spk-usb".into())
    );
}

#[test]
fn ringtone_stays_silent_when_quiet_hours_apply() {
    use xbabel_core::SipTransport;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_sip_account(
        "Home",
        "sip:pbx.example.test",
        "1001",
        "pw",
        ContextKind::Work,
        SipTransport::Udp,
    )
    .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    assert!(hub.hub_notification_sound());
    hub.receive_incoming_call(&account_id, 22);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );
    assert!(hub.call_ringtone().is_none());
    assert!(hub.hub_notification_sound());
}

#[test]
fn mute_answer_and_hangup_still_dispatch_while_the_ringtone_is_silent() {
    use xbabel_core::{HotkeyId, SipTransport};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_sip_account(
        "Home",
        "sip:pbx.example.test",
        "1001",
        "pw",
        ContextKind::Work,
        SipTransport::Udp,
    )
    .expect("sip");
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    hub.set_hub_notification_sound(false).expect("sound off");
    hub.receive_incoming_call(&account_id, 10);
    assert!(hub.call_ringtone().is_none());

    hub.dispatch_hotkey(HotkeyId::Mute)
        .expect("mute while ringing");
    assert!(hub.is_call_muted());

    hub.dispatch_hotkey(HotkeyId::Answer)
        .expect("answer while ringing");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert!(hub.call_ringtone().is_none());

    hub.dispatch_hotkey(HotkeyId::Hangup)
        .expect("hangup while active");
    assert!(hub.call_banner().is_none());
    assert!(hub.call_ringtone().is_none());
}

#[test]
fn compact_call_bar_shows_on_groups_while_dialing() {
    let work = AccountId("teams:org:1".into());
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
    hub.call.call_banner = Some(CallBanner {
        account_id: work,
        state: xbabel_core::CallState::Dialing,
    });
    hub.set_section(HubSection::Groups);

    let bar = hub.compact_active_call_bar().expect("compact bar");
    assert_eq!(bar.state, xbabel_core::CallState::Dialing);
}

#[test]
fn compact_call_bar_shows_on_channels_while_connected() {
    let work = AccountId("teams:org:1".into());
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
    hub.call.call_banner = Some(CallBanner {
        account_id: work,
        state: xbabel_core::CallState::Connected,
    });
    hub.set_section(HubSection::Channels);

    let bar = hub.compact_active_call_bar().expect("compact bar");
    assert_eq!(bar.state, xbabel_core::CallState::Connected);
}

#[test]
fn context_inspector_withholds_call_on_a_group() {
    let work = AccountId("teams:org:1".into());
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
    let row = |id: &str, kind: ConversationKind| ConversationSummary {
        id: id.into(),
        account_id: work.clone(),
        context: ContextKind::Work,
        kind,
        title: id.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected_with_channels(
            work.clone(),
            vec![
                row("ada", ConversationKind::Direct),
                row("fam", ConversationKind::Group),
                row("meet", ConversationKind::MeetingChat),
            ],
            vec![ChannelSummary {
                id: "ops".into(),
                account_id: work.clone(),
                title: "Ops".into(),
                unread_count: 0,
                latest_line: String::new(),
                team_id: None,
                image: None,
            }],
        )
        .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "hi")], 1)
        .with_conversation_messages("fam", vec![ChatLine::plain("m-fam", "hi")], 2)
        .with_conversation_messages("meet", vec![ChatLine::plain("m-meet", "hi")], 3)
        .with_conversation_messages("ops", vec![ChatLine::plain("m-ops", "hi")], 4),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Groups);
    hub.open_conversation("fam").expect("open Group");
    let group = hub
        .open_context_inspector(1_700_000_000)
        .expect("inspector");
    assert!(!group.can_call);
    assert!(!hub.can_place_call("fam"));

    hub.open_conversation("meet").expect("open MeetingChat");
    let meeting = hub
        .open_context_inspector(1_700_000_000)
        .expect("inspector");
    assert!(!meeting.can_call);
    assert!(!hub.can_place_call("meet"));

    hub.set_section(HubSection::Channels);
    hub.open_channel("ops").expect("open Channel");
    let channel = hub
        .open_context_inspector(1_700_000_000)
        .expect("inspector");
    assert!(!channel.can_call);
    assert!(!hub.can_place_call("ops"));

    hub.set_section(HubSection::Chats);
    hub.open_conversation("ada").expect("open Direct");
    let direct = hub
        .open_context_inspector(1_700_000_000)
        .expect("inspector");
    assert!(direct.can_call);
}

#[test]
fn context_inspector_call_action_places_call_on_conversation_account() {
    use std::rc::Rc;
    use xbabel_core::{CallState, ConversationKind, ConversationSummary};
    use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: personal.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Mia Keller".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("mia@example.test".into()),
                direct_participant_id: None,
            }],
        )
        .with_my_user_id("me-personal"),
    );
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        FakePersonalCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();
    hub.open_thread = Some(OpenThread {
        conversation_id: conversation_id.into(),
        lines: Vec::new(),
    });

    hub.trigger_context_inspector_action(InspectorQuickAction::Call, 1_764_871_440)
        .expect("call quick action");
    let banner = hub.call_banner().expect("call banner");
    assert_eq!(banner.account_id, personal);
    assert_eq!(banner.state, CallState::Dialing);
}

#[test]
fn ringing_call_menu_offers_answer_then_reject() {
    use xbabel_core::TrayMenuRow;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.receive_incoming_call(&AccountId("work".into()), 10);

    let call_rows: Vec<_> = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .filter(|row| {
            matches!(
                row,
                TrayMenuRow::Answer { .. }
                    | TrayMenuRow::Reject { .. }
                    | TrayMenuRow::Mute { .. }
                    | TrayMenuRow::Hangup { .. }
            )
        })
        .collect();
    assert_eq!(
        call_rows,
        vec![
            TrayMenuRow::Answer {
                label: "Annehmen".into(),
            },
            TrayMenuRow::Reject {
                label: "Ablehnen".into(),
            },
        ]
    );
}

#[test]
fn choosing_answer_while_ringing_answers_the_call_and_leaves_the_window() {
    use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

    let (mut hub, account_id) = sip_hub();
    hub.receive_incoming_call(&account_id, 10);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Answer { .. }))
        .expect("answer");
    let request = hub.choose_tray_row(&row).expect("answer");

    assert_eq!(request, None);
    assert!(!hub.hub_window_visible());
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn choosing_reject_while_ringing_rejects_the_call_and_leaves_the_window() {
    use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

    let (mut hub, account_id) = sip_hub();
    hub.receive_incoming_call(&account_id, 10);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Reject { .. }))
        .expect("reject");
    let request = hub.choose_tray_row(&row).expect("reject");

    assert_eq!(request, None);
    assert!(!hub.hub_window_visible());
    assert!(hub.call_banner().is_none());
}

#[test]
fn dialing_call_menu_offers_only_hangup() {
    use xbabel_core::TrayMenuRow;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.apply_reported_call(AccountId("work".into()), Some(CallState::Dialing));

    let call_rows: Vec<_> = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .filter(|row| {
            matches!(
                row,
                TrayMenuRow::Answer { .. }
                    | TrayMenuRow::Reject { .. }
                    | TrayMenuRow::Mute { .. }
                    | TrayMenuRow::Hangup { .. }
            )
        })
        .collect();
    assert_eq!(
        call_rows,
        vec![TrayMenuRow::Hangup {
            label: "Auflegen".into(),
        }]
    );
}

#[test]
fn connected_call_menu_offers_mute_then_hangup() {
    use xbabel_core::TrayMenuRow;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.apply_reported_call(AccountId("work".into()), Some(CallState::Connected));

    let call_rows: Vec<_> = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .filter(|row| {
            matches!(
                row,
                TrayMenuRow::Answer { .. }
                    | TrayMenuRow::Reject { .. }
                    | TrayMenuRow::Mute { .. }
                    | TrayMenuRow::Hangup { .. }
            )
        })
        .collect();
    assert_eq!(
        call_rows,
        vec![
            TrayMenuRow::Mute {
                label: "Stumm".into(),
            },
            TrayMenuRow::Hangup {
                label: "Auflegen".into(),
            },
        ]
    );
}

#[test]
fn choosing_mute_while_connected_mutes_the_call_and_leaves_the_window() {
    use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

    let (mut hub, _account_id) = sip_hub();
    let endpoint_id = hub.config().sip_endpoints[0].id.clone();
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    assert!(!hub.is_call_muted());
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Mute { .. }))
        .expect("mute");
    let request = hub.choose_tray_row(&row).expect("mute");

    assert_eq!(request, None);
    assert!(!hub.hub_window_visible());
    assert!(hub.is_call_muted());
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn a_call_that_is_not_ringing_dialing_or_connected_offers_no_call_rows() {
    use xbabel_core::TrayMenuRow;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(hub.call_banner().is_none());
    assert!(hub.tray_snapshot().menu.iter().all(|row| {
        !matches!(
            row,
            TrayMenuRow::Answer { .. }
                | TrayMenuRow::Reject { .. }
                | TrayMenuRow::Mute { .. }
                | TrayMenuRow::Hangup { .. }
        )
    }));
}
