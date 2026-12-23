use super::*;

#[test]
fn needs_sign_in_after_the_session_was_connected_opens_the_sign_in_window() {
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
    assert_eq!(
        spawn.commands().len(),
        1,
        "a connected Session keeps the window closed"
    );

    *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "NeedsSignIn opens the sign-in window after the Session was connected"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
    );
}

#[test]
fn connected_sign_in_window_restarts_the_account_once_without_a_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));

    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);
    *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        3,
        "the connected sign-in window restarts the Account once"
    );
    assert!(
        commands[2].args.iter().any(|arg| arg == "--headless=new")
            && commands[2]
                .args
                .iter()
                .all(|arg| !arg.starts_with("--app=")),
        "that restart is without a window"
    );
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
}

#[test]
fn the_same_sign_in_does_not_cycle_the_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));

    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);
    hub.apply_teams_session_probe(&account_id);
    *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
    hub.apply_teams_session_probe(&account_id);
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        3,
        "the same sign-in opens the window once and restarts once"
    );
    assert!(commands[0].args.iter().any(|arg| arg == "--headless=new"));
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
    );
    assert!(
        commands[2].args.iter().any(|arg| arg == "--headless=new")
            && commands[2]
                .args
                .iter()
                .all(|arg| !arg.starts_with("--app="))
    );
}

#[test]
fn stop_leaves_the_account_down_for_the_rest_of_the_run() {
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

    hub.stop_teams_account(&account_id);
    hub.apply_teams_session_probe(&account_id);

    assert_eq!(
        hub.session_use(&account_id),
        SessionUse::Down,
        "Stop leaves the Account down"
    );
    assert!(
        hub.teams_runtime().launch_mode(&account_id).is_none(),
        "Stop closes the Chromium process"
    );
    assert_eq!(
        spawn.commands().len(),
        1,
        "Stop does not start that Account again in this run"
    );
}

#[test]
fn the_interactive_poll_leaves_an_exited_process_down_for_the_run() {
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

    spawn.mark_latest_exited();
    hub.poll_teams_sessions();

    assert_eq!(
        hub.session_use(&account_id),
        SessionUse::Down,
        "an exited process stays down for the run"
    );
    assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
    assert_eq!(
        spawn.commands().len(),
        1,
        "the poll does not start that Account again"
    );
}

#[test]
fn a_process_that_exits_on_its_own_leaves_the_account_down_for_the_rest_of_the_run() {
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

    spawn.mark_latest_exited();
    hub.reconcile_teams_processes();
    hub.apply_teams_session_probe(&account_id);

    assert_eq!(
        hub.session_use(&account_id),
        SessionUse::Down,
        "an exited process leaves the Account down"
    );
    assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
    assert_eq!(
        spawn.commands().len(),
        1,
        "an exit does not start that Account again in this run"
    );
}

#[test]
fn a_closed_window_leaves_the_account_down_for_the_rest_of_the_run() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);
    hub.finish_teams_session_starts();
    assert!(
        spawn.commands()[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=")),
        "the sign-in window is open before it is closed"
    );

    spawn.mark_latest_exited();
    hub.reconcile_teams_processes();
    hub.apply_teams_session_probe(&account_id);

    assert_eq!(
        hub.session_use(&account_id),
        SessionUse::Down,
        "closing the window leaves the Account down"
    );
    assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
    assert_eq!(
        spawn.commands().len(),
        2,
        "closing the window does not open another one in this run"
    );
}

#[test]
fn the_next_interactive_open_starts_the_account_without_a_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.stop_teams_account(&account_id);

    hub.open_hub(HubOpenMode::Interactive);

    hub.finish_teams_session_starts();

    let commands = spawn.commands();
    assert_eq!(commands.len(), 2, "the next Hub open starts the Account");
    assert!(
        commands[1].args.iter().any(|arg| arg == "--headless=new")
            && commands[1]
                .args
                .iter()
                .all(|arg| !arg.starts_with("--app=")),
        "that start is without a window"
    );
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
}

