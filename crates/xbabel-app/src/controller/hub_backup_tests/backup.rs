use super::*;

#[test]
fn create_with_matching_passphrase_adds_one_named_hub_backup() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
}

#[test]
fn empty_name_is_refused_and_the_list_stays_empty() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let result = hub.create_hub_backup("", "correct horse", "correct horse");
    assert!(result.is_err());
    assert!(hub.hub_backups().is_empty());
}

#[test]
fn empty_passphrase_is_refused_and_the_list_stays_empty() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let result = hub.create_hub_backup("Reise", "", "");
    assert!(result.is_err());
    assert!(hub.hub_backups().is_empty());
}

#[test]
fn mismatched_passphrase_is_refused_and_the_list_stays_empty() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let result = hub.create_hub_backup("Reise", "correct horse", "wrong horse");
    assert!(result.is_err());
    assert!(hub.hub_backups().is_empty());
}

#[test]
fn duplicate_name_is_refused_and_the_existing_entry_stays() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("first create");
    let result = hub.create_hub_backup("Reise", "other horse!", "other horse!");
    assert!(result.is_err());
    assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
}

#[test]
fn a_created_hub_backup_is_still_listed_after_the_hub_opens_again() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let again = boot_hub(dir.path());
    assert_eq!(again.hub_backups(), vec!["Reise".to_string()]);
}

#[test]
fn save_aside_writes_the_same_bytes_and_keeps_the_list_entry() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("reise-copy.bin");
    hub.save_hub_backup_aside("Reise", &aside)
        .expect("save aside");
    let stored = std::fs::read(dir.path().join("hub-backups").join("Reise")).expect("stored");
    let copied = std::fs::read(&aside).expect("aside");
    assert_eq!(stored, copied);
    assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
}

#[test]
fn a_longer_keyring_secret_makes_a_larger_hub_backup() {
    let short = sealed_len_for_graph_secret("short-token");
    let long = sealed_len_for_graph_secret(&"S".repeat(4_000));
    assert!(
        long > short + 2_000,
        "sealed backup grew from {short} to {long}"
    );
}

#[test]
fn a_longer_jitsi_url_makes_a_larger_hub_backup() {
    let short = sealed_len_for_jitsi_url("https://meet.jit.si");
    let long = sealed_len_for_jitsi_url(&format!(
        "https://meet.example.test/{}",
        "room".repeat(1_000)
    ));
    assert!(
        long > short + 2_000,
        "sealed backup grew from {short} to {long}"
    );
}

#[test]
fn a_larger_teams_profile_makes_a_larger_hub_backup() {
    let short = sealed_len_for_profile_file(32);
    let long = sealed_len_for_profile_file(8_000);
    assert!(
        long > short + 4_000,
        "sealed backup grew from {short} to {long}"
    );
}

#[test]
fn the_stored_bytes_do_not_contain_the_keyring_secret_in_the_clear() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let spec = hub
        .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    let secret = "graph-token-not-for-disk-9f3a";
    hub.secrets_mut()
        .set_secret(
            &xbabel_core::outlook_graph_secret_key(&spec.account_id),
            secret,
        )
        .expect("secret");
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("copy.bin");
    hub.save_hub_backup_aside("Reise", &aside)
        .expect("save aside");
    let bytes = std::fs::read(&aside).expect("bytes");
    assert!(
        !bytes
            .windows(secret.len())
            .any(|window| window == secret.as_bytes()),
        "secret is visible in the stored bytes"
    );
}

#[test]
fn the_stored_bytes_are_not_a_readable_hub_config() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config = HubConfig {
        default_jitsi_base_url: "https://meet.example.test/xbabel-marker-room".into(),
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        config,
        Some(dir.path().join("config.toml")),
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("copy.bin");
    hub.save_hub_backup_aside("Reise", &aside)
        .expect("save aside");
    let bytes = std::fs::read(&aside).expect("bytes");
    assert!(
        xbabel_store::load_config(&aside).is_err(),
        "stored bytes load as Hub configuration"
    );
    assert!(
        !bytes
            .windows("xbabel-marker-room".len())
            .any(|window| window == b"xbabel-marker-room"),
        "configuration text is visible in the stored bytes"
    );
}

