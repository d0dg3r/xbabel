use super::*;

#[test]
fn a_confirmed_import_leaves_only_the_backups_secrets() {
    let imported = confirm_a_backup_that_drops_lokal();
    assert_eq!(
        imported
            .hub
            .secrets()
            .get_secret(&imported.reise_key)
            .expect("read")
            .as_deref(),
        Some("sealed-secret")
    );
    assert_eq!(
        imported
            .hub
            .secrets()
            .get_secret(&imported.lokal_key)
            .expect("read")
            .as_deref(),
        None
    );
}

#[test]
fn a_confirmed_import_leaves_only_the_backups_profiles() {
    let imported = confirm_a_backup_that_drops_lokal();
    assert_eq!(
        std::fs::read(imported.reise_profile.join("Cookies")).expect("cookie"),
        b"sealed-cookie"
    );
    assert!(!imported.reise_profile.join("Local State").exists());
    assert!(!imported.lokal_profile.exists());
}

#[test]
fn a_confirmed_import_starts_sessions_like_a_fresh_hub_open() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let mut hub = boot_hub(dir.path());
    let reise = hub
        .add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
        .expect("reise");
    let spawn = xbabel_core::RecordingProcessSpawner::with_binary("chromium-test");
    let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        std::sync::Arc::new(std::sync::Mutex::new(
            xbabel_core::ChromiumProfileLock::default(),
        )),
        Box::new(spawn.clone()),
        std::time::Duration::ZERO,
    );
    hub.attach_teams_runtime(manager);
    let reise_profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &reise);
    std::fs::create_dir_all(&reise_profile).expect("profile");
    std::fs::write(reise_profile.join("Cookies"), b"signed-in-cookie").expect("cookie");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    let lokal = hub
        .add_teams_account("Lokal", TeamsAccountKind::Personal, ContextKind::Personal)
        .expect("lokal");
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    assert_eq!(spawn.commands().len(), 2);
    hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("unseal");

    hub.confirm_hub_backup_import().expect("confirm");
    hub.finish_teams_session_starts();

    let commands = spawn.commands();
    assert_eq!(commands.len(), 3, "the imported Account starts once");
    let latest = commands.last().expect("start");
    assert!(
        latest.args.iter().any(|arg| arg == "--headless=new"),
        "a signed-in Teams profile comes back without a window"
    );
    assert!(
        latest.args.iter().all(|arg| !arg.starts_with("--app=")),
        "a signed-in Teams profile comes back without a window"
    );
    assert_eq!(hub.session_use(&reise.account_id), SessionUse::TeamsClient);
    assert_eq!(hub.session_use(&lokal.account_id), SessionUse::Down);
    assert_eq!(
        std::fs::read(reise_profile.join("Cookies")).expect("cookie"),
        b"signed-in-cookie"
    );
}

#[test]
fn a_backup_that_lacks_speed_dials_restores_none() {
    use xbabel_core::SipTransport;

    let dir = tempfile::tempdir().expect("tempdir");
    let mut source = boot_hub(dir.path());
    source
        .add_sip_account(
            "SIP Arbeit",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
    source
        .save_speed_dial("+41791234567", &AccountId("sip-1".into()))
        .expect("save");
    source
        .create_hub_backup("Alt", "correct horse", "correct horse")
        .expect("backup");
    let aside = dir.path().join("alt.bin");
    source.save_hub_backup_aside("Alt", &aside).expect("aside");
    let wrong = source.settings_hub_backup_passphrase_wrong();
    let not_a_file = source.settings_hub_backup_not_a_file();
    let argon_params = |error: &str| source.settings_hub_backup_argon_params_failed(error);
    let argon = |error: &str| source.settings_hub_backup_argon_failed(error);
    let aes_key = |error: &str| source.settings_hub_backup_aes_key_failed(error);
    let aes = |error: &str| source.settings_hub_backup_aes_failed(error);
    let sealed = std::fs::read(&aside).expect("read");
    let payload = unseal_payload(
        "correct horse",
        &sealed,
        wrong,
        not_a_file,
        &argon_params,
        &argon,
        &aes_key,
    )
    .expect("unseal");
    let mut value: serde_json::Value = serde_json::from_slice(&payload).expect("json");
    value
        .get_mut("config")
        .and_then(serde_json::Value::as_object_mut)
        .expect("config")
        .remove("speed_dials");
    let stripped = serde_json::to_vec(&value).expect("strip");
    let resealed = seal_payload(
        "correct horse",
        &stripped,
        &argon_params,
        &argon,
        &aes_key,
        &aes,
    )
    .expect("reseal");
    let stripped_path = dir.path().join("stripped.bin");
    std::fs::write(&stripped_path, resealed).expect("write");

    let live_dir = tempfile::tempdir().expect("live dir");
    let mut live = boot_hub(live_dir.path());
    live.add_sip_account(
        "SIP Privat",
        "sip:home.example.test",
        "2002",
        "pw",
        ContextKind::Personal,
        SipTransport::Udp,
    )
    .expect("live sip");
    live.save_speed_dial("Privat", &AccountId("sip-1".into()))
        .expect("live save");
    live.begin_hub_backup_import_from_file(&stripped_path, "correct horse")
        .expect("import");
    live.confirm_hub_backup_import().expect("confirm");
    assert!(live.config().speed_dials.is_empty());
}

#[test]
fn a_hub_backup_keeps_the_permission_record_on_a_google_grant() {
    use xbabel_calendar::google::{GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE};
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.add_google_calendar_sources(
        "Google Work".into(),
        None,
        ContextKind::Work,
        &GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: None,
            refresh_token: "1//contacts-refresh".into(),
            token_endpoint: None,
            granted_at_epoch_secs: Some(1_765_100_000),
            scopes: vec![
                GOOGLE_CALENDAR_SCOPE.to_string(),
                GOOGLE_CONTACTS_SCOPE.to_string(),
            ],
        },
        "https://www.googleapis.com/calendar/v3",
        Vec::new(),
    )
    .expect("google");
    let key = google_secret_key(&hub.config().accounts[0].id);
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");

    let mut restored = boot_hub(dir.path());
    restored
        .begin_hub_backup_import_from_list("Reise", "correct horse")
        .expect("import");
    restored.confirm_hub_backup_import().expect("confirm");

    let stored = restored
        .secrets()
        .get_secret(&key)
        .expect("read")
        .expect("grant");
    let grant: GoogleOAuthSecret = serde_json::from_str(&stored).expect("grant json");
    assert!(grant.covers(GOOGLE_CONTACTS_SCOPE));
}

#[test]
fn a_confirmed_import_reads_the_google_grants_again() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.add_google_calendar_sources(
        "Google Work".into(),
        None,
        ContextKind::Work,
        &GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: None,
            refresh_token: "1//calendar-refresh".into(),
            token_endpoint: None,
            granted_at_epoch_secs: Some(1_765_100_000),
            scopes: Vec::new(),
        },
        "https://www.googleapis.com/calendar/v3",
        Vec::new(),
    )
    .expect("google");
    let account_id = hub.config().accounts[0].id.clone();
    assert_eq!(hub.begin_google_grant_read(), None, "the grant is known");
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");

    hub.begin_hub_backup_import_from_list("Reise", "correct horse")
        .expect("import");
    hub.confirm_hub_backup_import().expect("confirm");

    let read = hub.begin_google_grant_read().expect("a new read starts");
    assert_eq!(read.account_ids, vec![account_id]);
}
