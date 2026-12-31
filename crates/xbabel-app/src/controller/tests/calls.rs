use super::*;

#[test]
fn incoming_org_call_banner_shows_caller_media_and_accept_actions() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, IncomingCallOffer, Participant};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let mut config = two_teams_config();
    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 8;
    config.work_quiet_hours.active_end_hour = 18;
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let account_id = AccountId("teams:org:1".into());
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut call = TeamsOrgLibraryCall::connected(
        account_id.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    );
    call.ring_incoming();
    hub.attach_org_library_call(call);
    hub.set_section(HubSection::Calendar);

    let alert = hub.receive_incoming_call_offer(
        &account_id,
        IncomingCallOffer {
            ring_id: 42,
            caller: Participant {
                id: "8:orgid:ada".into(),
                display_name: "Ada Lovelace".into(),
                email: None,
            },
            conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
            video: true,
            is_group: false,
            subject: None,
        },
        22, // Quiet hours suppress sound & desktop, keep banner visible
    );
    assert!(alert.badge);
    assert!(!alert.sound);
    assert!(!alert.desktop);

    let banner = hub
        .incoming_call_banner()
        .expect("incoming banner visible during quiet hours");
    assert_eq!(banner.caller_name, "Ada Lovelace");
    assert!(banner.video);
    assert_eq!(banner.media_indicator_label, "Video");
    assert_eq!(banner.accept_audio_label, "Annehmen (Audio)");
    assert_eq!(banner.accept_video_label, "Annehmen (Video)");
    assert_eq!(banner.reject_label, "Ablehnen");
    assert!(banner.title.contains("Ada Lovelace"));

    hub.answer_call_with_media(&account_id, CallStartMedia::Video)
        .expect("answer with video");
    assert!(hub.active_call_camera());
    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.incoming_call_banner().is_none());
}

#[test]
fn navigating_hub_sections_during_active_call_shows_compact_top_bar_with_return_mute_hangup() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let account_id = AccountId("teams:org:1".into());
    hub.note_live_session(account_id.clone(), 9222);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        account_id.clone(),
        vec![ConversationSummary {
            id: "ada".into(),
            account_id: account_id.clone(),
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
        account_id.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place call");
    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.compact_active_call_bar().is_none());

    for section in [
        HubSection::Today,
        HubSection::Calendar,
        HubSection::Chats,
        HubSection::Settings,
    ] {
        hub.set_section(section);
        let bar = hub
            .compact_active_call_bar()
            .expect("compact active-Call bar must show on non-Calls sections");
        assert_eq!(bar.account_id, account_id);
        assert_eq!(bar.back_to_call_label, "Zurück zum Call");
        assert_eq!(bar.mute_toggle_label, "Stumm");
        assert_eq!(bar.hangup_label, "Auflegen");
    }

    hub.return_to_active_call();
    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.compact_active_call_bar().is_none());
}

#[test]
fn hub_call_camera_toggle_renegotiates_and_updates_german_and_english_labels() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let account_id = AccountId("teams:org:1".into());
    hub.note_live_session(account_id.clone(), 9222);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        account_id.clone(),
        vec![ConversationSummary {
            id: "ada".into(),
            account_id: account_id.clone(),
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
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        account_id.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");

    assert!(!hub.active_call_camera());
    assert_eq!(hub.call_camera_toggle_label(), "Kamera ein");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    assert_eq!(hub.call_camera_toggle_label(), "Camera on");
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("de");

    assert!(hub.toggle_camera(&account_id).expect("camera on"));
    assert!(hub.active_call_camera());
    assert_eq!(hub.call_camera_toggle_label(), "Kamera aus");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    assert_eq!(hub.call_camera_toggle_label(), "Camera off");

    assert!(!hub.toggle_camera(&account_id).expect("camera off"));
    assert!(!hub.active_call_camera());
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "place:ada".to_string(),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
            "camera:true".to_string(),
            "camera:false".to_string(),
        ]
    );
}

