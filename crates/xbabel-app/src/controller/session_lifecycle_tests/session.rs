use super::*;

#[test]
fn interactive_open_starts_one_windowless_session_per_teams_account() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

    hub.open_hub(HubOpenMode::Interactive);

    hub.finish_teams_session_starts();

    let commands = spawn.commands();
    assert_eq!(commands.len(), 2, "one Chromium launch per Teams Account");
    assert!(
        commands.iter().all(|command| {
            command.args.iter().any(|arg| arg == "--headless=new")
                && command.args.iter().all(|arg| !arg.starts_with("--app="))
        }),
        "each Teams Session starts windowless"
    );
    assert!(commands.iter().any(|command| {
        command
            .args
            .iter()
            .any(|arg| arg == "https://teams.cloud.microsoft/")
    }));
    assert!(commands.iter().any(|command| {
        command
            .args
            .iter()
            .any(|arg| arg == "https://teams.live.com/v2/")
    }));
    for spec in hub.teams_session_specs() {
        assert_eq!(
            hub.session_use(&spec.account_id),
            SessionUse::TeamsClient,
            "Account {} is a running Teams Session",
            spec.account_id.0
        );
    }
}

#[test]
fn a_windowless_start_attaches_library_chat_call_and_presence_not_page_bridge() {
    use xbabel_teams::TeamsAccountKind;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);

    hub.open_hub(HubOpenMode::Interactive);

    hub.finish_teams_session_starts();

    for spec in hub.teams_session_specs() {
        assert!(
            hub.has_chat_provider(&spec.account_id),
            "a windowless Session attaches the library Chat Provider"
        );
        if spec.kind == TeamsAccountKind::Personal {
            assert!(
                hub.has_call_provider(&spec.account_id),
                "Personal Call gate attaches so uncaptured calling fails in the open"
            );
        } else {
            assert!(
                !hub.has_call_provider(&spec.account_id),
                "Org Call waits for a real calling transport; no Unconnected stub"
            );
        }
        assert!(
            hub.has_presence_provider(&spec.account_id),
            "a windowless Session attaches the library Presence Provider"
        );
    }

    let personal = hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.kind == TeamsAccountKind::Personal)
        .expect("personal");
    let personal_presence = hub
        .presence_from_provider(&personal.account_id)
        .expect_err("Personal Presence is the library Provider, not the page bridge");
    assert_eq!(
        personal_presence.message, "keine Account-Presence gecacht",
        "windowless start must not install the page bridge; no getpresence ran yet"
    );

    let org = hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.kind == TeamsAccountKind::Org)
        .expect("org");
    assert_eq!(
        hub.list_from_chat_provider(&org.account_id)
            .expect("org list"),
        Vec::new(),
        "Org library Chat answers without scraping the Teams page"
    );
}