#[test]
fn the_hub_does_not_remember_a_switched_off_teams_account() {
    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let before_stop = std::fs::read_to_string(&cfg_path).expect("config");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.stop_teams_account(&account_id);

    let after_stop = std::fs::read_to_string(&cfg_path).expect("config");
    assert_eq!(
        after_stop, before_stop,
        "Stop does not write a switched-off Teams Account into config"
    );

    let config = xbabel_store::load_config(&cfg_path).expect("reload");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut again = HubController::boot_with_secrets(
        config,
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot again");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let _profiles = attach_recording_runtime(&mut again, spawn.clone());
    again.open_hub(HubOpenMode::Interactive);
    again.finish_teams_session_starts();

    let commands = spawn.commands();
    assert_eq!(commands.len(), 1, "the Account is still configured");
    assert!(
        commands[0].args.iter().any(|arg| arg == "--headless=new")
            && commands[0]
                .args
                .iter()
                .all(|arg| !arg.starts_with("--app=")),
        "the next Hub start tries a windowless Session"
    );
    assert_eq!(again.session_use(&account_id), SessionUse::TeamsClient);
}

#[test]
fn chats_and_calls_hide_the_start_control_while_the_session_is_connected() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::Connected,
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);

    assert!(
        !hub.chats_and_calls_offer_start_control(&account_id),
        "a connected Session has no Chats or Calls start control"
    );
}

#[test]
fn chats_and_calls_show_the_start_control_when_the_session_is_down() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::Connected,
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);
    hub.stop_teams_account(&account_id);

    assert!(
        hub.chats_and_calls_offer_start_control(&account_id),
        "Chats and Calls offer a start control when the Session is down"
    );
}

#[test]
fn chats_and_calls_show_the_start_control_when_the_session_needs_sign_in() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::NeedsSignIn,
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);

    assert!(
        hub.chats_and_calls_offer_start_control(&account_id),
        "Chats and Calls offer a start control when the Session needs sign-in"
    );
}

#[test]
fn the_chats_and_calls_start_control_opens_the_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.stop_teams_account(&account_id);
    assert!(hub.chats_and_calls_offer_start_control(&account_id));

    hub.open_teams_window_from_chats_or_calls(&account_id);
    hub.finish_teams_session_starts();

    let commands = spawn.commands();
    assert_eq!(commands.len(), 2, "the start control opens the window");
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
    );
    assert!(commands[1].args.iter().all(|arg| arg != "--headless=new"));
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
}

#[test]
fn a_settings_window_stays_open_when_the_connected_probe_runs_again() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::Connected,
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);

    hub.open_teams_window_from_settings(&account_id);
    hub.finish_teams_session_starts();
    hub.apply_teams_session_probe(&account_id);

    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        2,
        "a connected probe does not retract the Settings window"
    );
    assert!(
        commands[1]
            .args
            .iter()
            .any(|arg| arg.starts_with("--app=https://teams.cloud.microsoft/"))
    );
    assert_eq!(
        hub.teams_runtime().launch_mode(&account_id),
        Some(TeamsLaunchMode::Visible)
    );
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
}

#[test]
fn a_connected_probe_does_not_retract_a_settings_window_after_sign_in() {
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
    hub.open_teams_window_from_settings(&account_id);
    hub.finish_teams_session_starts();

    *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
    hub.apply_teams_session_probe(&account_id);
    *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
    hub.apply_teams_session_probe(&account_id);

    assert_eq!(
        hub.teams_runtime().launch_mode(&account_id),
        Some(TeamsLaunchMode::Visible),
        "a connected probe leaves the Settings window open"
    );
    assert!(
        spawn
            .commands()
            .iter()
            .skip(1)
            .all(|command| command.args.iter().all(|arg| arg != "--headless=new")),
        "the Settings window is not replaced by a windowless Session"
    );
}