#[test]
fn hub_call_camera_picker_lists_and_selects_camera_device() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CameraDevice, ConversationKind, ConversationSummary, DeviceChoice};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let account_id = AccountId("teams:org:1".into());
    hub.note_live_session(account_id.clone(), 9222);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        account_id.clone(),
        vec![ConversationSummary {
            id: "ada".into(),
            account_id: account_id.clone(),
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
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        )
        .with_cameras_fixture(vec![
            CameraDevice {
                key: "cam-1".into(),
                name: "Built-in Webcam".into(),
            },
            CameraDevice {
                key: "cam-2".into(),
                name: "Logitech Brio".into(),
            },
        ]),
    );
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");

    let listed = hub
        .refresh_call_cameras(&account_id)
        .expect("refresh cameras");
    assert_eq!(listed.len(), 2);
    assert_eq!(hub.call_cameras(), listed.as_slice());

    let options_de = hub.call_camera_picker_options();
    assert_eq!(options_de.len(), 3);
    assert_eq!(options_de[0].choice, DeviceChoice::SystemDefault);
    assert_eq!(options_de[0].label, "Systemstandard-Kamera");
    assert!(options_de[0].selected);
    assert!(!options_de[1].selected);
    assert_eq!(options_de[1].choice, DeviceChoice::Device("cam-1".into()));
    assert_eq!(options_de[1].label, "Built-in Webcam");
    assert_eq!(options_de[2].choice, DeviceChoice::Device("cam-2".into()));
    assert_eq!(options_de[2].label, "Logitech Brio");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    let options_en = hub.call_camera_picker_options();
    assert_eq!(options_en[0].label, "System default camera");

    hub.select_call_camera(&account_id, DeviceChoice::Device("cam-2".into()))
        .expect("select cam-2");
    assert_eq!(hub.selected_camera(), &DeviceChoice::Device("cam-2".into()));
    let options_after = hub.call_camera_picker_options();
    assert!(!options_after[0].selected);
    assert!(options_after[2].selected);
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "place:ada".to_string(),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
            "list_cameras".to_string(),
            "select_camera:cam-2".to_string(),
        ]
    );
}

#[test]
fn hub_call_video_events_flush_to_call_pictures_and_drop_on_video_stopped_and_hangup() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use xbabel_core::{CallEvent, ConversationKind, ConversationSummary, VideoKey, VideoPicture};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    #[derive(Default)]
    struct RecordingDrops(Vec<Arc<gpui_kit::RenderImage>>);

    impl crate::call_pictures::ImageDropHook for RecordingDrops {
        fn drop_image(&mut self, image: Arc<gpui_kit::RenderImage>) {
            self.0.push(image);
        }
    }

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let account_id = AccountId("teams:org:1".into());
    hub.note_live_session(account_id.clone(), 9222);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        account_id.clone(),
        vec![ConversationSummary {
            id: "ada".into(),
            account_id: account_id.clone(),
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
        account_id.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");

    let mut pictures = crate::call_pictures::CallPictures::default();
    let mut drops = RecordingDrops::default();
    let t0 = Instant::now();
    let peer_key = VideoKey::Participant("8:orgid:ada".into());

    hub.apply_call_event(
        account_id.clone(),
        CallEvent::VideoReady(vec![
            (
                peer_key.clone(),
                VideoPicture {
                    width: 4,
                    height: 2,
                    bgra: vec![10; 4 * 2 * 4],
                },
            ),
            (
                VideoKey::LocalCamera,
                VideoPicture {
                    width: 2,
                    height: 2,
                    bgra: vec![20; 2 * 2 * 4],
                },
            ),
            (
                VideoKey::Screen,
                VideoPicture {
                    width: 4,
                    height: 4,
                    bgra: vec![30; 4 * 4 * 4],
                },
            ),
        ]),
    );
    hub.flush_call_pictures(&mut pictures, t0, &mut drops);
    assert!(pictures.live(&peer_key, t0).is_some());
    assert!(pictures.live(&VideoKey::LocalCamera, t0).is_some());
    assert!(pictures.live(&VideoKey::Screen, t0).is_some());
    assert_eq!(drops.0.len(), 0);

    // VideoStopped forgets the peer stream and drops its RenderImage.
    hub.apply_call_event(
        account_id.clone(),
        CallEvent::VideoStopped(peer_key.clone()),
    );
    let t1 = t0 + Duration::from_millis(50);
    hub.flush_call_pictures(&mut pictures, t1, &mut drops);
    assert!(pictures.live(&peer_key, t1).is_none());
    assert_eq!(drops.0.len(), 1);

    // Hangup clears remaining textures (LocalCamera + Screen) and drops them.
    hub.hangup_call(&account_id).expect("hangup");
    let t2 = t1 + Duration::from_millis(50);
    hub.flush_call_pictures(&mut pictures, t2, &mut drops);
    assert!(pictures.live(&VideoKey::LocalCamera, t2).is_none());
    assert!(pictures.live(&VideoKey::Screen, t2).is_none());
    assert_eq!(drops.0.len(), 3);
}

#[test]
fn org_group_call_places_onto_hub_calls_surface() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, SessionHealth};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![
            chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                0,
                "hi",
            ),
            chat_summary(
                "group",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Group,
                "Group",
                0,
                "hi",
            ),
        ]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();

    assert!(!hub.can_place_call("group"));
    hub.place_call("group").expect("place group");
    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert_eq!(
        hub.call_video_account().map(|id| id.0.as_str()),
        Some("teams:org:1")
    );
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "place:group".to_string(),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
        ]
    );
}