#[test]
fn library_chat_presence_and_call_survive_live_port_without_page_bridge() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, ConversationSummary, PresenceStatus};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::org_presence::TeamsOrgLibraryPresence;
    use xbabel_teams::personal_chat::{
        TeamsPersonalLibraryCall, TeamsPersonalLibraryChat, TeamsPersonalLibraryPresence,
    };
    use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);

    let specs: Vec<TeamsSessionSpec> = hub.teams_session_specs();
    let org = specs
        .iter()
        .find(|spec| spec.kind == TeamsAccountKind::Org)
        .expect("org account");
    let personal = specs
        .iter()
        .find(|spec| spec.kind == TeamsAccountKind::Personal)
        .expect("personal account");

    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        org.account_id.clone(),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: org.account_id.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 2,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.attach_org_library_presence(TeamsOrgLibraryPresence::connected(
        org.account_id.clone(),
        PresenceStatus::Available,
    ));
    let call_log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.account_id.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&call_log)),
    ));
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
        personal.account_id.clone(),
        vec![ConversationSummary {
            id: "19:personal_chat@unq.gbl.spaces".into(),
            account_id: personal.account_id.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Personal Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.attach_personal_library_presence(TeamsPersonalLibraryPresence::new(
        personal.account_id.clone(),
    ));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::new(personal.account_id.clone()));

    hub.note_live_session(org.account_id.clone(), 9333);
    hub.note_live_session(personal.account_id.clone(), 9334);
    hub.refresh_live_inbox();

    let org_list = hub
        .list_from_chat_provider(&org.account_id)
        .expect("Org library Chat must survive a live port");
    assert_eq!(org_list[0].title, "Ada Lovelace");
    assert_eq!(
        hub.presence_from_provider(&org.account_id),
        Ok(PresenceStatus::Available),
        "Org library Presence must survive a live port; page bridge is not a source"
    );
    hub.place_call("19:ada_me@unq.gbl.spaces")
        .expect("Org library Call must still place");
    assert_eq!(
        call_log.borrow().as_slice(),
        &[
            "place:19:ada_me@unq.gbl.spaces".to_string(),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
        ]
    );

    let personal_list = hub
        .list_from_chat_provider(&personal.account_id)
        .expect("Personal library Chat must survive a live port");
    assert_eq!(personal_list[0].title, "Personal Ada");
    let personal_presence = hub
        .presence_from_provider(&personal.account_id)
        .expect_err("Personal Presence has no getpresence answer; page bridge is not a substitute");
    assert_eq!(
        personal_presence.message, "keine Account-Presence gecacht",
        "unexpected Personal Presence path"
    );
}

#[test]
fn library_chatsvc_and_calling_errors_surface_in_hub_without_page_bridge_fallback() {
    use xbabel_core::{ConversationKind, ConversationSummary, PresenceStatus};
    use xbabel_teams::TeamsAccountKind;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::org_presence::TeamsOrgLibraryPresence;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn);

    let org = hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.kind == TeamsAccountKind::Org)
        .expect("org account");

    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.account_id.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![xbabel_core::ChatLine::plain("1", "Ship the hub")],
            1,
        )
        .with_send_error("chatsvc send down"),
    );
    hub.attach_org_library_presence(TeamsOrgLibraryPresence::connected(
        org.account_id.clone(),
        PresenceStatus::Available,
    ));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.account_id.clone(),
        FakeOrgCallTransport::failing("calling signalling down"),
    ));

    hub.note_live_session(org.account_id.clone(), 9444);
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");

    hub.send_conversation_text("19:ada_me@unq.gbl.spaces", "ping")
        .expect("the send starts through the action pair");
    hub.poll_chat_actions();
    assert!(
        hub.prepared_stream()
            .expect("open stream")
            .messages
            .iter()
            .any(|message| message.body == "ping"
                && message.pending == Some(crate::controller::chats::PendingMark::NotSent)),
        "a chatsvc send failure shows on its message"
    );

    let call_err = hub
        .place_call("19:ada_me@unq.gbl.spaces")
        .expect_err("calling failure must surface; page bridge is not a fallback");
    assert_eq!(call_err.message, "calling signalling down");
    assert_eq!(
        hub.chat_error(),
        Some("calling signalling down"),
        "calling errors appear in the Hub like chatsvc errors"
    );
    assert!(
        hub.call_banner().is_none(),
        "a failed library Call must not invent a CallBanner via the page bridge"
    );
}

#[test]
fn check_open_issues_no_teams_launch() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

    hub.open_hub(HubOpenMode::Check);

    assert!(
        spawn.commands().is_empty(),
        "--check issues no Teams launch"
    );
    for spec in hub.teams_session_specs() {
        assert_eq!(hub.session_use(&spec.account_id), SessionUse::Down);
    }
}

#[test]
fn mcp_open_issues_no_teams_launch() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());

    hub.open_hub(HubOpenMode::Mcp);

    assert!(spawn.commands().is_empty(), "--mcp issues no Teams launch");
    for spec in hub.teams_session_specs() {
        assert_eq!(hub.session_use(&spec.account_id), SessionUse::Down);
    }
}