#[test]
fn stop_closes_the_settings_window_for_the_rest_of_the_run() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::Connected,
    }));
    let account_id = hub.teams_session_specs()[0].account_id.clone();
    hub.apply_teams_session_probe(&account_id);
    hub.open_teams_window_from_settings(&account_id);
    let launches_while_open = spawn.commands().len();

    hub.stop_teams_account(&account_id);
    hub.apply_teams_session_probe(&account_id);

    assert_eq!(hub.session_use(&account_id), SessionUse::Down);
    assert!(hub.teams_runtime().launch_mode(&account_id).is_none());
    assert_eq!(
        spawn.commands().len(),
        launches_while_open,
        "Stop does not open the Settings window again in this run"
    );
}

#[test]
fn the_next_hub_start_drops_the_settings_window() {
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
    hub.open_teams_window_from_settings(&account_id);

    hub.open_hub(HubOpenMode::Interactive);

    hub.finish_teams_session_starts();

    let commands = spawn.commands();
    assert!(
        commands.last().is_some_and(|command| {
            command.args.iter().any(|arg| arg == "--headless=new")
                && command.args.iter().all(|arg| !arg.starts_with("--app="))
        }),
        "the next Hub start tries a windowless Session"
    );
    assert_eq!(
        hub.teams_runtime().launch_mode(&account_id),
        Some(TeamsLaunchMode::Headless)
    );

    *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
    hub.apply_teams_session_probe(&account_id);
    hub.finish_teams_session_starts();
    assert_eq!(
        hub.teams_runtime().launch_mode(&account_id),
        Some(TeamsLaunchMode::Visible),
        "the next Hub start no longer keeps the Settings window"
    );
}

#[test]
fn stop_ends_the_settings_choice_so_sign_in_can_return_windowless() {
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
    hub.open_teams_window_from_settings(&account_id);
    hub.stop_teams_account(&account_id);
    hub.open_teams_window_from_chats_or_calls(&account_id);
    hub.finish_teams_session_starts();

    *status.lock().expect("probe status") = TeamsProbeStatus::NeedsSignIn;
    hub.apply_teams_session_probe(&account_id);
    *status.lock().expect("probe status") = TeamsProbeStatus::Connected;
    hub.apply_teams_session_probe(&account_id);
    hub.finish_teams_session_starts();

    assert_eq!(
        hub.teams_runtime().launch_mode(&account_id),
        Some(TeamsLaunchMode::Headless),
        "Stop ends the Settings window, so sign-in returns to windowless"
    );
}

#[test]
fn a_call_on_the_teams_client_shows_that_accounts_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    hub.cached_conversations.push(direct_chat(org.clone()));
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: org.clone(),
        state: None,
    }));

    hub.place_call("ada").expect("call");

    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    let latest = spawn.commands().pop().expect("a Call relaunches Chromium");
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "--app=https://teams.cloud.microsoft/"),
        "a Call on the Teams client shows that Account's window"
    );
    assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn hub_owned_call_media_keeps_the_session_windowless() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallScreenShare, CallTile, Participant};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    hub.cached_conversations.push(direct_chat(org.clone()));
    let before = spawn.commands().len();
    let ada = Participant {
        id: "ada".into(),
        display_name: "Ada".into(),
        email: None,
    };
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        )
        .with_media_fixture(
            vec![CallTile {
                participant: ada.clone(),
            }],
            Some(CallScreenShare { participant: ada }),
        ),
    );

    hub.place_call("ada").expect("call");

    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    assert!(
        hub.call_media_surface().is_some(),
        "Hub Call surface owns tiles and shared screen"
    );
    assert_eq!(
        spawn.commands().len(),
        before,
        "Hub-owned Call media must not open a second Teams window"
    );
    assert!(!matches!(hub.teams_window_mode(&org), TeamsWindow::Call(_)));
}

#[test]
fn joining_an_org_meeting_keeps_the_session_windowless_before_media() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    let before = spawn.commands().len();
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.cached_events.push(teams_meeting(org.clone()));

    hub.join_event_meeting("meet", 11)
        .expect("Org Teams meeting joins as Call");

    assert_eq!(hub.session_use(&org), SessionUse::InCall);
    assert!(
        hub.call_media_surface().is_none(),
        "join reports Connected before the first media surface"
    );
    assert_eq!(
        spawn.commands().len(),
        before,
        "an Org meeting join must not open a second Teams window"
    );
    assert!(!matches!(hub.teams_window_mode(&org), TeamsWindow::Call(_)));
}