#[test]
fn active_org_call_shows_tiles_and_shared_screen_on_hub_surface() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallScreenShare, CallTile, ConversationKind, Participant, SessionHealth};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    let ada = Participant {
        id: "ada".into(),
        display_name: "Ada".into(),
        email: None,
    };
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        )
        .with_media_fixture(
            vec![CallTile {
                participant: ada.clone(),
            }],
            Some(CallScreenShare { participant: ada }),
        ),
    );
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");

    let media = hub
        .call_media_surface()
        .expect("Hub Call surface shows media");
    assert_eq!(media.tiles.len(), 1);
    assert_eq!(media.tiles[0].participant.display_name, "Ada");
    assert_eq!(
        media
            .shared_screen
            .as_ref()
            .map(|share| share.participant.display_name.as_str()),
        Some("Ada")
    );
    assert_eq!(hub.section(), HubSection::Calls);
}

#[test]
fn conversations_and_channels_stay_readable_beside_active_call() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ChannelSummary, ConversationKind, ConversationSummary};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected_with_channels(
            AccountId("teams:org:1".into()),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: AccountId("teams:org:1".into()),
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
            vec![ChannelSummary {
                id: "general".into(),
                account_id: AccountId("teams:org:1".into()),
                title: "General".into(),
                unread_count: 0,
                latest_line: "pinned".into(),
                team_id: None,
                image: None,
            }],
        )
        .with_conversation_messages(
            "ada",
            vec![ChatLine::plain("m1", "still readable")],
            1,
        ),
    );
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");

    assert_eq!(hub.visible_conversations()[0].title, "Ada");
    assert_eq!(hub.visible_channels()[0].title, "General");
    hub.set_section(HubSection::Chats);
    hub.open_conversation("ada")
        .expect("Conversation stays readable beside the Call");
    hub.settle_open_history();
    assert_eq!(
        hub.open_thread()
            .map(|thread| thread.lines[0].body.as_str()),
        Some("still readable")
    );
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn org_direct_call_answers_and_quiet_hours_keep_banner() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let mut config = two_teams_config();
    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 8;
    config.work_quiet_hours.active_end_hour = 18;
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_call_provider(Box::new(FakeCall {
        account_id: AccountId("teams:org:1".into()),
        state: None,
    }));
    hub.refresh_live_inbox();
    assert!(hub.can_place_call("ada"));
    hub.place_call("ada").expect("place");
    assert_eq!(hub.section(), HubSection::Calls);
    hub.hangup_call(&AccountId("teams:org:1".into()))
        .expect("hangup");
    let alert = hub.receive_incoming_call(&AccountId("teams:org:1".into()), 22);
    assert!(alert.badge);
    assert!(!alert.sound);
    assert!(!alert.desktop);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );
    hub.answer_call(&AccountId("teams:org:1".into()))
        .expect("answer");
    assert_eq!(hub.section(), HubSection::Calls);
    hub.mute_call(&AccountId("teams:org:1".into()), true)
        .expect("mute");
}

#[test]
fn accepting_incoming_on_busy_account_ends_active_call() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_call_provider(Box::new(FakeCall {
        account_id: AccountId("teams:org:1".into()),
        state: None,
    }));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("active call");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );

    let alert = hub.receive_incoming_call(&AccountId("teams:org:1".into()), 12);
    assert!(alert.badge);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );

    hub.answer_call(&AccountId("teams:org:1".into()))
        .expect("accept replaces active");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert_eq!(hub.section(), HubSection::Calls);
}

#[test]
fn rejecting_incoming_on_busy_account_leaves_active_call() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_call_provider(Box::new(FakeCall {
        account_id: AccountId("teams:org:1".into()),
        state: None,
    }));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("active call");
    hub.receive_incoming_call(&AccountId("teams:org:1".into()), 12);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );

    hub.reject_call(&AccountId("teams:org:1".into()))
        .expect("reject leaves active");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert_eq!(
        hub.call_video_account().map(|id| id.0.as_str()),
        Some("teams:org:1")
    );
}