#[test]
fn create_leaves_the_keyring_secret_readable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let spec = hub
        .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    let key = xbabel_core::outlook_graph_secret_key(&spec.account_id);
    let secret = "graph-token-stays-in-the-keyring";
    hub.secrets_mut().set_secret(&key, secret).expect("secret");
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    assert_eq!(
        hub.secrets().get_secret(&key).expect("read").as_deref(),
        Some(secret)
    );
}

#[test]
fn create_restarts_a_running_teams_session_without_a_window() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let (mut hub, spawn, _account_id) = running_teams_hub(dir.path(), profiles.path());
    assert_eq!(spawn.commands().len(), 1);
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let commands = spawn.commands();
    assert_eq!(commands.len(), 2, "create starts the Session again");
    let latest = commands.last().expect("restart");
    assert!(
        latest.args.iter().any(|arg| arg == "--headless=new"),
        "the restarted Session has no window"
    );
    assert!(
        latest.args.iter().all(|arg| !arg.starts_with("--app=")),
        "the restarted Session has no window"
    );
}

#[test]
fn create_restarts_a_running_teams_session_without_a_window_and_does_not_stop_it() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let (mut hub, _spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    assert_eq!(
        hub.session_use(&account_id),
        SessionUse::TeamsClient,
        "pause is not Stop"
    );
}

#[test]
fn a_failed_restart_does_not_leave_the_session_down_while_it_is_the_teams_client() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let mut hub = boot_hub(dir.path());
    let spec = hub
        .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    let spawn = RestartFails::new();
    let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        std::sync::Arc::new(std::sync::Mutex::new(
            xbabel_core::ChromiumProfileLock::default(),
        )),
        Box::new(spawn),
        std::time::Duration::ZERO,
    );
    hub.attach_teams_runtime(manager);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
    assert!(hub.teams_runtime().launch_mode(&spec.account_id).is_none());
    assert_ne!(hub.session_use(&spec.account_id), SessionUse::TeamsClient);
}

#[test]
fn a_failed_create_adds_nothing_and_resumes_the_paused_teams_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
    std::fs::write(dir.path().join("hub-backups"), b"not-a-directory").expect("block list");
    let result = hub.create_hub_backup("Reise", "correct horse", "correct horse");
    assert!(result.is_err());
    assert!(hub.hub_backups().is_empty());
    let commands = spawn.commands();
    assert_eq!(commands.len(), 2, "the paused Session starts again");
    let latest = commands.last().expect("resume");
    assert!(latest.args.iter().any(|arg| arg == "--headless=new"));
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
}

#[test]
fn create_with_no_teams_account_does_not_start_a_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let mut hub = boot_hub(dir.path());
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
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    assert!(spawn.commands().is_empty());
    assert_eq!(hub.hub_backups(), vec!["Reise".to_string()]);
}

#[test]
fn delete_removes_only_the_named_hub_backup() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("reise");
    hub.create_hub_backup("Laptop", "correct horse", "correct horse")
        .expect("laptop");
    hub.delete_hub_backup("Reise").expect("delete");
    assert_eq!(hub.hub_backups(), vec!["Laptop".to_string()]);
}

#[test]
fn a_plugin_account_binary_does_not_enlarge_the_hub_backup() {
    let small = sealed_len_for_plugin_binary(32);
    let large = sealed_len_for_plugin_binary(8_000);
    let grew = (large as i64 - small as i64).unsigned_abs();
    assert!(
        grew < 1_000,
        "plugin binary changed the backup by {grew} bytes ({small} to {large})"
    );
}

#[test]
fn a_longer_plugin_command_path_makes_a_larger_hub_backup() {
    let short = sealed_len_for_plugin_command("/usr/local/bin/chat-plugin");
    let long = sealed_len_for_plugin_command(&format!(
        "/opt/xbabel/plugins/{}",
        "chat-plugin".repeat(200)
    ));
    assert!(
        long > short + 1_000,
        "command path changed the backup from {short} to {long}"
    );
}

#[test]
fn calendar_entries_do_not_enlarge_the_hub_backup() {
    let small = sealed_len_with_calendar_description(8);
    let large = sealed_len_with_calendar_description(8_000);
    let grew = (large as i64 - small as i64).unsigned_abs();
    assert!(
        grew < 1_000,
        "calendar text changed the backup by {grew} bytes ({small} to {large})"
    );
}