#[test]
fn one_account_start_failure_is_status_and_the_other_still_starts() {
    use xbabel_core::{ManagedProcess, ProcessCommand, ProcessSpawner, ProviderError};

    struct FailOrgSpawn {
        inner: RecordingProcessSpawner,
    }

    impl ProcessSpawner for FailOrgSpawn {
        fn chromium_binary(&self) -> Option<String> {
            self.inner.chromium_binary()
        }

        fn spawn(
            &self,
            command: &ProcessCommand,
        ) -> Result<Box<dyn ManagedProcess>, ProviderError> {
            if command.args.iter().any(|arg| arg.contains("teams-org-")) {
                return Err(ProviderError::new("Profil gesperrt"));
            }
            self.inner.spawn(command)
        }
    }

    let recorded = RecordingProcessSpawner::with_binary("chromium-test");
    let spawn = FailOrgSpawn {
        inner: recorded.clone(),
    };
    let mut hub = hub_with_org_and_personal();
    let profiles = tempfile::tempdir().expect("profiles");
    let manager = TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn),
        Duration::ZERO,
    );
    hub.attach_teams_runtime(manager);

    hub.open_hub(HubOpenMode::Interactive);

    hub.finish_teams_session_starts();

    let org = hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.kind == TeamsAccountKind::Org)
        .expect("org account");
    let personal = hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.kind == TeamsAccountKind::Personal)
        .expect("personal account");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.teams_start_status(&org.account_id).as_deref(),
        Some("Profil gesperrt")
    );
    assert_eq!(hub.session_use(&org.account_id), SessionUse::Down);
    assert!(hub.teams_start_status(&personal.account_id).is_none());
    assert_eq!(
        hub.session_use(&personal.account_id),
        SessionUse::TeamsClient
    );
    let commands = recorded.commands();
    assert_eq!(commands.len(), 1);
    assert!(
        commands[0]
            .args
            .iter()
            .any(|arg| arg == "https://teams.live.com/v2/")
    );
    assert!(commands[0].args.iter().any(|arg| arg == "--headless=new"));
}

#[test]
fn slack_matrix_and_talk_attach_without_chromium() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_slack_account(
        "Slack",
        "T01234567",
        "example-team",
        "U0ABCDEF",
        "xoxp-slack-token",
        ContextKind::Work,
    )
    .expect("slack");
    hub.add_matrix_account(
        "Matrix",
        "https://matrix.example.test",
        "@joe:example.test",
        "XBABELDEV1",
        "syt_matrix_access_token",
        ContextKind::Personal,
    )
    .expect("matrix");
    hub.add_talk_account(
        "Talk",
        "https://cloud.example.test",
        "joe",
        "talk-app-password",
        ContextKind::Personal,
    )
    .expect("talk");

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    assert!(
        spawn.commands().is_empty(),
        "Slack, Matrix, and Talk do not launch Chromium"
    );
    let slack = hub.config().slack_accounts[0].account_id.clone();
    let matrix = hub.config().matrix_accounts[0].account_id.clone();
    let talk = hub.config().talk_accounts[0].account_id.clone();
    assert!(hub.has_chat_provider(&slack));
    assert!(hub.has_chat_provider(&matrix));
    assert!(hub.has_chat_provider(&talk));
}