#[test]
fn org_call_leaves_other_account_untouched() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(FakeChat {
        account_id: AccountId("teams:personal:2".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "home",
            "teams:personal:2",
            ContextKind::Personal,
            ConversationKind::Direct,
            "Home",
            0,
            "hi",
        )]),
        messages: Ok(vec![xbabel_core::ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "1".into(),
            body: "personal still here".into(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }]),
        send_error: None,
    })));
    hub.attach_call_provider(Box::new(FakeCall {
        account_id: AccountId("teams:org:1".into()),
        state: None,
    }));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("org call");

    hub.open_conversation("home")
        .expect("Personal Conversation stays openable during Org Call");
    hub.settle_open_history();
    assert_eq!(
        hub.open_thread().unwrap().lines[0].body,
        "personal still here"
    );
    assert!(!hub.can_place_call("home"));
    assert_eq!(
        hub.call_banner().map(|b| b.account_id.0.as_str()),
        Some("teams:org:1")
    );
}

#[test]
fn teams_meeting_borrows_the_session_and_a_connected_call_blocks_join() {
    use xbabel_core::{ConversationKind, MeetingPlatform, SessionHealth};
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let stage = LockStage {
        lock: std::sync::Arc::new(std::sync::Mutex::new(
            xbabel_core::ChromiumProfileLock::default(),
        )),
        held: Vec::new(),
        opens: Vec::new(),
    };
    let mut hub = HubController::boot_with_stage(
        two_teams_config(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(stage),
    )
    .expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "m".into(),
            body: "page".into(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }]),
        send_error: None,
    }));
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:personal:2".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "home",
            "teams:personal:2",
            ContextKind::Personal,
            ConversationKind::Direct,
            "Home",
            0,
            "yo",
        )]),
        messages: Ok(vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "p".into(),
            body: "personal page".into(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }]),
        send_error: None,
    }));
    hub.attach_call_provider(Box::new(FakeCall {
        account_id: AccountId("teams:org:1".into()),
        state: None,
    }));
    hub.refresh_live_inbox();
    let teams_event = UnifiedEvent {
        id: "meet".into(),
        title: "Teams".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        source_accounts: vec![AccountId("teams:org:1".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.microsoft.com/l/meetup-join/abc".into(),
        }],
        ..UnifiedEvent::default()
    };
    hub.cached_events.push(teams_event);
    hub.place_call("ada").expect("call");
    let blocked = hub.join_event_meeting("meet", 10).unwrap_err();
    assert!(blocked.message.contains("blockiert"));
    hub.hangup_call(&AccountId("teams:org:1".into()))
        .expect("hangup");
    hub.join_event_meeting("meet", 11).expect("borrow");
    assert!(hub.send_conversation_text("ada", "nope").is_err());
    assert!(hub.open_conversation("ada").is_err());
    assert_eq!(hub.visible_conversations()[0].title, "Ada");
    hub.receive_incoming_call(&AccountId("teams:org:1".into()), 12);
    assert!(hub.incoming_call_on_meeting_stage());
    assert!(hub.call_banner().is_none());
    hub.open_conversation("home").expect("other account");
    assert!(!hub.can_place_call("home"));
    assert!(hub.join_event_meeting("meet", 12).is_err());
    hub.leave_stage().expect("leave");
    hub.open_conversation("ada").expect("restored");
}

#[test]
fn outgoing_call_stays_dialing_until_connected_and_controls_follow_the_state() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, SessionHealth};

    let placed = Rc::new(RefCell::new(Vec::new()));
    let state = Rc::new(RefCell::new(None));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_call_provider(Box::new(RecordingCall {
        account_id: AccountId("teams:org:1".into()),
        placed: Rc::clone(&placed),
        state: Rc::clone(&state),
    }));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");
    assert_eq!(placed.borrow().as_slice(), ["ada"]);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert!(hub.call_video_account().is_none());
    let dialing = hub.call_actions();
    assert!(dialing.hangup);
    assert!(!dialing.answer && !dialing.reject && !dialing.mute);

    *state.borrow_mut() = Some(CallState::Connected);
    hub.follow_call_state();
    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(
        hub.call_video_account().map(|id| id.0.as_str()),
        Some("teams:org:1")
    );
    let connected = hub.call_actions();
    assert!(connected.mute && connected.hangup);
    assert!(!connected.answer && !connected.reject);
}