#[test]
fn chats_do_not_enlarge_the_hub_backup() {
    let small = sealed_len_with_chat(8);
    let large = sealed_len_with_chat(8_000);
    let grew = (large as i64 - small as i64).unsigned_abs();
    assert!(
        grew < 1_000,
        "chat text changed the backup by {grew} bytes ({small} to {large})"
    );
}

#[test]
fn draft_proposals_do_not_enlarge_the_hub_backup() {
    let small = sealed_len_with_draft(8);
    let large = sealed_len_with_draft(8_000);
    let grew = (large as i64 - small as i64).unsigned_abs();
    assert!(
        grew < 1_000,
        "draft text changed the backup by {grew} bytes ({small} to {large})"
    );
}

#[test]
fn mail_does_not_enlarge_the_hub_backup() {
    let small = sealed_len_with_mail(8);
    let large = sealed_len_with_mail(8_000);
    let grew = (large as i64 - small as i64).unsigned_abs();
    assert!(
        grew < 1_000,
        "mail text changed the backup by {grew} bytes ({small} to {large})"
    );
}

#[test]
fn german_hub_backup_create_label_is_sicherung_erstellen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("de");
    assert_eq!(hub.hub_backup_create_label(), "Sicherung erstellen");
}

#[test]
fn english_hub_backup_create_label_is_create_backup() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("en");
    assert_eq!(hub.hub_backup_create_label(), "Create backup");
}

#[test]
fn german_hub_backup_delete_label_is_loeschen() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("de");
    assert_eq!(hub.hub_backup_delete_label(), "Löschen");
}

#[test]
fn english_hub_backup_delete_label_is_delete() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("en");
    assert_eq!(hub.hub_backup_delete_label(), "Delete");
}

#[test]
fn german_hub_backup_save_label_is_kopie_speichern() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("de");
    assert_eq!(hub.hub_backup_save_aside_label(), "Kopie speichern");
}

#[test]
fn english_hub_backup_save_label_is_save_a_copy() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("en");
    assert_eq!(hub.hub_backup_save_aside_label(), "Save a copy");
}

#[test]
fn german_hub_backup_import_label_is_importieren() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("de");
    assert_eq!(hub.hub_backup_import_label(), "Importieren");
}

#[test]
fn english_hub_backup_import_label_is_import() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("en");
    assert_eq!(hub.hub_backup_import_label(), "Import");
}

#[test]
fn import_from_the_list_asks_for_the_passphrase_once() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
        .expect("local");

    let dropped = hub
        .begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("import");

    assert_eq!(dropped, vec!["Lokal".to_string()]);
    let names: Vec<_> = hub
        .config()
        .accounts
        .iter()
        .map(|account| account.display_name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Reise".to_string(), "Lokal".to_string()],
        "unseal waits for confirmation"
    );
}

#[test]
fn a_list_import_keeps_the_accounts_that_will_disappear_for_the_shell() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
        .expect("local");
    hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("import");
    assert_eq!(
        hub.hub_backup_accounts_that_will_disappear(),
        Some(vec!["Lokal".to_string()])
    );
}

#[test]
fn english_replace_warning_names_the_accounts_that_will_disappear() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.hub_backup_replace_warning(&["Lokal".to_string()]),
        "These Accounts will disappear: Lokal"
    );
}

#[test]
fn import_from_a_chosen_file_asks_for_the_passphrase_once() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("koffer.bin");
    hub.save_hub_backup_aside("Koffer", &aside).expect("aside");
    hub.add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
        .expect("local");

    let dropped = hub
        .begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("import");

    assert_eq!(dropped, vec!["Lokal".to_string()]);
    let names: Vec<_> = hub
        .config()
        .accounts
        .iter()
        .map(|account| account.display_name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Reise".to_string(), "Lokal".to_string()],
        "unseal waits for confirmation"
    );
}