#[test]
fn running_session_stores_graph_token_only_in_the_secret_store() {
    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let db_path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&db_path).expect("db");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams");
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    struct FixedPageReader;
    impl xbabel_teams::session::TeamsSessionPageReader for FixedPageReader {
        fn bring_to_front(&self, _devtools: u16) -> Result<(), ProviderError> {
            Ok(())
        }

        fn graph_token(&self, _devtools: u16) -> Result<Option<String>, ProviderError> {
            Ok(Some("graph-live-token".into()))
        }
        fn probe(
            &self,
            _devtools: u16,
        ) -> Result<xbabel_teams::session::TeamsSessionProbe, ProviderError> {
            Err(ProviderError::new("no probe in this test"))
        }
    }

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    hub.teams_runtime_mut()
        .set_page_reader(Arc::new(FixedPageReader));
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let key = xbabel_core::outlook_graph_secret_key(&account_id);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while hub
        .secrets()
        .get_secret(&key)
        .expect("secret read")
        .is_none()
    {
        assert!(std::time::Instant::now() < deadline, "no Graph token read");
        std::thread::sleep(Duration::from_millis(1));
        hub.take_teams_graph_tokens();
    }

    let config = std::fs::read_to_string(&cfg_path).expect("config");
    assert!(
        !config.contains("graph-live-token"),
        "Graph token must stay out of config.toml"
    );
    let database = std::fs::read(&db_path).expect("sqlite");
    assert!(
        !database
            .windows(b"graph-live-token".len())
            .any(|window| window == b"graph-live-token"),
        "Graph token must stay out of SQLite"
    );
}

#[test]
fn no_fresh_token_without_refresh_refusal_opens_the_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.note_teams_chat_token_failure(
        &account_id,
        "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All [teams: page visible, 18 plain / 2 sealed cache entries (2 opened)]",
    );

    let commands = spawn.commands();
    assert_eq!(commands.len(), 2, "chat token failure opens the window");
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "NoFreshToken without refresh refusal opens the sign-in window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn a_token_teams_web_renews_itself_opens_no_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.note_teams_chat_token_failure(
        &account_id,
        "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: Teams web renews its tokens itself)",
    );

    assert_eq!(
        spawn.commands().len(),
        1,
        "the signed-in page stays windowless"
    );
}

#[test]
fn an_expired_spa_refresh_token_keeps_the_sign_in_window_open() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.note_teams_chat_token_failure(
        &account_id,
        "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: invalid_grant: AADSTS700084: The refresh token was issued to a single page app (SPA)) [teams: page visible, 18 plain / 2 sealed cache entries (2 opened)]",
    );
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a connected Teams page must not hide the sign-in window while the SPA refresh token is expired"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "AADSTS700084 opens the sign-in window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn teams_web_asking_to_sign_in_again_keeps_the_sign_in_window_open() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.note_teams_chat_token_failure(
        &account_id,
        "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: interaction_required: Teams web asks to sign in again) [teams: page visible, 18 plain / 2 sealed cache entries (2 opened)]",
    );
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a connected Teams page must not hide the sign-in window Teams web asks for"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "Teams web asking to sign in again opens the sign-in window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn session_failure_for_an_expired_spa_token_opens_the_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id,
        message: "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: invalid_grant: AADSTS700084: The refresh token was issued to a single page app (SPA), and therefore has a fixed, limited lifetime of 1.00:00:00, and cannot be extended. It is now expired and a new sign in request must be sent by the SPA to the sign in page.) [teams: page visible, 19 plain / 0 sealed cache entries (0 opened)]".to_string(),
    });

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a session failure for an expired SPA refresh token opens the sign-in window"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "AADSTS700084 from a session failure opens the sign-in window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn session_failure_with_no_teams_tab_opens_the_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id,
        message: "no open Teams or Outlook tab in the browser".to_string(),
    });

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a missing Teams tab opens the sign-in window"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "NoAppTab opens the sign-in window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn session_failure_on_the_microsoft_sign_in_page_opens_the_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id: account_id.clone(),
        message: "Microsoft 365 login required: sign in in the browser window".to_string(),
    });

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a windowless page waiting on the Microsoft sign-in needs the window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));

    hub.apply_teams_probe_status(&account_id, TeamsProbeStatus::Connected);
    let commands = spawn.commands();
    assert_eq!(commands.len(), 3, "the finished sign-in closes the window");
    assert!(commands[2].args.iter().any(|arg| arg == "--headless=new"));
}

