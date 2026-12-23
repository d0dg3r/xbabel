use super::*;
use xbabel_store::{DraftStore, SqliteHubStore};

fn boot_hub(dir: &std::path::Path) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot_with_secrets(
        HubConfig::default(),
        Some(dir.join("config.toml")),
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot")
}

fn sealed_len_for_graph_secret(secret: &str) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let spec = hub
        .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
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
    std::fs::read(&aside).expect("bytes").len()
}

fn sealed_len_for_jitsi_url(url: &str) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let config = HubConfig {
        default_jitsi_base_url: url.to_string(),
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
    std::fs::read(&aside).expect("bytes").len()
}

fn sealed_len_for_profile_file(bytes: usize) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let mut hub = boot_hub(dir.path());
    let spec = hub
        .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        std::sync::Arc::new(std::sync::Mutex::new(
            xbabel_core::ChromiumProfileLock::default(),
        )),
        Box::new(xbabel_core::RecordingProcessSpawner::with_binary(
            "chromium-test",
        )),
        std::time::Duration::ZERO,
    );
    hub.attach_teams_runtime(manager);
    let profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &spec);
    std::fs::create_dir_all(&profile).expect("profile dir");
    std::fs::write(profile.join("Cookies"), vec![b'P'; bytes]).expect("cookie file");
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("copy.bin");
    hub.save_hub_backup_aside("Reise", &aside)
        .expect("save aside");
    std::fs::read(&aside).expect("bytes").len()
}

struct RestartFails {
    inner: xbabel_core::RecordingProcessSpawner,
    starts: std::sync::atomic::AtomicUsize,
}

impl RestartFails {
    fn new() -> Self {
        Self {
            inner: xbabel_core::RecordingProcessSpawner::with_binary("chromium-test"),
            starts: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

impl xbabel_core::ProcessSpawner for RestartFails {
    fn chromium_binary(&self) -> Option<String> {
        self.inner.chromium_binary()
    }

    fn spawn(
        &self,
        command: &xbabel_core::ProcessCommand,
    ) -> Result<Box<dyn xbabel_core::ManagedProcess>, xbabel_core::ProviderError> {
        let seen = self
            .starts
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if seen == 0 {
            self.inner.spawn(command)
        } else {
            Err(xbabel_core::ProviderError::new("restart failed"))
        }
    }
}

fn running_teams_hub(
    dir: &std::path::Path,
    profiles: &std::path::Path,
) -> (
    HubController,
    xbabel_core::RecordingProcessSpawner,
    xbabel_core::AccountId,
) {
    let mut hub = boot_hub(dir);
    let spec = hub
        .add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    let spawn = xbabel_core::RecordingProcessSpawner::with_binary("chromium-test");
    let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
        profiles.to_path_buf(),
        std::sync::Arc::new(std::sync::Mutex::new(
            xbabel_core::ChromiumProfileLock::default(),
        )),
        Box::new(spawn.clone()),
        std::time::Duration::ZERO,
    );
    hub.attach_teams_runtime(manager);
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    (hub, spawn, spec.account_id)
}

fn sealed_len_for_plugin_binary(bytes: usize) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let command = dir.path().join("chat-plugin");
    std::fs::write(&command, vec![b'X'; bytes]).expect("plugin binary");
    let mut config = HubConfig::default();
    config
        .plugin_accounts
        .push(xbabel_core::PluginAccountConfig {
            id: "src-plugin-1".into(),
            account_id: AccountId("plugin-1".into()),
            context: ContextKind::Work,
            name: "Chat".into(),
            enabled: false,
            command: command.display().to_string(),
            args: Vec::new(),
        });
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
    std::fs::read(&aside).expect("bytes").len()
}

fn sealed_len_for_plugin_command(command: &str) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut config = HubConfig::default();
    config
        .plugin_accounts
        .push(xbabel_core::PluginAccountConfig {
            id: "src-plugin-1".into(),
            account_id: AccountId("plugin-1".into()),
            context: ContextKind::Work,
            name: "Chat".into(),
            enabled: false,
            command: command.to_string(),
            args: Vec::new(),
        });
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
    std::fs::read(&aside).expect("bytes").len()
}

fn sealed_len_with_calendar_description(len: usize) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-1".into(),
            title: "Planung".into(),
            description: Some("D".repeat(len)),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_003_600,
            ..UnifiedEvent::default()
        })
        .expect("event");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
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
    std::fs::read(&aside).expect("bytes").len()
}