#[test]
fn a_wrong_passphrase_leaves_the_hub_unchanged() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
    let key = xbabel_core::outlook_graph_secret_key(&account_id);
    hub.secrets_mut()
        .set_secret(&key, "sealed-secret")
        .expect("secret");
    let spec = hub.teams_session_specs().into_iter().next().expect("spec");
    let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
    std::fs::create_dir_all(&profile).expect("profile");
    std::fs::write(profile.join("Cookies"), b"sealed-cookie").expect("cookie");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.secrets_mut()
        .set_secret(&key, "live-secret")
        .expect("live secret");
    std::fs::write(profile.join("Cookies"), b"live-cookie").expect("live cookie");
    let commands_before = spawn.commands().len();

    let result = hub.begin_hub_backup_import_from_list("Koffer", "wrong horse");

    assert!(result.is_err());
    assert_eq!(
        hub.secrets().get_secret(&key).expect("read").as_deref(),
        Some("live-secret")
    );
    assert_eq!(
        std::fs::read(profile.join("Cookies")).expect("cookie"),
        b"live-cookie"
    );
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    assert_eq!(spawn.commands().len(), commands_before);
    assert_eq!(hub.config().accounts[0].display_name, "Arbeit");
}

#[test]
fn a_file_that_is_not_a_hub_backup_leaves_the_hub_unchanged() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
    let key = xbabel_core::outlook_graph_secret_key(&account_id);
    hub.secrets_mut()
        .set_secret(&key, "live-secret")
        .expect("secret");
    let spec = hub.teams_session_specs().into_iter().next().expect("spec");
    let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
    std::fs::create_dir_all(&profile).expect("profile");
    std::fs::write(profile.join("Cookies"), b"live-cookie").expect("cookie");
    let junk = dir.path().join("notes.txt");
    std::fs::write(&junk, b"this is not a hub backup").expect("junk");
    let commands_before = spawn.commands().len();

    let result = hub.begin_hub_backup_import_from_file(&junk, "correct horse");

    assert!(result.is_err());
    assert_eq!(
        hub.secrets().get_secret(&key).expect("read").as_deref(),
        Some("live-secret")
    );
    assert_eq!(
        std::fs::read(profile.join("Cookies")).expect("cookie"),
        b"live-cookie"
    );
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    assert_eq!(spawn.commands().len(), commands_before);
    assert_eq!(hub.config().accounts[0].display_name, "Arbeit");
}

#[test]
fn cancelling_confirmation_writes_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let (mut hub, spawn, account_id) = running_teams_hub(dir.path(), profiles.path());
    let key = xbabel_core::outlook_graph_secret_key(&account_id);
    hub.secrets_mut()
        .set_secret(&key, "sealed-secret")
        .expect("secret");
    let spec = hub.teams_session_specs().into_iter().next().expect("spec");
    let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
    std::fs::create_dir_all(&profile).expect("profile");
    std::fs::write(profile.join("Cookies"), b"sealed-cookie").expect("cookie");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.secrets_mut()
        .set_secret(&key, "live-secret")
        .expect("live secret");
    std::fs::write(profile.join("Cookies"), b"live-cookie").expect("live cookie");
    let commands_before = spawn.commands().len();
    hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("unseal");

    hub.cancel_hub_backup_import();
    let confirmed = hub.confirm_hub_backup_import();

    assert!(confirmed.is_err());
    assert_eq!(
        hub.secrets().get_secret(&key).expect("read").as_deref(),
        Some("live-secret")
    );
    assert_eq!(
        std::fs::read(profile.join("Cookies")).expect("cookie"),
        b"live-cookie"
    );
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    assert_eq!(spawn.commands().len(), commands_before);
    assert_eq!(hub.config().accounts[0].display_name, "Arbeit");
}

#[test]
fn a_confirmed_import_leaves_only_the_backups_accounts() {
    let imported = confirm_a_backup_that_drops_lokal();
    let names: Vec<_> = imported
        .hub
        .config()
        .accounts
        .iter()
        .map(|account| account.display_name.clone())
        .collect();
    assert_eq!(names, vec!["Reise".to_string()]);
}

#[test]
fn a_confirmed_import_restores_the_sealed_hub_configuration() {
    let imported = confirm_a_backup_that_drops_lokal();
    assert_eq!(
        imported.hub.config().default_jitsi_base_url,
        "https://meet.example.test/sealed"
    );
}

#[test]
fn a_confirmed_import_restores_larger_hub_text_size_and_keeps_the_backup_language() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("backup language");
    hub.set_hub_text_size(HubTextSize::Larger)
        .expect("backup larger");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.set_hub_text_size(HubTextSize::Standard)
        .expect("live standard");
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("live german");
    hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    assert_eq!(hub.hub_text_size(), HubTextSize::Larger);
    let scale = hub.hub_text_scale();
    assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (22, 16, 14));
    assert_eq!(hub.interface_language(), InterfaceLanguage::English);
}