#[test]
fn session_failure_when_the_browser_port_refuses_opens_the_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id,
        message: "no browser on http://127.0.0.1:37825: Connection refused (os error 111)"
            .to_string(),
    });

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a refused browser port opens the sign-in window"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "connection refused opens the sign-in window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn a_connected_account_does_not_restart_the_browser_in_a_circle() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);

    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id: account_id.clone(),
        message: "no browser on http://127.0.0.1:37825: Connection refused (os error 111)"
            .to_string(),
    });
    hub.apply_teams_session_probe(&account_id);
    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id,
        message: "no open Teams or Outlook tab in the browser".to_string(),
    });

    assert_eq!(
        spawn.commands().len(),
        1,
        "a connected account stays on the running browser"
    );
    assert!(
        spawn.commands()[0]
            .args
            .iter()
            .any(|arg| arg == "--headless=new"),
        "the connected session stays windowless"
    );
}

#[test]
fn a_connected_sign_in_window_is_not_closed_and_reopened() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    let status = Arc::new(Mutex::new(TeamsProbeStatus::Loading));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id: account_id.clone(),
        message: "no open Teams or Outlook tab in the browser".to_string(),
    });
    *status.lock().expect("probe") = TeamsProbeStatus::Connected;
    hub.apply_teams_session_probe(&account_id);
    *status.lock().expect("probe") = TeamsProbeStatus::Loading;
    hub.apply_teams_session_probe(&account_id);
    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id,
        message: "no browser on http://127.0.0.1:37825: Connection refused (os error 111)"
            .to_string(),
    });

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a connected sign-in window stays up instead of closing and opening again"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "the sign-in window stays visible"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn a_recovered_chat_list_closes_the_spa_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.note_teams_chat_token_failure(
        &account_id,
        "no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All (token refresh failed in teams: invalid_grant: AADSTS700084: SPA)",
    );

    hub.note_teams_chat_list_recovered(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        3,
        "a recovered chat list closes the sign-in window"
    );
    assert!(commands[2].args.iter().any(|arg| arg == "--headless=new"));
}

#[test]
fn a_probe_that_needs_sign_in_opens_the_sign_in_window_and_keeps_the_start_control() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::NeedsSignIn,
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();

    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(commands.len(), 2, "the probe reading applies");
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "NeedsSignIn opens the sign-in window"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    assert!(
        hub.chats_and_calls_offer_start_control(&account_id),
        "NeedsSignIn keeps the Chats and Calls start control"
    );
}

#[test]
fn loading_probe_keeps_the_window_closed_and_hides_the_start_control() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::Loading,
    }));

    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        1,
        "a loading probe does not open a sign-in window"
    );
    assert!(
        commands[0].args.iter().any(|arg| arg == "--headless=new")
            && commands[0]
                .args
                .iter()
                .all(|arg| !arg.starts_with("--app=")),
        "the running Session stays windowless while the probe is loading"
    );
    assert!(
        !hub.chats_and_calls_offer_start_control(&account_id),
        "Chats and Calls offer no start control while the probe is loading"
    );
}

#[test]
fn needs_sign_in_on_a_running_session_opens_the_sign_in_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::NeedsSignIn,
    }));

    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "NeedsSignIn opens the sign-in window on the running Session"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/")),
        "the sign-in window is the visible Teams launch"
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
}

#[test]
fn an_open_teams_page_drops_the_missing_tab_line_from_the_group_list() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    let status = Arc::new(Mutex::new(TeamsProbeStatus::Connected));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);
    hub.cached_conversations.push(ConversationSummary {
        id: "jour-fix".into(),
        account_id: account_id.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::MeetingChat,
        title: "IT Jour Fix".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.set_section(HubSection::Groups);

    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id: account_id.clone(),
        message: "no open Teams or Outlook tab in the browser".into(),
    });
    hub.apply_teams_session_probe(&account_id);

    let titles: Vec<String> = hub
        .group_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["IT Jour Fix".to_string()]);
    assert_eq!(hub.shown_status_error(), None);
    assert_eq!(hub.teams_start_status(&account_id), None);
}
