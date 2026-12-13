use super::*;

#[test]
fn hub_call_stage_shows_remote_participant_tiles_and_self_view_pip_only_when_camera_enabled() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{
        CallEvent, CallMediaSurface, CallTile, ConversationKind, ConversationSummary, Participant,
        VideoKey, VideoPicture,
    };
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
            title: "Ada Lovelace".into(),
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
    hub.place_call("ada").expect("place audio");

    hub.apply_call_event(
        account_id.clone(),
        CallEvent::Media(CallMediaSurface {
            tiles: vec![CallTile {
                participant: Participant {
                    id: "8:orgid:ada".into(),
                    display_name: "Ada Lovelace".into(),
                    email: None,
                },
            }],
            shared_screen: None,
        }),
    );
    hub.apply_call_event(
        account_id.clone(),
        CallEvent::VideoReady(vec![(
            VideoKey::Participant("8:orgid:ada".into()),
            VideoPicture {
                width: 4,
                height: 2,
                bgra: vec![255; 4 * 2 * 4],
            },
        )]),
    );

    let stage_audio = hub.call_stage_view_model().expect("stage visible");
    assert_eq!(stage_audio.remote_tiles.len(), 1);
    assert_eq!(stage_audio.remote_tiles[0].display_name, "Ada Lovelace");
    assert_eq!(
        stage_audio.remote_tiles[0].video_key,
        VideoKey::Participant("8:orgid:ada".into())
    );
    assert!(stage_audio.self_view_pip.is_none());

    hub.toggle_camera(&account_id).expect("enable camera");
    let stage_video = hub.call_stage_view_model().expect("stage visible");
    let pip = stage_video.self_view_pip.expect("self view PiP visible");
    assert_eq!(pip.video_key, VideoKey::LocalCamera);
    assert!(pip.mirrored);
    assert_eq!(pip.label, "Eigene Kamera");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    let stage_en = hub.call_stage_view_model().expect("stage en");
    assert_eq!(stage_en.self_view_pip.expect("pip").label, "You");
}

#[test]
fn joining_work_teams_meeting_opens_org_call_not_meeting_stage() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::MeetingPlatform;
    use xbabel_store::InMemorySecretStore;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        two_teams_config(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
            closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
        }),
    )
    .expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    let url = "https://teams.microsoft.com/l/meetup-join/org-room";
    hub.cached_events.push(UnifiedEvent {
        id: "work-meet".into(),
        title: "Townhall".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        source_accounts: vec![AccountId("teams:org:1".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: url.into(),
        }],
        ..UnifiedEvent::default()
    });

    hub.join_event_meeting("work-meet", 11)
        .expect("Org Teams meeting joins as Call");

    assert!(hub.active_stage().is_none(), "must not open MeetingStage");
    assert!(opened.borrow().is_empty(), "stage must stay closed");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    assert_eq!(
        hub.call_banner().map(|banner| banner.account_id.0.as_str()),
        Some("teams:org:1")
    );
    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(
        log.borrow().as_slice(),
        &[
            format!("join:{url}"),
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
fn joining_personal_teams_meeting_stays_on_meeting_stage() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::MeetingPlatform;
    use xbabel_store::InMemorySecretStore;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        two_teams_config(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
            closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
        }),
    )
    .expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    let url = "https://teams.live.com/meet/pers-room";
    hub.cached_events.push(UnifiedEvent {
        id: "pers-meet".into(),
        title: "Family".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        source_accounts: vec![AccountId("teams:personal:2".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: url.into(),
        }],
        ..UnifiedEvent::default()
    });

    hub.join_event_meeting("pers-meet", 11)
        .expect("Personal Teams meeting joins MeetingStage");

    assert!(hub.call_banner().is_none(), "must not open a Call");
    assert!(
        log.borrow().is_empty(),
        "Org Call transport must stay quiet"
    );
    assert_eq!(
        hub.active_stage().map(|stage| stage.account_id.0.as_str()),
        Some("teams:personal:2")
    );
    assert_eq!(
        opened.borrow().as_slice(),
        &[(
            AccountId("teams:personal:2".into()),
            ContextKind::Personal,
            url.to_string()
        )]
    );
}