#[test]
fn a_call_restores_the_windowless_session_when_it_ends() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    hub.cached_conversations.push(direct_chat(org.clone()));
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.place_call("ada").expect("call");

    hub.hangup_call(&org).expect("hangup");

    assert_eq!(hub.session_use(&org), SessionUse::TeamsClient);
    let latest = spawn.commands().pop().expect("ending the Call relaunches");
    assert!(
        latest.args.iter().any(|arg| arg == "--headless=new"),
        "ending the Call returns to the windowless Session"
    );
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "https://teams.cloud.microsoft/")
    );
    assert!(latest.args.iter().all(|arg| !arg.starts_with("--app=")));
}

#[test]
fn a_remote_end_restores_the_windowless_session() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    hub.cached_conversations.push(direct_chat(org.clone()));
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.place_call("ada").expect("call");

    hub.apply_call_event(org.clone(), xbabel_core::CallEvent::State(CallState::Ended));

    let latest = spawn.commands().pop().expect("ending the Call relaunches");
    assert!(
        latest.args.iter().any(|arg| arg == "--headless=new"),
        "a remote end returns to the windowless Session"
    );
}

#[test]
fn a_call_keeps_the_sign_in_window_that_was_in_force() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    let status = Arc::new(Mutex::new(TeamsProbeStatus::NeedsSignIn));
    hub.set_teams_session_probe(Box::new(SettableSessionProbe {
        status: Arc::clone(&status),
    }));
    hub.apply_teams_session_probe(&org);
    hub.cached_conversations.push(direct_chat(org.clone()));
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.place_call("ada").expect("call");

    hub.hangup_call(&org).expect("hangup");

    assert_eq!(hub.session_use(&org), SessionUse::TeamsClient);
    let latest = spawn.commands().pop().expect("the Call ends on a launch");
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "--app=https://teams.cloud.microsoft/"),
        "ending the Call keeps the sign-in window"
    );
    assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn a_call_restores_the_settings_window_when_it_ends() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let org = org_account_id(&hub);
    hub.open_teams_window_from_settings(&org);
    hub.cached_conversations.push(direct_chat(org.clone()));
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: org.clone(),
        state: None,
    }));
    hub.place_call("ada").expect("call");

    hub.hangup_call(&org).expect("hangup");

    assert_eq!(hub.session_use(&org), SessionUse::TeamsClient);
    let latest = spawn.commands().pop().expect("the Call ends on a launch");
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "--app=https://teams.cloud.microsoft/"),
        "a Settings window stays open after the Call"
    );
    assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn a_teams_meeting_shows_the_same_session_on_the_meeting_url() {
    // Personal Teams stays MeetingStage; Org library Call owns Org meetings (ticket 13/14).
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let personal = personal_account_id(&hub);
    let personal_dir = spawn
        .commands()
        .into_iter()
        .find(|command| {
            command
                .args
                .iter()
                .any(|arg| arg == "https://teams.live.com/v2/")
        })
        .and_then(|command| user_data_dir(&command).map(str::to_string))
        .expect("the personal Session already has a profile");
    hub.cached_events.push(teams_meeting(personal.clone()));

    hub.join_event_meeting("meet", 11).expect("borrow");

    assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
    let commands = spawn.commands();
    assert_eq!(
        commands.len(),
        3,
        "the meeting restarts that Account's one Chromium"
    );
    let latest = commands.last().expect("meeting launch");
    assert_eq!(user_data_dir(latest), Some(personal_dir.as_str()));
    assert!(
        latest
            .args
            .iter()
            .any(|arg| { arg == "--app=https://teams.microsoft.com/l/meetup-join/abc" }),
        "the same Session is shown on the meeting URL"
    );
    assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
}