#[test]
fn a_confirmed_import_restores_saved_microphone_speaker_and_camera_and_keeps_the_backup_language() {
    use xbabel_core::DeviceChoice;

    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("backup language");
    hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
        .expect("backup microphone");
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("backup speaker");
    hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
        .expect("backup camera");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.set_hub_call_microphone(DeviceChoice::SystemDefault)
        .expect("live microphone");
    hub.set_hub_call_speaker(DeviceChoice::SystemDefault)
        .expect("live speaker");
    hub.set_hub_call_camera(DeviceChoice::SystemDefault)
        .expect("live camera");
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("live german");
    hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    let devices = hub.hub_call_devices();
    assert_eq!(devices.microphone, DeviceChoice::Device("mic-usb".into()));
    assert_eq!(devices.speaker, DeviceChoice::Device("spk-usb".into()));
    assert_eq!(devices.camera, DeviceChoice::Device("cam-usb".into()));
    assert_eq!(hub.interface_language(), InterfaceLanguage::English);
}

#[test]
fn a_confirmed_import_restores_noise_music_and_mirror_and_keeps_the_account_studio() {
    use xbabel_core::NoiseSuppression;

    let dir = tempfile::tempdir().expect("tempdir");
    let account_id = AccountId("studio-keep".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Studio".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        },
        Some(dir.path().join("config.toml")),
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.select_settings_account(account_id.clone());
    hub.set_hub_noise_suppression(NoiseSuppression::Low)
        .expect("backup noise");
    hub.set_hub_music_mode(true).expect("backup music");
    hub.set_hub_mirror_self_view(false).expect("backup mirror");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.set_hub_noise_suppression(NoiseSuppression::Off)
        .expect("live noise");
    hub.set_hub_music_mode(false).expect("live music");
    hub.set_hub_mirror_self_view(true).expect("live mirror");
    hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    assert_eq!(hub.hub_noise_suppression(), NoiseSuppression::Low);
    assert!(hub.hub_music_mode());
    assert!(!hub.hub_mirror_self_view());
    let detail = hub.settings_account_detail().expect("account studio");
    assert_eq!(detail.account_id, account_id);
    assert_eq!(detail.title, "Studio");
}

#[test]
fn a_backup_without_the_notification_sound_restores_on() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_hub_notification_sound(false)
        .expect("live sound off");
    let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
    config
        .as_object_mut()
        .expect("config object")
        .remove("notification_sound");
    let payload = serde_json::to_vec(&serde_json::json!({
        "config": config,
        "secrets": [],
        "profiles": [],
    }))
    .expect("payload");
    let sealed = seal_payload(
        "correct horse",
        &payload,
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
    )
    .expect("seal");
    let aside = dir.path().join("old.bin");
    std::fs::write(&aside, sealed).expect("write sealed backup");
    hub.begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    assert!(hub.hub_notification_sound());
}

#[test]
fn a_backup_without_startup_choices_restores_off_and_today() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_hub_start_at_login(true)
        .expect("live start-at-login on");
    hub.set_hub_launch_section(HubSection::Calls)
        .expect("live Calls");
    let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
    let object = config.as_object_mut().expect("config object");
    object.remove("start_at_login");
    object.remove("launch_section");
    let payload = serde_json::to_vec(&serde_json::json!({
        "config": config,
        "secrets": [],
        "profiles": [],
    }))
    .expect("payload");
    let sealed = seal_payload(
        "correct horse",
        &payload,
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
    )
    .expect("seal");
    let aside = dir.path().join("old.bin");
    std::fs::write(&aside, sealed).expect("write sealed backup");
    hub.begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    assert!(!hub.hub_start_at_login());
    assert_eq!(hub.hub_launch_section(), HubSection::Today);
}