fn sealed_len_with_chat(len: usize) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-1".into(),
            account_id: AccountId("teams:org:1".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "C".repeat(len),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("chat");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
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
    std::fs::read(&aside).expect("bytes").len()
}

fn sealed_len_with_draft(len: usize) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .create_draft(&xbabel_core::DraftProposal {
            id: "draft-1".into(),
            kind: xbabel_core::DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: AccountId("teams:org:1".into()),
            conversation_id: None,
            body: "B".repeat(len),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        })
        .expect("draft");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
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
    std::fs::read(&aside).expect("bytes").len()
}

fn sealed_len_with_mail(len: usize) -> usize {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.person_mail_index_mut()
        .ingest_mail(vec![xbabel_core::MailMessage {
            id: "mail-1".into(),
            source_id: "src-mail-1".into(),
            context: ContextKind::Work,
            subject: "Hallo".into(),
            snippet: String::new(),
            sent_at_epoch_secs: 1_700_000_000,
            from: vec!["ada@example.test".into()],
            to: vec!["joe@example.test".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            body: Some("M".repeat(len)),
            attachments: Vec::new(),
        }]);
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("copy.bin");
    hub.save_hub_backup_aside("Reise", &aside)
        .expect("save aside");
    std::fs::read(&aside).expect("bytes").len()
}

struct ConfirmedBackupImport {
    hub: HubController,
    reise_key: String,
    lokal_key: String,
    reise_profile: std::path::PathBuf,
    lokal_profile: std::path::PathBuf,
    _dir: tempfile::TempDir,
    _profiles: tempfile::TempDir,
}

fn confirm_a_backup_that_drops_lokal() -> ConfirmedBackupImport {
    let dir = tempfile::tempdir().expect("tempdir");
    let profiles = tempfile::tempdir().expect("profiles");
    let mut hub = boot_hub(dir.path());
    hub.set_default_jitsi_base_url("https://meet.example.test/sealed")
        .expect("jitsi");
    let reise = hub
        .add_teams_account("Reise", TeamsAccountKind::Org, ContextKind::Work)
        .expect("reise");
    let spawn = xbabel_core::RecordingProcessSpawner::with_binary("chromium-test");
    let manager = xbabel_teams::session::TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        std::sync::Arc::new(std::sync::Mutex::new(
            xbabel_core::ChromiumProfileLock::default(),
        )),
        Box::new(spawn),
        std::time::Duration::ZERO,
    );
    hub.attach_teams_runtime(manager);
    let reise_key = xbabel_core::outlook_graph_secret_key(&reise.account_id);
    hub.secrets_mut()
        .set_secret(&reise_key, "sealed-secret")
        .expect("secret");
    let reise_profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &reise);
    std::fs::create_dir_all(&reise_profile).expect("profile");
    std::fs::write(reise_profile.join("Cookies"), b"sealed-cookie").expect("cookie");
    hub.create_hub_backup("Koffer", "correct horse", "correct horse")
        .expect("create");
    hub.set_default_jitsi_base_url("https://meet.example.test/live")
        .expect("live jitsi");
    hub.secrets_mut()
        .set_secret(&reise_key, "live-secret")
        .expect("live secret");
    std::fs::write(reise_profile.join("Cookies"), b"live-cookie").expect("live cookie");
    std::fs::write(reise_profile.join("Local State"), b"live-only").expect("extra");
    let lokal = hub
        .add_teams_account("Lokal", TeamsAccountKind::Org, ContextKind::Work)
        .expect("lokal");
    let lokal_key = xbabel_core::outlook_graph_secret_key(&lokal.account_id);
    hub.secrets_mut()
        .set_secret(&lokal_key, "local-secret")
        .expect("local secret");
    let lokal_profile = xbabel_teams::session::teams_session_profile_dir(profiles.path(), &lokal);
    std::fs::create_dir_all(&lokal_profile).expect("lokal profile");
    std::fs::write(lokal_profile.join("Cookies"), b"local-cookie").expect("lokal cookie");
    hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
        .expect("unseal");
    hub.confirm_hub_backup_import().expect("confirm");
    ConfirmedBackupImport {
        hub,
        reise_key,
        lokal_key,
        reise_profile,
        lokal_profile,
        _dir: dir,
        _profiles: profiles,
    }
}

mod backup;
mod backup_2;
mod import_trust;
mod private;
mod transcription;