#[test]
fn non_teams_meeting_platforms_stay_on_meeting_stage() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::MeetingPlatform;
    use xbabel_store::InMemorySecretStore;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        two_teams_config(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
            closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
        }),
    )
    .expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));

    let platforms = [
        (
            "meet",
            MeetingPlatform::GoogleMeet,
            "https://meet.google.com/abc-defg-hij",
        ),
        (
            "zoom",
            MeetingPlatform::Zoom,
            "https://company.zoom.us/j/123456789",
        ),
        (
            "jitsi",
            MeetingPlatform::Jitsi,
            "https://meet.jit.si/xbabel-sync",
        ),
        (
            "talk",
            MeetingPlatform::NextcloudTalk,
            "https://cloud.work.lan/apps/spreed/?call=abc",
        ),
        (
            "bbb",
            MeetingPlatform::BigBlueButton,
            "https://bbb.example.org/rooms/abc-123/join",
        ),
    ];
    for (id, platform, url) in platforms {
        hub.cached_events.push(UnifiedEvent {
            id: id.into(),
            title: id.into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![AccountId("teams:org:1".into())],
            meeting_links: vec![MeetingLink {
                platform,
                url: url.into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting(id, 11)
            .unwrap_or_else(|err| panic!("{id} should open MeetingStage: {err}"));
        assert!(hub.call_banner().is_none(), "{id} must not become a Call");
        assert_eq!(
            hub.active_stage().map(|stage| stage.link.platform),
            Some(platform),
            "{id} must stay on MeetingStage"
        );
        hub.leave_stage()
            .unwrap_or_else(|err| panic!("leave {id}: {err}"));
    }
    assert!(
        log.borrow().is_empty(),
        "Org Call transport must stay quiet"
    );
    assert_eq!(opened.borrow().len(), 5);
}

#[test]
fn joins_event_into_stage_tracks_active_state_and_leaves_cleanly() {
    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
    let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let ev = UnifiedEvent {
        id: "ev-join".into(),
        title: "Architecture Sync".into(),
        start_epoch_secs: 10_000,
        end_epoch_secs: 11_800,
        source_accounts: vec![AccountId("work-teams".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.microsoft.com/l/meetup-join/arch".into(),
        }],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&ev).expect("seed join event");

    let stage = FakeStage {
        opened: std::rc::Rc::clone(&opened),
        muted: std::rc::Rc::clone(&muted),
        closed: std::rc::Rc::clone(&closed),
    };
    let mut hub = HubController::boot_with_stage(
        config,
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(stage),
    )
    .expect("boot with stage");

    assert!(hub.active_stage().is_none());
    hub.join_event_meeting("ev-join", 10_005)
        .expect("join meeting");
    let active = hub.active_stage().expect("MeetingStage after join").clone();
    assert_eq!(active.event_id, "ev-join");
    assert_eq!(active.title, "Architecture Sync");
    assert_eq!(active.link.platform, MeetingPlatform::Teams);
    assert_eq!(active.started_epoch_secs, 10_005);
    assert_eq!(opened.borrow().len(), 1);
    assert_eq!(opened.borrow()[0].1, ContextKind::Work);

    let mute_res = hub.toggle_stage_mute().expect("toggle mute");
    assert_eq!(mute_res, "muted");
    assert!(hub.active_stage().unwrap().muted);

    hub.leave_stage().expect("leave stage");
    assert!(hub.active_stage().is_none());
    assert_eq!(*closed.borrow(), 1);
}

#[test]
fn join_event_meeting_surfaces_stage_error_and_keeps_stage_inactive() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-talk-fail".into(),
            title: "Talk Call".into(),
            start_epoch_secs: 10_000,
            end_epoch_secs: 11_800,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::NextcloudTalk,
                url: "https://cloud.work.lan/apps/spreed/?call=x".into(),
            }],
            ..UnifiedEvent::default()
        })
        .expect("seed");
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(ErrStage),
    )
    .expect("boot");
    let err = hub
        .join_event_meeting("ev-talk-fail", 10_005)
        .expect_err("stage open must fail");
    assert!(err.message.contains("Stage spawn failed"));
    assert!(hub.active_stage().is_none());
}