#[test]
fn leaving_a_teams_meeting_restores_the_windowless_session() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let personal = personal_account_id(&hub);
    hub.cached_events.push(teams_meeting(personal.clone()));
    hub.join_event_meeting("meet", 11).expect("borrow");

    hub.leave_stage().expect("leave");

    assert!(hub.active_stage().is_none());
    assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
    let latest = spawn.commands().pop().expect("leaving relaunches");
    assert!(
        latest.args.iter().any(|arg| arg == "--headless=new"),
        "leaving the MeetingStage returns to the windowless Session"
    );
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "https://teams.live.com/v2/")
    );
    assert!(latest.args.iter().all(|arg| !arg.starts_with("--app=")));
}

#[test]
fn leaving_a_teams_meeting_keeps_the_sign_in_window_that_was_in_force() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let personal = personal_account_id(&hub);
    hub.set_teams_session_probe(Box::new(ScriptedSessionProbe {
        status: TeamsProbeStatus::NeedsSignIn,
    }));
    hub.apply_teams_session_probe(&personal);
    hub.cached_events.push(teams_meeting(personal.clone()));
    hub.join_event_meeting("meet", 11).expect("borrow");

    hub.leave_stage().expect("leave");

    assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
    let latest = spawn.commands().pop().expect("leaving relaunches");
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "--app=https://teams.live.com/v2/"),
        "leaving keeps the sign-in window"
    );
    assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
    assert!(latest.args.iter().all(|arg| !arg.contains("meetup-join")));
}

#[test]
fn leaving_a_teams_meeting_restores_the_settings_window() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let personal = personal_account_id(&hub);
    hub.open_teams_window_from_settings(&personal);
    hub.cached_events.push(teams_meeting(personal.clone()));
    hub.join_event_meeting("meet", 11).expect("borrow");

    hub.leave_stage().expect("leave");

    assert_eq!(hub.session_use(&personal), SessionUse::TeamsClient);
    let latest = spawn.commands().pop().expect("leaving relaunches");
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "--app=https://teams.live.com/v2/"),
        "leaving restores the Settings window"
    );
    assert!(latest.args.iter().all(|arg| arg != "--headless=new"));
    assert!(latest.args.iter().all(|arg| !arg.contains("meetup-join")));
}

#[test]
fn answering_a_call_during_a_borrowed_meeting_stage_leaves_that_stage() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let personal = personal_account_id(&hub);
    hub.cached_events.push(teams_meeting(personal.clone()));
    hub.join_event_meeting("meet", 11).expect("borrow");
    let launches_while_borrowed = spawn.commands().len();
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: personal.clone(),
        state: None,
    }));

    hub.answer_call(&personal).expect("answer");

    assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
    assert_eq!(
        hub.active_stage().map(|stage| stage.event_id.as_str()),
        Some("meet")
    );
    assert_eq!(
        spawn.commands().len(),
        launches_while_borrowed,
        "answering does not restart Chromium onto the Teams client"
    );
    let latest = spawn.commands().pop().expect("meeting launch");
    assert!(
        latest
            .args
            .iter()
            .any(|arg| arg == "--app=https://teams.microsoft.com/l/meetup-join/abc"),
        "the MeetingStage stays on the meeting URL"
    );
}

#[test]
fn hanging_up_a_call_during_a_borrowed_meeting_stage_leaves_that_stage() {
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut hub = hub_with_org_and_personal();
    let _profiles = attach_recording_runtime(&mut hub, spawn.clone());
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    let personal = personal_account_id(&hub);
    hub.cached_events.push(teams_meeting(personal.clone()));
    hub.join_event_meeting("meet", 11).expect("borrow");
    let launches_while_borrowed = spawn.commands().len();
    hub.attach_call_provider(Box::new(ConnectingCall {
        account_id: personal.clone(),
        state: None,
    }));
    hub.answer_call(&personal).expect("answer");

    hub.hangup_call(&personal).expect("hangup");

    assert_eq!(hub.session_use(&personal), SessionUse::BorrowedByMeeting);
    assert_eq!(
        hub.active_stage().map(|stage| stage.event_id.as_str()),
        Some("meet")
    );
    assert_eq!(
        spawn.commands().len(),
        launches_while_borrowed,
        "hanging up does not restart Chromium onto the Teams client"
    );
}