#[test]
fn a_backup_without_sync_choices_restores_15_minutes_and_the_system_zone() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_hub_sync_interval_minutes(60)
        .expect("live 60 minutes");
    hub.set_hub_time_zone("Pacific/Auckland")
        .expect("live time zone");
    let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
    let object = config.as_object_mut().expect("config object");
    object.remove("sync_interval_minutes");
    object.remove("time_zone");
    let payload = serde_json::to_vec(&serde_json::json!({
        "config": config,
        "secrets": [],
        "profiles": [],
    }))
    .expect("payload");
    let sealed = seal_payload(
        "correct horse",
        &payload,
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
    )
    .expect("seal");
    let aside = dir.path().join("old.bin");
    std::fs::write(&aside, sealed).expect("write sealed backup");
    hub.begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    assert_eq!(hub.hub_sync_interval_minutes(), 15);
    let target = std::fs::read_link("/etc/localtime").expect("operating system zone");
    let system_zone = target
        .to_string_lossy()
        .rsplit("zoneinfo/")
        .next()
        .expect("IANA name")
        .to_string();
    assert_eq!(hub.hub_time_zone(), system_zone);
}

#[test]
fn a_confirmed_import_without_hub_call_devices_resolves_each_role_to_the_system_default() {
    use xbabel_core::DeviceChoice;

    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_hub_call_microphone(DeviceChoice::Device("mic-usb".into()))
        .expect("live microphone");
    hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
        .expect("live speaker");
    hub.set_hub_call_camera(DeviceChoice::Device("cam-usb".into()))
        .expect("live camera");
    let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
    config
        .as_object_mut()
        .expect("config object")
        .remove("hub_call_devices");
    let payload = serde_json::to_vec(&serde_json::json!({
        "config": config,
        "secrets": [],
        "profiles": [],
    }))
    .expect("payload");
    let sealed = seal_payload(
        "correct horse",
        &payload,
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
    )
    .expect("seal");
    let aside = dir.path().join("old.bin");
    std::fs::write(&aside, sealed).expect("write sealed backup");
    hub.begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    let devices = hub.hub_call_devices();
    assert_eq!(devices.microphone, DeviceChoice::SystemDefault);
    assert_eq!(devices.speaker, DeviceChoice::SystemDefault);
    assert_eq!(devices.camera, DeviceChoice::SystemDefault);
}

#[test]
fn a_backup_without_the_devices_page_restores_defaults_and_keeps_its_account() {
    use xbabel_core::NoiseSuppression;

    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_hub_noise_suppression(NoiseSuppression::Low)
        .expect("live noise");
    hub.set_hub_music_mode(true).expect("live music");
    hub.set_hub_mirror_self_view(false).expect("live mirror");
    let account_id = AccountId("studio-keep".into());
    let mut config = serde_json::to_value(HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Studio".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    })
    .expect("config value");
    let object = config.as_object_mut().expect("config object");
    object.remove("noise_suppression");
    object.remove("music_mode");
    object.remove("mirror_self_view");
    let payload = serde_json::to_vec(&serde_json::json!({
        "config": config,
        "secrets": [],
        "profiles": [],
    }))
    .expect("payload");
    let sealed = seal_payload(
        "correct horse",
        &payload,
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
    )
    .expect("seal");
    let aside = dir.path().join("old.bin");
    std::fs::write(&aside, sealed).expect("write sealed backup");
    hub.begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    assert_eq!(hub.hub_noise_suppression(), NoiseSuppression::Auto);
    assert!(!hub.hub_music_mode());
    assert!(hub.hub_mirror_self_view());
    hub.select_settings_account(account_id.clone());
    let detail = hub.settings_account_detail().expect("account studio");
    assert_eq!(detail.account_id, account_id);
}

#[test]
fn a_confirmed_import_without_hub_text_size_resolves_to_standard() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_hub_text_size(HubTextSize::Larger)
        .expect("live larger");
    let mut config = serde_json::to_value(HubConfig::default()).expect("config value");
    config
        .as_object_mut()
        .expect("config object")
        .remove("hub_text_size");
    let payload = serde_json::to_vec(&serde_json::json!({
        "config": config,
        "secrets": [],
        "profiles": [],
    }))
    .expect("payload");
    let sealed = seal_payload(
        "correct horse",
        &payload,
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
        &|error| error.to_string(),
    )
    .expect("seal");
    let aside = dir.path().join("old.bin");
    std::fs::write(&aside, sealed).expect("write sealed backup");
    hub.begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    assert_eq!(hub.hub_text_size(), HubTextSize::Standard);
    let scale = hub.hub_text_scale();
    assert_eq!((scale.title_px, scale.body_px, scale.meta_px), (20, 14, 12));
}