#[test]
fn teams_session_holds_the_partition_so_the_stage_does_not_spawn() {
    use std::time::Duration;
    use xbabel_core::{ChromiumProfileLock, MeetingLink, MeetingPlatform, RecordingProcessSpawner};
    use xbabel_stage::MeetingStageController;
    use xbabel_stage::chromium::ChromiumStageController;
    use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};
    use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

    let dir = tempfile::tempdir().expect("profile dir");
    let lock = std::sync::Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default()));
    let teams_spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let stage_spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut teams = TeamsSessionManager::with_runtime(
        dir.path().to_path_buf(),
        lock.clone(),
        Box::new(teams_spawn.clone()),
        Duration::ZERO,
    );
    let mut stage = ChromiumStageController::with_runtime(
        dir.path().to_path_buf(),
        lock,
        Box::new(stage_spawn.clone()),
    );
    let account = AccountId("teams:org:1".into());
    let spec = TeamsSessionSpec {
        account_id: account.clone(),
        context: ContextKind::Work,
        kind: TeamsAccountKind::Org,
        partition_name: "teams-org-1".into(),
    };
    teams
        .begin_session_start(&spec, TeamsLaunchMode::Headless, spec.entry_url())
        .expect("begin teams");

    let err = stage
        .open_stage_in_context(
            &account,
            ContextKind::Work,
            &MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting".into(),
            },
            None,
        )
        .expect_err("partition busy");
    assert!(err.to_string().contains("bereits"));
    assert_eq!(teams_spawn.commands().len(), 1);
    assert!(
        teams_spawn.commands()[0]
            .args
            .iter()
            .any(|arg| arg == "--headless=new")
    );
    assert!(stage_spawn.commands().is_empty());
}

#[test]
fn active_sip_call_blocks_meeting_stage_join() {
    use xbabel_core::{MeetingLink, MeetingPlatform};

    let (mut hub, endpoint_id, account_id) = boot_sip_hub();
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    hub.store
        .upsert_unified_event(&UnifiedEvent {
            id: "meet-1".into(),
            title: "Standup".into(),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_003_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/xbabel-test".into(),
            }],
            ..UnifiedEvent::default()
        })
        .expect("event");
    hub.refresh_from_store().expect("refresh");
    let err = hub
        .join_event_meeting("meet-1", 1_700_000_100)
        .expect_err("blocked");
    assert_eq!(
        err.message,
        "Ein aktiver Call blockiert den Meeting-Beitritt"
    );
    hub.hangup_call(&account_id).expect("hangup");
    hub.join_event_meeting("meet-1", 1_700_000_100)
        .expect("join after hangup");
}

#[test]
fn english_active_call_blocks_the_meeting_stage() {
    use xbabel_core::{MeetingLink, MeetingPlatform};

    let (mut hub, endpoint_id, _account_id) = boot_sip_hub();
    hub.resolve_interface_language("en");
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    hub.store
        .upsert_unified_event(&UnifiedEvent {
            id: "meet-1".into(),
            title: "Standup".into(),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_003_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/xbabel-test".into(),
            }],
            ..UnifiedEvent::default()
        })
        .expect("event");
    hub.refresh_from_store().expect("refresh");
    let err = hub
        .join_event_meeting("meet-1", 1_700_000_100)
        .expect_err("blocked");
    assert_eq!(err.message, "An active call blocks joining the meeting");
}

#[test]
fn hiding_leaves_the_meeting_stage_up() {
    use xbabel_core::{TrayPointer, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.active_stage = Some(ActiveStageInfo {
        event_id: "meet".into(),
        title: "Standup".into(),
        account_id: AccountId("acct".into()),
        context: ContextKind::Work,
        link: MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/standup".into(),
        },
        started_epoch_secs: 1_700_000_000,
        muted: false,
    });
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Left { focused: true }));
    assert!(!hub.hub_window_visible());
    assert_eq!(
        hub.active_stage().map(|stage| stage.event_id.as_str()),
        Some("meet")
    );
    assert_eq!(
        hub.active_stage().map(|stage| stage.title.as_str()),
        Some("Standup")
    );
}
